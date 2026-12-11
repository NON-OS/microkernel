class UnknownAccount(KeyError):
    pass


class InsufficientFunds(ValueError):
    pass


def _check_amount(amount):
    if not isinstance(amount, int) or isinstance(amount, bool) or amount <= 0:
        raise ValueError("amount must be a positive int")


class Ledger:
    def __init__(self):
        self._bal = {}
        self._hist = []

    def open(self, name, balance=0):
        if name in self._bal:
            raise ValueError("account exists")
        if not isinstance(balance, int) or balance < 0:
            raise ValueError("bad opening balance")
        self._bal[name] = balance

    def _get(self, name):
        if name not in self._bal:
            raise UnknownAccount(name)
        return self._bal[name]

    def balance(self, name):
        return self._get(name)

    def accounts(self):
        return dict(self._bal)

    def deposit(self, name, amount):
        self._get(name)
        _check_amount(amount)
        self._bal[name] += amount
        self._hist.append(("deposit", name, amount))

    def withdraw(self, name, amount):
        bal = self._get(name)
        _check_amount(amount)
        if amount > bal:
            raise InsufficientFunds(name)
        self._bal[name] -= amount
        self._hist.append(("withdraw", name, amount))

    def transfer(self, src, dst, amount):
        bal = self._get(src)
        self._get(dst)
        _check_amount(amount)
        if amount > bal:
            raise InsufficientFunds(src)
        self._bal[src] -= amount
        self._bal[dst] += amount
        self._hist.append(("transfer", src, dst, amount))

    def history(self):
        return list(self._hist)
