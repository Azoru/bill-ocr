import argparse
import importlib.util
import json
from pathlib import Path
from unittest.mock import Mock

import pytest

spec = importlib.util.spec_from_file_location("deploy", Path(__file__).parents[1] / "tools/deploy.py")
deploy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(deploy)

SHA = "a" * 40
OLD = "b" * 40
IMAGE = "sha256:" + "1" * 64
OLD_IMAGE = "sha256:" + "2" * 64


@pytest.fixture
def setup(tmp_path):
    root = tmp_path / "host"
    source = tmp_path / "source"
    (root / "certs").mkdir(parents=True)
    (source / "nginx").mkdir(parents=True)
    (root / ".env").write_text(
        "TAILSCALE_IP=100.100.100.100\nTAILSCALE_HOSTNAME=abc.example.ts.net\nSECRET=do-not-log\n"
    )
    for name in ("server.crt", "server.key"):
        (root / "certs" / name).write_text("fake")
    (source / "compose.yaml").write_text("services: {}")
    (source / "compose.deploy.yaml").write_text("services: {}")
    (source / "nginx/default.conf").write_text("old nginx")
    args = argparse.Namespace(deploy_dir=str(root), release_dir=str(source), image="test:latest", sha=SHA)
    return root, source, args


def old_release(root, source):
    deploy.snapshot(root, source, OLD)
    deploy.save_current(root, OLD, OLD_IMAGE)


def test_success_snapshots_and_records_image_id(setup, monkeypatch):
    root, source, args = setup
    (root / "compose.override.yaml").write_text("user override")
    monkeypatch.setattr(deploy, "command", lambda *a, **kw: IMAGE)
    apply = Mock()
    monkeypatch.setattr(deploy, "apply", apply)
    deploy.deploy(args)
    release = root / "releases" / SHA
    assert json.loads((root / "current.json").read_text()) == {"sha": SHA, "image": IMAGE}
    assert (release / "nginx/default.conf").read_text() == "old nginx"
    assert (release / "compose.override.yaml").read_text() == "user override"
    assert (release / ".env").resolve() == root / ".env"
    assert (release / "certs").resolve() == root / "certs"
    apply.assert_called_once_with(release, root, "100.100.100.100", "abc.example.ts.net", IMAGE)
    (source / "nginx/default.conf").write_text("new nginx")
    assert (release / "nginx/default.conf").read_text() == "old nginx"


@pytest.mark.parametrize("failure", ["apply", "health"])
def test_failure_rolls_back_previous_snapshot(setup, monkeypatch, failure, capsys):
    root, source, args = setup
    old_release(root, source)
    monkeypatch.setattr(deploy, "command", lambda *a, **kw: IMAGE)
    calls = []

    def apply(release, directory, ip, host, image):
        calls.append((release, image))
        if len(calls) == 1:
            raise deploy.DeployError(failure)

    monkeypatch.setattr(deploy, "apply", apply)
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    assert calls == [(root / "releases" / SHA, IMAGE), (root / "releases" / OLD, OLD_IMAGE)]
    assert json.loads((root / "current.json").read_text())["sha"] == OLD
    assert "restored" in capsys.readouterr().err


def test_rollback_failure_and_first_deployment(setup, monkeypatch, capsys):
    root, source, args = setup
    monkeypatch.setattr(deploy, "command", lambda *a, **kw: IMAGE)
    monkeypatch.setattr(deploy, "apply", Mock(side_effect=deploy.DeployError("secret")))
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    assert "no previous healthy release" in capsys.readouterr().err
    old_release(root, source)
    args.sha = "c" * 40
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    output = capsys.readouterr().err
    assert "Rollback failed" in output
    assert "secret" not in output


def test_compose_uses_snapshot_and_persistent_settings(setup, monkeypatch):
    root, source, _ = setup
    release = deploy.snapshot(root, source, SHA)
    run = Mock(return_value="")
    monkeypatch.setenv("OPENAI_API_KEY", "ambient-key")
    monkeypatch.setattr(deploy, "command", run)
    deploy.compose(release, root, "100.100.100.100", IMAGE, "up", "-d", "--no-build")
    cmd = run.call_args.args[0]
    env = run.call_args.kwargs["env"]
    assert cmd[cmd.index("--project-name") + 1] == "v-orc"
    assert str(release / "compose.deploy.yaml") in cmd
    assert str(root / ".env") in cmd
    assert env["APP_IMAGE"] == IMAGE and env["DEPLOY_DIR"] == str(root)
    assert "OPENAI_API_KEY" not in env
    assert "--no-build" in cmd


