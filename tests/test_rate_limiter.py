import asyncio
from types import SimpleNamespace

import pytest

from v_orc.rate_limiter import RateLimiter


def test_sliding_window_and_retries(monkeypatch):
    # Shorten only the window for a fast real-scheduler test.
    monkeypatch.setattr("v_orc.rate_limiter._WINDOW_SECONDS", 0.12)

    async def run():
        limiter = RateLimiter(max_concurrency=3, max_rpm=5, ratio=0.4)
        starts = []

        async def attempt():
            async with limiter:
                starts.append(asyncio.get_running_loop().time())

        await attempt()
        await asyncio.sleep(0.06)
        await attempt()
        # Each attempt, including a retry, consumes another start.
        await asyncio.gather(attempt(), attempt())
        assert starts[2] - starts[0] >= 0.115
        assert starts[3] - starts[1] >= 0.115
        assert starts[3] - starts[2] >= 0.035

    asyncio.run(run())


def test_window_is_60_seconds(monkeypatch):
    import v_orc.rate_limiter as module

    async def run():
        now = [100.0]
        monkeypatch.setattr(module, "time", SimpleNamespace(monotonic=lambda: now[0]))
        limiter = RateLimiter(1, 1, ratio=1.0)
        async with limiter:
            pass
        now[0] += 59.999
        waiting = asyncio.create_task(limiter.__aenter__())
        await asyncio.sleep(0)
        assert not waiting.done()
        now[0] += 0.001
        limiter._changed.set()
        await waiting
        await limiter.__aexit__(None, None, None)

    asyncio.run(run())


def test_freed_slot_starts_without_waiting_for_other_active_request():
    async def run():
        limiter = RateLimiter(2, 100)
        long_started = asyncio.Event()
        release_long = asyncio.Event()
        short_started = asyncio.Event()
        release_short = asyncio.Event()
        third_started = asyncio.Event()
        active = 0
        peak = 0

        async def request(started, release):
            nonlocal active, peak
            async with limiter:
                active += 1
                peak = max(peak, active)
                started.set()
                await release.wait()
                active -= 1

        first = asyncio.create_task(request(long_started, release_long))
        second = asyncio.create_task(request(short_started, release_short))
        await asyncio.gather(long_started.wait(), short_started.wait())
        third = asyncio.create_task(request(third_started, release_long))
        await asyncio.sleep(0)
        assert not third_started.is_set()
        release_short.set()
        await asyncio.wait_for(third_started.wait(), 1)
        assert not first.done()
        assert peak == 2
        release_long.set()
        await asyncio.gather(first, second, third)

    asyncio.run(run())


def test_cancellation_releases_slot_and_cancelled_waiters_do_not_consume_one():
    async def run():
        limiter = RateLimiter(1, 10)
        started = asyncio.Event()

        async def active_request():
            async with limiter:
                started.set()
                await asyncio.Event().wait()

        active = asyncio.create_task(active_request())
        await started.wait()
        waiter = asyncio.create_task(limiter.__aenter__())
        await asyncio.sleep(0)
        waiter.cancel()
        with pytest.raises(asyncio.CancelledError):
            await waiter
        active.cancel()
        with pytest.raises(asyncio.CancelledError):
            await active
        async with asyncio.timeout(1):
            async with limiter:
                pass
        assert len(limiter._starts) == 2

    asyncio.run(run())


def test_cancelled_rate_waiter_does_not_consume_start(monkeypatch):
    monkeypatch.setattr("v_orc.rate_limiter._WINDOW_SECONDS", 0.05)

    async def run():
        limiter = RateLimiter(1, 1, ratio=1.0)
        async with limiter:
            pass
        waiter = asyncio.create_task(limiter.__aenter__())
        await asyncio.sleep(0)
        waiter.cancel()
        with pytest.raises(asyncio.CancelledError):
            await waiter
        async with asyncio.timeout(1):
            async with limiter:
                pass
        assert len(limiter._starts) == 1

    asyncio.run(run())


@pytest.mark.parametrize(
    "concurrency,rpm,ratio",
    [
        (0, 10, 1), (-1, 10, 1), (1.5, 10, 1), (True, 10, 1),
        (1, 0, 1), (1, -1, 1), (1, 1.5, 1), (1, True, 1),
        (1, 10, 0), (1, 10, -0.1), (1, 10, 1.1), (1, 10, True),
        (1, 10, float("nan")), (1, 10, float("inf")), (1, 10, "0.5"),
        (1, 1, 0.5),
    ],
)
def test_invalid_limits(concurrency, rpm, ratio):
    with pytest.raises(ValueError):
        RateLimiter(concurrency, rpm, ratio)
