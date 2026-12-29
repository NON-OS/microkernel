# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet's cases, end to end, and what holds each one.

Each case names the host tests of the wallet's own code that hold it, by a
part of their name, in the crates the runner tests (CRATES), the steps a
local fork of mainnet adds where anvil runs (FORK), and what only a started
image can show. A case passes only when every name part matches at least
one test and every test it matches passed: a part that matches nothing is
a failure, never a pass."""

# Crates the runner tests, each once, in release: the name a case uses for
# it, and its directory under userland/.
CRATES = {
    "proofs": "wallet_proofs",
    "screens": "wallet_screen_proofs",
    "backup": "nonos_backup",
}

# Steps on the fork, by name: what each runs (run.py: fork_step).
FORK = {
    "devnet": "nox/vyper/tools/devnet.py on the fork: mainnet $NOX moved, "
    "bought and metered by signed transactions",
    "shield": "nox/vyper/tests/test_shield_fork.py on the node: deposit ETH "
    "and NOX, a private transfer, both withdrawn to empty accounts",
}

# Cases in the order a person meets them. `needs` names a change not in
# this tree; the case is said as waiting for it until its tests exist.
CASES = [
    {
        "case": "create a wallet, 24 words with the LONEWOLF tag",
        "tests": [("proofs", "keyring_words24"), ("proofs", "keyring_words_tag"),
                  ("proofs", "keyring_derive_path")],
        "image": "the keyring capsule drawing the words from the machine's entropy",
    },
    {
        "case": "save an encrypted backup of the words",
        "tests": [("backup", "tests::kat"), ("backup", "tests::changed"),
                  ("backup", "tests::rules"), ("backup", "tests::jobs"),
                  ("backup", "tests::wires"), ("screens", "views::")],
        "image": "Argon2id at 64 MiB on the keyring heap and the file on /data",
    },
    {
        "case": "wipe, then restore from the backup file",
        "tests": [("backup", "tests::jobs::a_file_opened_to_be_restored"),
                  ("backup", "tests::jobs::a_file_that_opens_to_no_phrase"),
                  ("backup", "tests::wires::a_restore_is_asked_whole"),
                  ("proofs", "take_backup_tests::"),
                  ("proofs", "power_lost_while_a_backup_is_restored"),
                  ("screens", "faults::a_restore_ends_when_the_keyring"),
                  ("screens", "views::")],
        "image": "the file read from /data and the keyring opening it",
    },
    {
        "case": "restore from the words, same addresses on both sides",
        "tests": [("proofs", "accounts_scan"), ("proofs", "keyring_derive_path"),
                  ("screens", "senders::the_settle_account_signs")],
        "image": "the scan's reads of each address on a node",
    },
    {
        "case": "receive on both sides",
        "tests": [("proofs", "address_text"), ("proofs", "copy_rule"),
                  ("screens", "views::")],
        "image": "the QR read by a phone and the clipboard shared with other apps",
    },
    {
        "case": "send ETH, NOX and USDC",
        "tests": [("proofs", "send_tests"), ("proofs", "keyring_tx_fields"),
                  ("proofs", "review_gate"), ("proofs", "send_broadcast"),
                  ("screens", "senders::a_settle_takes")],
        "fork": ["devnet"],
        "image": "the review's batch to the node, the keyring's signature and the broadcast",
    },
    {
        "case": "deposit into the pool",
        "tests": [("proofs", "shield_pool_check"), ("proofs", "shield_pool_plan")],
        "fork": ["shield"],
        "image": "the shield capsule's plan of the deposit calls",
    },
    {
        "case": "private send to a second wallet, from the settle account",
        "tests": [("proofs", "shield_pool_spend_check"), ("proofs", "sent_settle"),
                  ("screens", "senders::")],
        "fork": ["shield"],
        "image": "the proof made in the shield capsule and the settle signed by account 1",
    },
    {
        "case": "the second wallet receives it",
        "tests": [("proofs", "landed_tests"), ("proofs", "shield_pool_view")],
        "fork": ["shield"],
        "image": "the second wallet's shield scanning the pool's records",
    },
    {
        "case": "withdraw",
        "tests": [("proofs", "withdrawal_refusal"), ("proofs", "shield_pool_spend_check")],
        "fork": ["shield"],
        "image": "the withdrawal proved in the shield capsule",
    },
    {
        "case": "Activity on both sides after a restart",
        "tests": [("proofs", "sent_tests"), ("proofs", "keep_tests")],
        "image": "the ledger and the shield log read back from /data after a reboot",
    },
    {
        "case": "node down",
        "tests": [("proofs", "send_refusal"), ("proofs", "fetch_tests")],
        "image": "a host that does not answer over Tor or Nym",
    },
    {
        "case": "two nodes that disagree",
        "tests": [("proofs", "sent_hosts"), ("proofs", "rpc_hostile")],
        "image": "two hosts of the route answering different heads",
    },
    {
        "case": "slow node",
        "tests": [("proofs", "gather_sliced"), ("proofs", "settle_heard")],
        "image": "an answer arriving in slices over the route",
    },
    {
        "case": "stuck payment and its replacement",
        "tests": [("proofs", "sent_fate"), ("proofs", "sent_nonce")],
        "image": "a payment held in a node's pool and another one taking its nonce",
    },
    {
        "case": "fee rise between review and send",
        "tests": [("proofs", "fees_tests"), ("screens", "hold_rules")],
        "image": "the base fee rising on the node while the hold is under way",
    },
    {
        "case": "the keyring stops answering or restarts",
        "tests": [("screens", "faults::"), ("backup", "tests::jobs")],
        "image": "the keyring capsule stopped and started again under the wallet",
    },
    {
        "case": "app closed at each step",
        "tests": [("backup", "tests::power"), ("proofs", "keep_tests"),
                  ("proofs", "replace_tests")],
        "image": "the window closed and reopened, and power cut, on a started image",
    },
]
