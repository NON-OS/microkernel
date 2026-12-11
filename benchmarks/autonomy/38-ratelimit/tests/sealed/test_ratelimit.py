import pytest

from ratelimit import ManualClock, TokenBucket, KeyedLimiter
from ratelimit.clock import ManualClock as MC2
from ratelimit.bucket import TokenBucket as TB2, KeyedLimiter as KL2


def test_clock():
    assert MC2 is ManualClock and TB2 is TokenBucket and KL2 is KeyedLimiter
    c = ManualClock(10.0)
    assert c.now() == 10.0
    c.advance(2.5)
    assert c.now() == 12.5
    with pytest.raises(ValueError):
        c.advance(-1)
    assert ManualClock().now() == 0.0


def test_burst_then_deny():
    c = ManualClock()
    b = TokenBucket(3, 1.0, c)
    assert b.tokens() == 3
    assert [b.allow() for _ in range(4)] == [True, True, True, False]
    assert b.tokens() == 0


def test_refill_rate_and_cap():
    c = ManualClock()
    b = TokenBucket(4, 2.0, c)
    assert b.allow(4)
    c.advance(0.5)
    assert b.tokens() == 1.0
    assert not b.allow(2)
    assert b.tokens() == 1.0
    c.advance(0.5)
    assert b.allow(2)
    c.advance(100)
    assert b.tokens() == 4


def test_zero_rate_never_refills():
    c = ManualClock()
    b = TokenBucket(1, 0, c)
    assert b.allow()
    c.advance(1000)
    assert not b.allow()


def test_errors():
    c = ManualClock()
    with pytest.raises(ValueError):
        TokenBucket(0, 1, c)
    with pytest.raises(ValueError):
        TokenBucket(2, -1, c)
    b = TokenBucket(2, 1, c)
    with pytest.raises(ValueError):
        b.allow(3)
    with pytest.raises(ValueError):
        b.allow(0)


def test_keyed_limiter():
    c = ManualClock()
    k = KeyedLimiter(2, 0.5, c)
    assert k.allow("a") and k.allow("a")
    assert not k.allow("a")
    assert k.allow("b", 2)
    c.advance(2)
    assert k.allow("a")
    assert not k.allow("a")
    assert k.allow("b")