def test_apply_verifies_image_and_health(setup, monkeypatch):
    root, source, _ = setup
    release = deploy.snapshot(root, source, SHA)
    compose = Mock()
    verify = Mock()
    health = Mock()
    monkeypatch.setattr(deploy, "compose", compose)
    monkeypatch.setattr(deploy, "check_image", verify)
    monkeypatch.setattr(deploy, "health", health)
    deploy.apply(release, root, "100.100.100.100", "abc.example.ts.net", IMAGE)
    assert "--pull" in compose.call_args.args and "missing" in compose.call_args.args
    assert verify.call_count == 2
    health.assert_called_once()


def test_image_mismatch_rejected(setup, monkeypatch):
    root, source, _ = setup
    release = deploy.snapshot(root, source, SHA)
    monkeypatch.setattr(deploy, "command", Mock(side_effect=[IMAGE, OLD_IMAGE]))
    monkeypatch.setattr(deploy, "compose", lambda *a: "container")
    with pytest.raises(deploy.DeployError, match="does not match"):
        deploy.check_image(release, root, "100.100.100.100", IMAGE)


def test_health_uses_certificate_and_both_endpoints(monkeypatch):
    response = Mock()
    response.__enter__ = Mock(return_value=response)
    response.__exit__ = Mock(return_value=False)
    response.status = 200
    response.read.return_value = b"ok"
    opener = Mock()
    opener.open.return_value = response
    context = Mock()
    create = Mock(return_value=context)
    monkeypatch.setattr(deploy.ssl, "create_default_context", create)
    monkeypatch.setattr(deploy.urllib.request, "build_opener", lambda *a: opener)
    deploy.health("abc.example.ts.net")
    create.assert_called_once_with()
    assert [x.args[0] for x in opener.open.call_args_list] == [
        "https://abc.example.ts.net/ocr/", "https://abc.example.ts.net/ocr/_stcore/health"
    ]


def test_health_timeout_is_bounded(monkeypatch):
    opener = Mock()
    opener.open.side_effect = OSError("secret")
    monkeypatch.setattr(deploy.ssl, "create_default_context", lambda **kw: Mock())
    monkeypatch.setattr(deploy.urllib.request, "build_opener", lambda *a: opener)
    clock = iter([0, 1, 61])
    monkeypatch.setattr(deploy.time, "monotonic", lambda: next(clock))
    with pytest.raises(deploy.DeployError, match="timed out"):
        deploy.health("abc.example.ts.net")


def test_missing_config_and_invalid_ip_fail_before_docker(setup, monkeypatch):
    root, _, args = setup
    command = Mock()
    monkeypatch.setattr(deploy, "command", command)
    (root / "certs/server.key").unlink()
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    (root / "certs/server.key").write_text("fake")
    (root / ".env").write_text("TAILSCALE_IP=not-an-ip\n")
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    command.assert_not_called()


@pytest.mark.parametrize("value", ["", "100.100.100.100", "abc.example.ts.net/path", "-abc.example.ts.net"])
def test_invalid_hostname_fails_before_docker(setup, monkeypatch, value):
    root, _, args = setup
    (root / ".env").write_text(f"TAILSCALE_IP=100.100.100.100\nTAILSCALE_HOSTNAME={value}\n")
    command = Mock()
    monkeypatch.setattr(deploy, "command", command)
    with pytest.raises(deploy.DeployError):
        deploy.deploy(args)
    command.assert_not_called()


def test_existing_snapshot_not_overwritten(setup, monkeypatch):
    root, source, args = setup
    deploy.snapshot(root, source, SHA)
    monkeypatch.setattr(deploy, "command", lambda *a, **kw: IMAGE)
    with pytest.raises(deploy.DeployError, match="already exists"):
        deploy.deploy(args)


def test_docker_errors_do_not_expose_output(monkeypatch):
    def run(*args, **kwargs):
        raise deploy.subprocess.CalledProcessError(1, args[0], stderr="secret")
    monkeypatch.setattr(deploy.subprocess, "run", run)
    with pytest.raises(deploy.DeployError) as error:
        deploy.command(["docker"])
    assert "secret" not in str(error.value)
