# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The mainnet fork every fork test reads: the endpoint from NOX_FORK_RPC,
and one block, 26,578,595 unless NOX_FORK_BLOCK names another, so every run
reads the same state. A run that fails on the transport (the endpoint
refuses, times out, drops the connection or answers with a JSON-RPC error)
is reported as an RPC fault and run once more; an assertion or a revert is
a test failure and is never run again."""

import functools
import os
import sys

import requests
from boa.rpc import RPCError

RPC = os.environ.get("NOX_FORK_RPC")
BLOCK = int(os.environ.get("NOX_FORK_BLOCK", "26578595"))

TRANSPORT = (RPCError, requests.exceptions.ConnectionError, requests.exceptions.Timeout,
             requests.exceptions.ChunkedEncodingError, ConnectionError, TimeoutError)


def rpc_retry(test):
    """Runs `test` once more after a transport fault, and only then."""
    @functools.wraps(test)
    def run(*args, **kwargs):
        try:
            return test(*args, **kwargs)
        except TRANSPORT as fault:
            print(f"RPC fault in {test.__name__}, run once more: {fault!r}", file=sys.stderr)
            return test(*args, **kwargs)
    return run
