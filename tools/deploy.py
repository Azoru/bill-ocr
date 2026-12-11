"""Deploy an already-loaded image and retain the last healthy release."""

import argparse
import fcntl
import ipaddress
import json
import os
import re
import shutil
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

PROJECT = "v-orc"
COMMAND_TIMEOUT = 120
HEALTH_TIMEOUT = 60
RETRY_INTERVAL = 2


class DeployError(Exception):
    pass


def command(args, *, env=None):
    try:
        result = subprocess.run(
            args, env=env, capture_output=True, text=True, timeout=COMMAND_TIMEOUT, check=True
        )
        return result.stdout.strip()
    except (OSError, subprocess.SubprocessError) as exc:
        # Docker output and exception text can contain interpolated secrets.
        raise DeployError("Docker command failed or timed out") from exc


def setting(env_file, name):
    # Read only the requested literal value; do not expand or log secrets.
    matches = []
    for line in env_file.read_text().splitlines():
        match = re.fullmatch(rf"\s*(?:export\s+)?{name}\s*=\s*(.*?)\s*", line)
        if match:
            value = match.group(1)
            if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
                value = value[1:-1]
            matches.append(value)
    if len(matches) != 1:
        raise DeployError(f".env must contain exactly one literal {name}")
    return matches[0]


def address(env_file):
    try:
        return str(ipaddress.IPv4Address(setting(env_file, "TAILSCALE_IP")))
    except ValueError as exc:
        raise DeployError("TAILSCALE_IP must be an IPv4 address") from exc


def hostname(env_file):
    value = setting(env_file, "TAILSCALE_HOSTNAME").lower()
    label = r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"
    if len(value) > 253 or not re.fullmatch(rf"{label}\.{label}\.ts\.net", value):
        raise DeployError("TAILSCALE_HOSTNAME must be a full Tailscale DNS name")
    return value


def compose(release, deploy, ip, image, *args):
    files = [release / "compose.yaml"]
    if (release / "compose.override.yaml").is_file():
        files.append(release / "compose.override.yaml")
    files.append(release / "compose.deploy.yaml")
    cmd = ["docker", "compose", "--project-name", PROJECT, "--project-directory", str(release),
           "--env-file", str(deploy / ".env")]
    for path in files:
        cmd.extend(["-f", str(path)])
    env = os.environ.copy()
    # Avoid ambient Compose settings changing project, files, profiles, or interpolation.
    env = {k: v for k, v in env.items() if not k.startswith(("COMPOSE_", "OPENAI_"))}
    env["TAILSCALE_IP"] = ip
    env["APP_IMAGE"] = image
    env["DEPLOY_DIR"] = str(deploy)
    return command([*cmd, *args], env=env)


def snapshot(deploy, source, sha):
    releases = deploy / "releases"
    releases.mkdir(exist_ok=True)
    target = releases / sha
    if target.exists() or target.is_symlink():
        raise DeployError("release SHA already exists; refusing to overwrite snapshot")
    with tempfile.TemporaryDirectory(prefix=".staging-", dir=releases) as tmp:
        stage = Path(tmp)
        (stage / "nginx").mkdir()
        shutil.copyfile(source / "compose.yaml", stage / "compose.yaml")
        shutil.copyfile(source / "compose.deploy.yaml", stage / "compose.deploy.yaml")
        shutil.copyfile(source / "nginx" / "default.conf", stage / "nginx" / "default.conf")
        override = deploy / "compose.override.yaml"
        if override.exists():
            shutil.copyfile(override, stage / "compose.override.yaml")
        (stage / ".env").symlink_to(deploy / ".env")
        (stage / "certs").symlink_to(deploy / "certs", target_is_directory=True)
        os.rename(stage, target)
    return target


def check_image(release, deploy, ip, image):
    expected = command(["docker", "image", "inspect", "--format", "{{.Id}}", image])
    container = compose(release, deploy, ip, image, "ps", "-q", "app")
    if not expected or not container or len(container.splitlines()) != 1:
        raise DeployError("could not identify the running app image")
    actual = command(["docker", "inspect", "--format", "{{.Image}}", container])
    if actual != expected:
        raise DeployError("running app image does not match the release image")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def health(host):
    try:
        context = ssl.create_default_context()
        opener = urllib.request.build_opener(
            urllib.request.ProxyHandler({}), urllib.request.HTTPSHandler(context=context), NoRedirect()
        )
        deadline = time.monotonic() + HEALTH_TIMEOUT
        while True:
            try:
                for path in ("/ocr/", "/ocr/_stcore/health"):
                    remaining = deadline - time.monotonic()
                    if remaining <= 0:
                        raise DeployError("HTTPS health check timed out")
                    with opener.open(f"https://{host}{path}", timeout=min(3, remaining)) as response:
                        if response.status != 200:
                            raise ValueError
                        if path.endswith("health") and response.read(128).strip() != b"ok":
                            raise ValueError
                return
            except (OSError, urllib.error.URLError, ValueError):
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise DeployError("HTTPS health check failed or timed out") from None
                time.sleep(min(RETRY_INTERVAL, remaining))
    except (OSError, ssl.SSLError) as exc:
        raise DeployError("could not initialize TLS health check") from exc


