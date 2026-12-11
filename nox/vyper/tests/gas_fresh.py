# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every measured call as a transaction of its own (review G1). titanoboa
keeps the EIP-2929 access sets of everything done before a call, deploys
included, so a call measured right after a deploy finds the accounts and
slots it touches warm and reads low, by 2,500 gas per cold account and
2,000 per cold slot.

fresh(): earlier writes committed and the access sets emptied, as at the
start of a real transaction; for calls that write storage. It drops the
checkpoints titanoboa reverts to, so its test is marked ignore_isolation
and uses no module fixture.

cold(): the access sets empty for the calls inside it only, the earlier
ones restored after, so every checkpoint survives; for calls that write
no storage, where committing changes nothing."""

from contextlib import contextmanager

import boa
from eth.db.backends.memory import MemoryDB
from eth.db.journal import JournalDB


def fresh():
    boa.env.evm.vm.state.lock_changes()
    boa.env.evm.reset_access_counters()


@contextmanager
def cold():
    db = boa.env.evm.vm.state._account_db
    # A private py-evm field: if an upgrade moves it, fail rather than measure warm.
    assert hasattr(db, "_journal_accessed_state"), "py-evm access journal moved"
    saved = db._journal_accessed_state
    db._journal_accessed_state = JournalDB(MemoryDB())
    try:
        yield
    finally:
        db._journal_accessed_state = saved
