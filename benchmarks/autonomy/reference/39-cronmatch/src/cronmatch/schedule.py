from datetime import datetime, timedelta

from .fields import parse_field, CronError


class Schedule:
    def __init__(self, expr):
        parts = expr.split()
        if len(parts) != 5:
            raise CronError("need 5 fields")
        bounds = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 6)]
        self.minute, self.hour, self.dom, self.month, self.dow = (
            set(parse_field(p, lo, hi)) for p, (lo, hi) in zip(parts, bounds))

    def _day_ok(self, d):
        return (d.month in self.month and d.day in self.dom
                and (d.isoweekday() % 7) in self.dow)

    def matches(self, dt):
        return self._day_ok(dt) and dt.hour in self.hour and dt.minute in self.minute

    def next_after(self, dt):
        start = dt.replace(second=0, microsecond=0) + timedelta(minutes=1)
        day = datetime(start.year, start.month, start.day)
        limit = day + timedelta(days=366 * 5)
        while day <= limit:
            if self._day_ok(day):
                for h in sorted(self.hour):
                    for m in sorted(self.minute):
                        cand = day.replace(hour=h, minute=m)
                        if cand >= start:
                            return cand
            day += timedelta(days=1)
        return None
