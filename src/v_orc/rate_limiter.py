"""Concurrency and sliding-window request-start limits for asyncio tasks."""

import asyncio
import math
import time
from collections import deque

_WINDOW_SECONDS = 60.0


class RateLimiter:
    """Limit concurrent requests and their starts in each rolling 60 seconds.

    Use ``async with limiter`` around each individual attempt, including retries.
    A limiter is intended for use on a single asyncio event loop.
    """

    def __init__(self, max_concurrency: int, max_rpm: int, ratio: float = 0.8):
        for name, value in (("max_concurrency", max_concurrency), ("max_rpm", max_rpm)):
            if isinstance(value, bool) or not isinstance(value, int) or value < 1:
                raise ValueError(f"{name} must be a positive integer")
        if isinstance(ratio, bool) or not isinstance(ratio, (int, float)) or not 0 < ratio <= 1:
            raise ValueError("ratio must be a number greater than 0 and at most 1")
        effective_rpm = math.floor(ratio * max_rpm)
        if effective_rpm < 1:
            raise ValueError("floor(ratio * max_rpm) must be at least 1")

        self._max_concurrency = max_concurrency
        self._max_rpm = effective_rpm
        self._active = 0
        self._starts = deque()
        self._changed = asyncio.Event()

    async def __aenter__(self):
        while True:
            now = time.monotonic()
            while self._starts and now - self._starts[0] >= _WINDOW_SECONDS:
                self._starts.popleft()
            if self._active < self._max_concurrency and len(self._starts) < self._max_rpm:
                self._active += 1
                self._starts.append(now)
                return self

            self._changed.clear()
            if self._active >= self._max_concurrency:
                await self._changed.wait()
            else:
                delay = max(0, _WINDOW_SECONDS - (now - self._starts[0]))
                try:
                    await asyncio.wait_for(self._changed.wait(), timeout=delay)
                except TimeoutError:
                    pass

    async def __aexit__(self, exc_type, exc_value, traceback):
        self._active -= 1
        self._changed.set()
