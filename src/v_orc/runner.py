"""Shared event loop and rate-limited asynchronous OCR batches."""

import asyncio
import threading

from loguru import logger
from openai import AsyncOpenAI

from v_orc.ocr import recognize
from v_orc.rate_limiter import RateLimiter


class Runner:
    def __init__(self, concurrency, max_rpm, ratio):
        self.loop = asyncio.new_event_loop()
        self.limiter = RateLimiter(concurrency, max_rpm, ratio)
        self.thread = threading.Thread(target=self.loop.run_forever, daemon=True)
        self.thread.start()

    async def process(self, images, config):
        async with AsyncOpenAI(api_key=config.api_key, base_url=config.base_url, timeout=60, max_retries=0) as client:
            async def process_one(index, image):
                for attempt in range(3):
                    try:
                        async with self.limiter:
                            text = await recognize(image, config, client)
                        return index, (text, None)
                    except Exception:  # noqa: BLE001 - failures are isolated per image
                        logger.warning("Nhận dạng ảnh thất bại, lần thử {}/3", attempt + 1)
                        if attempt == 2:
                            return index, (None, "Nhận dạng thất bại sau 3 lần thử.")
                raise AssertionError("unreachable")

            return dict(await asyncio.gather(*(process_one(index, image) for index, image in images)))

    def submit(self, images, config):
        return asyncio.run_coroutine_threadsafe(self.process(images, config), self.loop).result()


_runner = None
_runner_settings = None
_runner_lock = threading.Lock()


def get_runner(concurrency, max_rpm, ratio):
    global _runner, _runner_settings
    settings = (concurrency, max_rpm, ratio)
    with _runner_lock:
        if _runner is None:
            _runner = Runner(*settings)
            _runner_settings = settings
        elif _runner_settings != settings:
            raise ValueError("Cấu hình rate limiter đã thay đổi; hãy khởi động lại ứng dụng.")
        return _runner