def apply(release, deploy, ip, host, image):
    compose(release, deploy, ip, image, "up", "-d", "--no-build", "--pull", "missing", "--remove-orphans")
    check_image(release, deploy, ip, image)
    health(host)
    check_image(release, deploy, ip, image)


def read_current(deploy):
    path = deploy / "current.json"
    if not path.exists():
        return None
    try:
        data = json.loads(path.read_text())
        if (not isinstance(data, dict) or not isinstance(data.get("sha"), str)
                or not re.fullmatch(r"[0-9a-f]{40}|[0-9a-f]{64}", data["sha"])
                or not isinstance(data.get("image"), str) or not data["image"]):
            raise ValueError
        release = deploy / "releases" / data["sha"]
        if not (release / "compose.yaml").is_file() or not (release / "compose.deploy.yaml").is_file():
            raise ValueError
        return data
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        raise DeployError("last healthy release metadata is invalid") from exc


def save_current(deploy, sha, image):
    fd, name = tempfile.mkstemp(prefix=".current-", dir=deploy)
    try:
        with os.fdopen(fd, "w") as stream:
            json.dump({"sha": sha, "image": image}, stream)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(name, deploy / "current.json")
    finally:
        if os.path.exists(name):
            os.unlink(name)


def deploy(args):
    deploy_dir = Path(args.deploy_dir)
    if not deploy_dir.is_absolute() or not deploy_dir.is_dir():
        raise DeployError("deploy directory must be an existing absolute directory")
    deploy_dir = deploy_dir.resolve()
    source = Path(args.release_dir).resolve()
    if not re.fullmatch(r"[0-9a-f]{40}|[0-9a-f]{64}", args.sha):
        raise DeployError("SHA must be a full lowercase Git commit hash")
    if not args.image or args.image.startswith("-") or any(c.isspace() for c in args.image):
        raise DeployError("invalid image reference")
    for path in (deploy_dir / ".env", deploy_dir / "certs/server.crt", deploy_dir / "certs/server.key",
                 source / "compose.yaml", source / "compose.deploy.yaml", source / "nginx/default.conf"):
        if not path.is_file():
            raise DeployError("required deployment or release configuration is missing")
    ip = address(deploy_dir / ".env")
    host = hostname(deploy_dir / ".env")
    with (deploy_dir / ".deploy.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        previous = read_current(deploy_dir)
        # Ensure the requested image is already local before touching running containers.
        image_id = command(["docker", "image", "inspect", "--format", "{{.Id}}", args.image])
        if not re.fullmatch(r"sha256:[0-9a-f]{64}", image_id):
            raise DeployError("could not resolve local image ID")
        release = snapshot(deploy_dir, source, args.sha)
        try:
            apply(release, deploy_dir, ip, host, image_id)
            save_current(deploy_dir, args.sha, image_id)
        except (DeployError, OSError) as exc:
            print("Deployment failed; attempting rollback.", file=sys.stderr)
            if previous is None:
                print("Rollback unavailable: no previous healthy release.", file=sys.stderr)
            else:
                try:
                    apply(deploy_dir / "releases" / previous["sha"], deploy_dir, ip, host, previous["image"])
                    print("Previous healthy release restored.", file=sys.stderr)
                except (DeployError, OSError):
                    print("Rollback failed; manual intervention required.", file=sys.stderr)
            raise DeployError("deployment did not succeed") from exc
    print("Deployment healthy.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--deploy-dir", required=True)
    parser.add_argument("--release-dir", required=True)
    parser.add_argument("--image", required=True)
    parser.add_argument("--sha", required=True)
    args = parser.parse_args()
    try:
        deploy(args)
    except (DeployError, OSError):
        print("Deployment failed. Check deployment configuration and host status.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
