# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test only: what NoxEnrolment reads from the bond. The test names
        the enrolment it pairs with before deploying it, and says whether a
        jury can be drawn. Never deployed.
"""

nox: public(address)
enrolment: public(address)
juryReady: public(bool)


@deploy
def __init__(token: address):
    self.nox = token
    self.juryReady = True


@external
def pair(enrolment_: address):
    self.enrolment = enrolment_


@external
def set_ready(ready: bool):
    self.juryReady = ready

