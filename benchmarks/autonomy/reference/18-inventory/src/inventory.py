def _check_qty(qty):
    if not isinstance(qty, int) or isinstance(qty, bool) or qty <= 0:
        raise ValueError("qty must be a positive int")


class Inventory:
    def __init__(self):
        self._qty = {}
        self._price = {}

    def add(self, sku, qty, unit_price=None):
        _check_qty(qty)
        if unit_price is not None and unit_price < 0:
            raise ValueError("unit_price must be >= 0")
        if sku not in self._qty:
            if unit_price is None:
                raise ValueError("unit_price required for new sku")
            self._qty[sku] = 0
        if unit_price is not None:
            self._price[sku] = unit_price
        self._qty[sku] += qty

    def remove(self, sku, qty):
        if sku not in self._qty:
            raise KeyError(sku)
        _check_qty(qty)
        if qty > self._qty[sku]:
            raise ValueError("not enough stock")
        self._qty[sku] -= qty

    def quantity(self, sku):
        return self._qty.get(sku, 0)

    def total_value(self):
        return sum(q * self._price[s] for s, q in self._qty.items())

    def low_stock(self, threshold):
        return sorted(s for s, q in self._qty.items() if q < threshold)
