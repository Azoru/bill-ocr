import asyncio
import base64
from io import BytesIO
from types import SimpleNamespace
from unittest.mock import AsyncMock, MagicMock

import pytest
from PIL import Image

from v_orc.ocr import (
    SYSTEM_PROMPT,
    APIConfig,
    ConfigurationError,
    InvalidImageError,
    load_config,
    read_image,
    recognize,
)


def image_bytes(mode="RGB", image_format="PNG"):
    buffer = BytesIO()
    Image.new(mode, (4, 3)).save(buffer, format=image_format)
    return buffer.getvalue()


@pytest.mark.parametrize("image_format", ["PNG", "JPEG", "WEBP"])
def test_read_image_supported_formats(image_format):
    image = read_image(image_bytes(image_format=image_format))
    assert image.size == (4, 3)
    assert image.mode == "RGB"


@pytest.mark.parametrize(
    "size, expected",
    [((2048, 1024), (1024, 512)), ((1024, 2048), (512, 1024)),
     ((2048, 2048), (1024, 1024)), ((1024, 700), (1024, 700)), ((400, 200), (400, 200))],
)
def test_read_image_resizes_without_upscaling(size, expected):
    buffer = BytesIO()
    Image.new("RGB", size).save(buffer, format="PNG")
    assert read_image(buffer.getvalue()).size == expected


def test_read_image_converts_grayscale():
    assert read_image(image_bytes(mode="L")).mode == "RGB"


@pytest.mark.parametrize("data", [b"", b"not an image", b"\x89PNG\r\n\x1a\n"])
def test_read_image_rejects_invalid_content(data):
    with pytest.raises(InvalidImageError):
        read_image(data)


def test_read_image_rejects_large_dimensions(monkeypatch):
    monkeypatch.setattr("v_orc.ocr.MAX_IMAGE_PIXELS", 10)
    with pytest.raises(InvalidImageError, match="quá lớn"):
        read_image(image_bytes())


def test_rejects_unsupported_image_format():
    with pytest.raises(InvalidImageError, match="Chỉ hỗ trợ"):
        read_image(image_bytes(image_format="BMP"))


@pytest.fixture
def clean_env(monkeypatch):
    for name in ("OPENAI_BASE_URL", "OPENAI_MODEL", "OPENAI_API_KEY"):
        monkeypatch.delenv(name, raising=False)


def test_load_config_from_env_file(tmp_path, clean_env):
    path = tmp_path / ".env"
    path.write_text('OPENAI_BASE_URL=https://example.org/v1\nOPENAI_MODEL=test-model\nOPENAI_API_KEY="secret"\n')
    config = load_config(path)
    assert config == APIConfig("https://example.org/v1", "test-model", "secret")
    assert "secret" not in repr(config)


def test_environment_overrides_file(tmp_path, clean_env, monkeypatch):
    path = tmp_path / ".env"
    path.write_text("OPENAI_BASE_URL=https://example.org/v1\nOPENAI_MODEL=old\nOPENAI_API_KEY=key\n")
    monkeypatch.setenv("OPENAI_MODEL", "new")
    assert load_config(path).model == "new"


def test_config_reports_missing_names_not_values(tmp_path, clean_env):
    with pytest.raises(ConfigurationError, match="OPENAI_BASE_URL, OPENAI_MODEL, OPENAI_API_KEY"):
        load_config(tmp_path / ".env")


def test_recognize_sends_image_and_preserves_vietnamese(monkeypatch):
    client = MagicMock()
    client.chat.completions.create = AsyncMock(return_value=SimpleNamespace(
        choices=[SimpleNamespace(finish_reason="stop", message=SimpleNamespace(
            content="Hóa đơn: Cà phê sữa đá — 25.000 ₫", refusal=None
        ))]
    ))
    image = Image.new("RGB", (4, 3))
    result = asyncio.run(recognize(image, APIConfig("https://example.org/v1", "vision", "secret"), client))
    assert result == "Hóa đơn: Cà phê sữa đá — 25.000 ₫"
    request = client.chat.completions.create.call_args.kwargs
    assert request["model"] == "vision"
    assert request["messages"][0] == {"role": "system", "content": SYSTEM_PROMPT}
    assert "| --- | --- |" in SYSTEM_PROMPT
    assert "khối mã" in SYSTEM_PROMPT
    assert request["messages"][1]["role"] == "user"
    content = request["messages"][1]["content"]
    assert "tiếng Việt" in content[0]["text"]
    prefix, encoded = content[1]["image_url"]["url"].split(",", 1)
    assert prefix == "data:image/png;base64"
    assert Image.open(BytesIO(base64.b64decode(encoded))).size == (4, 3)


@pytest.mark.parametrize("finish_reason,refusal", [("length", None), ("stop", "refused")])
def test_recognize_rejects_truncated_or_refused_output(monkeypatch, finish_reason, refusal):
    client = MagicMock()
    client.chat.completions.create = AsyncMock(return_value=SimpleNamespace(
        choices=[SimpleNamespace(finish_reason=finish_reason, message=SimpleNamespace(content="", refusal=refusal))]
    ))
    with pytest.raises(ValueError):
        asyncio.run(recognize(Image.new("RGB", (1, 1)), APIConfig("https://example.org", "model", "key"), client))


def test_recognize_rejects_empty_choices(monkeypatch):
    client = MagicMock()
    client.chat.completions.create = AsyncMock(return_value=SimpleNamespace(choices=[]))
    with pytest.raises(ValueError, match="không trả về"):
        asyncio.run(recognize(Image.new("RGB", (1, 1)), APIConfig("https://example.org", "model", "key"), client))
