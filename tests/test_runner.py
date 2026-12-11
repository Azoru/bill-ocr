from unittest.mock import AsyncMock, MagicMock

import pytest

from v_orc.cli import parse_args
from v_orc.ocr import APIConfig
from v_orc.runner import Runner


def test_retry_and_isolation(monkeypatch):
    client = MagicMock()
    client.__aenter__ = AsyncMock(return_value=client)
    client.__aexit__ = AsyncMock(return_value=None)
    factory = MagicMock(return_value=client)
    monkeypatch.setattr("v_orc.runner.AsyncOpenAI", factory)
    attempts = {0: 0, 1: 0}

    async def recognize(image, config, client):
        index = image
        attempts[index] += 1
        if index == 1 or attempts[index] < 3:
            raise RuntimeError("error")
        return "Kết quả"

    monkeypatch.setattr("v_orc.runner.recognize", recognize)
    runner = Runner(2, 100, 0.8)
    try:
        result = runner.submit([(0, 0), (1, 1)], APIConfig("https://example.org/v1", "model", "key"))
        assert result[0] == ("Kết quả", None)
        assert result[1][0] is None
        assert attempts == {0: 3, 1: 3}
        factory.assert_called_once_with(api_key="key", base_url="https://example.org/v1", timeout=60, max_retries=0)
    finally:
        runner.loop.call_soon_threadsafe(runner.loop.stop)
        runner.thread.join()
        runner.loop.close()


def test_cli_options():
    settings = parse_args(["--concurrency", "5", "--max-rpm", "100", "--ratio", "0.7"])
    assert (settings.concurrency, settings.max_rpm, settings.ratio) == (5, 100, 0.7)
    assert parse_args([]).ratio == 0.8


@pytest.mark.parametrize("args", [["--concurrency", "0"], ["--max-rpm", "0"], ["--ratio", "nan"], ["--max-rpm", "1"]])
def test_cli_rejects_invalid_settings(args):
    with pytest.raises(SystemExit):
        parse_args(args)
