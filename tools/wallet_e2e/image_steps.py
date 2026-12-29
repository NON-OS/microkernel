# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a person does in the wallet of a started image for each case of
cases.CASES, what the node is made to do first (image.py: NODE), and what
the screen must show. Keyed by the case's own words, so a case added there
and missing here is refused by image.py rather than left out."""

STEPS = {
    "create a wallet, 24 words with the LONEWOLF tag": {
        "do": "Open the wallet and choose Create. Write the 24 words down.",
        "expect": "24 words, then Home with an Ethereum and a Private side",
    },
    "save an encrypted backup of the words": {
        "do": "Settings, Save an encrypted backup of the words: a 12-character "
              "password typed twice, then Save.",
        "expect": "Saved, after the seconds counted, with the file named",
    },
    "wipe, then restore from the backup file": {
        "do": "Settings, “Remove this wallet from this computer”; then "
              "“Restore from a backup file” with the same password.",
        "expect": "the same 0x address and the same nox1 fingerprint as before",
    },
    "restore from the words, same addresses on both sides": {
        "do": "“Remove this wallet from this computer” again, then "
              "“Restore from words” with the 24 words.",
        "expect": "the same 0x address, nox1 fingerprint and settle account",
    },
    "receive on both sides": {
        "do": "Receive on the Ethereum side, then on the Private side.",
        "expect": "the 0x QR and text; the nox1 QR, fingerprint and the "
                  "Private side's 0x account",
    },
    "send ETH, NOX and USDC": {
        "node": "fund",
        "do": "Send 0.01 ETH, 1 NOX and 1 USDC to the second development "
              "account, each held to sign.",
        "expect": "each review, then sent and confirmed, the balances lower",
    },
    "deposit into the pool": {
        "do": "Private side, Notes, Deposit 0.005 ETH; hold to sign each call.",
        "expect": "Deposit confirmed, pending until inserted",
    },
    "private send to a second wallet, from the settle account": {
        "do": "Send ETH to the settle account from outside the wallet (the "
              "runner did), then Send privately 0.002 ETH to the second "
              "wallet's nox1.",
        "expect": "Sent from the Private side's own account, then confirmed",
    },
    "the second wallet receives it": {
        "do": "Open the second wallet's words on this image (or a second "
              "image) and its Notes.",
        "expect": "a note of 0.002 ETH",
    },
    "withdraw": {
        "do": "Withdraw 0.001 ETH to the third development account.",
        "expect": "Withdrawal confirmed; the third account holds 0.001 ETH more",
    },
    "Activity on both sides after a restart": {
        "do": "Restart the image and open Activity on each side.",
        "expect": "every payment above on its side, none twice",
    },
    "node down": {
        "node": "stop",
        "do": "Review a payment of 0.001 ETH.",
        "expect": "the network did not answer, nothing signed",
    },
    "two nodes that disagree": {
        "node": "fork_apart",
        "do": "Review a payment of 0.001 ETH.",
        "expect": "no review on readings two nodes did not agree on",
    },
    "slow node": {
        "node": "slow",
        "do": "Review and send a payment of 0.001 ETH.",
        "expect": "the window answers throughout; the payment goes once",
    },
    "stuck payment and its replacement": {
        "node": "stall",
        "do": "Send 0.001 ETH; wait; then send another.",
        "expect": "the first waits for a block; the second waits behind it "
                  "with the next nonce, both confirmed once the node mines",
    },
    "fee rise between review and send": {
        "node": "fee",
        "do": "Review 0.001 ETH; the runner raises the base fee; then hold "
              "to sign.",
        "expect": "a review again on the new fee, or the payment waiting "
                  "under its cap; never more than the review showed",
    },
    "the keyring stops answering or restarts": {
        "do": "Save a backup and stop the keyring capsule while it counts; "
              "start it again, then send a private payment.",
        "expect": "the save stops within two minutes, saying the keyring "
                  "stopped; the payment opens the Private side's account again",
    },
    "app closed at each step": {
        "do": "Close the wallet during a review, during the hold, after "
              "Send, and during a backup save; reopen each time.",
        "expect": "nothing signed twice; the last backup or the new one, "
                  "never a cut file",
    },
}
