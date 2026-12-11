class TokenBucket:
    def __init__(self, capacity, rate, clock):
        if capacity <= 0:
            raise ValueError("capacity must be positive")
        if rate < 0:
            raise ValueError("rate must be >= 0")
        self.capacity = capacity
        self.rate = rate
        self.clock = clock
        self._tokens = float(capacity)
        self._last = clock.now()

    def _refill(self):
        now = self.clock.now()
        if now > self._last:
            self._tokens = min(float(self.capacity), self._tokens + (now - self._last) * self.rate)
        self._last = now

    def tokens(self):
        self._refill()
        return self._tokens

    def allow(self, n=1):
        if n <= 0 or n > self.capacity:
            raise ValueError("bad token count")
        self._refill()
        if self._tokens >= n:
            self._tokens -= n
            return True
        return False


class KeyedLimiter:
    def __init__(self, capacity, rate, clock):
        TokenBucket(capacity, rate, clock)  # validate early
        self.capacity, self.rate, self.clock = capacity, rate, clock
        self._buckets = {}

    def allow(self, key, n=1):
        b = self._buckets.get(key)
        if b is None:
            b = self._buckets[key] = TokenBucket(self.capacity, self.rate, self.clock)
        return b.allow(n)
