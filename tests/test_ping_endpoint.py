import importlib.util
from pathlib import Path
from unittest.mock import MagicMock

spec = importlib.util.spec_from_file_location("ping_endpoint", Path(__file__).resolve().parents[1] / "tools/ping_endpoint.py")
ping_endpoint = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ping_endpoint)
from v_orc.ocr import APIConfig, ConfigurationError


def test_ping_retrieves_configured_model(monkeypatch):
    config = APIConfig("https://example.org/v1", "vision-model", "secret")
    client = MagicMock()
    client.__enter__.return_value = client
    factory = MagicMock(return_value=client)
    monkeypatch.setattr(ping_endpoint, "load_config", lambda: config)
    monkeypatch.setattr(ping_endpoint, "OpenAI", factory)
    assert ping_endpoint.main() == 0
    factory.assert_called_once_with(api_key="secret", base_url=config.base_url, timeout=15, max_retries=0)
    client.models.retrieve.assert_called_once_with("vision-model")


def test_ping_missing_configuration(monkeypatch):
    def missing():
        raise ConfigurationError("missing")

    monkeypatch.setattr(ping_endpoint, "load_config", missing)
    assert ping_endpoint.main() == 1


def test_ping_failure_prints_traceback(monkeypatch):
    config = APIConfig("https://example.org/v1", "vision-model", "secret")
    client = MagicMock()
    client.__enter__.return_value = client
    client.models.retrieve.side_effect = RuntimeError("secret invoice data")
    monkeypatch.setattr(ping_endpoint, "load_config", lambda: config)
    monkeypatch.setattr(ping_endpoint, "OpenAI", lambda **kwargs: client)
    traceback = MagicMock()
    monkeypatch.setattr(ping_endpoint.console, "print_exception", traceback)
    assert ping_endpoint.main() == 1
    traceback.assert_called_once_with(show_locals=False, max_frames=0)
