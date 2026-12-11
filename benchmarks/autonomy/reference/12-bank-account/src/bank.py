class InsufficientFunds(ValueError):
    pass


class Account:
    def __init__(self, owner, balance=0):
        if balance < 0:
            raise ValueError("initial balance cannot be negative")
        self.owner = owner
        self.balance = balance
        self._history = []

    @staticmethod
    def _check(amount):
        if not amount > 0:
            raise ValueError("amount must be positive")

    def deposit(self, amount):
        self._check(amount)
        self.balance += amount
        self._history.append(("deposit", amount))
        return self.balance

    def withdraw(self, amount):
        self._check(amount)
        if amount > self.balance:
            raise InsufficientFunds("insufficient funds")
        self.balance -= amount
        self._history.append(("withdraw", amount))
        return self.balance

    def transfer(self, other, amount):
        self._check(amount)
        if amount > self.balance:
            raise InsufficientFunds("insufficient funds")
        self.balance -= amount
        other.balance += amount
        self._history.append(("transfer_out", amount))
        other._history.append(("transfer_in", amount))

    def history(self):
        return list(self._history)
