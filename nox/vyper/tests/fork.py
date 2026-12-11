# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The mainnet fork every fork test reads: the endpoint from NOX_FORK_RPC,
and one block, 26,578,595 unless NOX_FORK_BLOCK names another, so every run
reads the same state. A run that fails on the transport (the endpoint
refuses, times out, drops the connection or answers with a JSON-RPC error)
is reported as an RPC fault and run once more; an endpoint that answers 429
(too many requests) is waited for, 5, 15 and 45 seconds, before each new
run; an assertion or a revert is a test failure and is never run again."""

import functools
import os
import sys
import time

import requests
from boa.rpc import RPCError

RPC = os.environ.get("NOX_FORK_RPC")
BLOCK = int(os.environ.get("NOX_FORK_BLOCK", "26578595"))

TRANSPORT = (RPCError, requests.exceptions.ConnectionError, requests.exceptions.Timeout,
             requests.exceptions.ChunkedEncodingError, ConnectionError, TimeoutError)


BACKOFF = (5, 15, 45)


def limited(fault):
    """The endpoint answered 429: too many requests."""
    response = getattr(fault, "response", None)
    return response is not None and response.status_code == 429


def rpc_retry(test):
    """Runs `test` once more after a transport fault, and only then; after a
    429 answer, waits and runs it again, at most len(BACKOFF) times."""
    @functools.wraps(test)
    def run(*args, **kwargs):
        for wait in BACKOFF:
            try:
                return test(*args, **kwargs)
            except requests.exceptions.HTTPError as fault:
                if not limited(fault):
                    raise
                print(f"RPC 429 in {test.__name__}, wait {wait} s: {fault!r}", file=sys.stderr)
                time.sleep(wait)
            except TRANSPORT as fault:
                print(f"RPC fault in {test.__name__}, run once more: {fault!r}", file=sys.stderr)
                return test(*args, **kwargs)
        return test(*args, **kwargs)
    return run
