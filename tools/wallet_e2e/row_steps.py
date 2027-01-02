# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The keys of each case of cases.CASES on the test image, with no person
asked, and how row.py judges what the case left (row.py: judge).

The wallet logs nothing of its screens, so the keys are counted
from the focus walk of the wallet (event/focus_key.rs): a Tab with
nothing focused lands on the first press of the last paint, and each more
Tab on the next; Enter presses it and clears the focus; Left
from the first wraps to the last. The left column comes first on every
screen (look/sidebar.rs): on the Private side 0 Private, 1 Ethereum,
2 Home, 3 Receive, 4 Send, 5 Notes, 6 Activity, 7 Settings; on the
Ethereum side the same without Notes. A review signs on Enter held past
1.5 s once the window has had focus for a second (send/hold.rs,
order/terms/arming.rs).

What a case did is read back off the machine: the accounts the wallet
reads through the relay (row_node.Heard), the transactions they sent and
their receipts, read from the fork (row_node.sent_from), and the lines a
program run in the Terminal prints on serial, as `cpython` prints the
clipboard pasted into it ([ROW-CLIP]). A step `row:mark` takes a mark
of what was heard, so a proof can tell what came after the wipe from
what came before it; `row:read:S` waits until the wallet has read an
account since the last mark, `row:quiet:S` until no job of the shield
runs, as a job holds the buttons of Notes and the removal of a wallet,
`row:still:S` until it reads no further account for a while,
`row:again:S` until it read the account it was created with, and
`row:review:S` until the answer to a review's batch went back to the
wallet since the last mark: a call of the pool is reviewed on fresh reads
of the node once its job is done, and a hold before the review is up signs
nothing.
The keys are played on the wallet's own screens by wallet_screen_proofs
(tests/screens/row_walk.rs) from row_keys.txt, which
`python3 tools/wallet_e2e/row_steps.py` prints.

The phrases typed are the published test phrases whose accounts
nonos_hd/tests/lonewolf_accounts.rs pins. Every payment goes to anvil
development accounts on the fork."""

import re

import row_node

# nonos_hd/tests/lonewolf_accounts.rs: the words, the deposit account
# (index 0 of m/44'/60'/0'/0/i) and the settle account (index 1).
WORDS = ("vast danger castle sample yellow fog brisk salad leisure dragon orchard ticket all "
         "pause blind plate timber silent annual cycle write dolphin skirt border")
DEPOSIT = "0x59815b1198992f74d6c6de738ad8694315c6e04d"
SETTLE = "0xbb58d8cf1e30bc49b3dad0666dfd206f0effd46e"
# The second anvil development account, which every payment goes to.
PAYEE = "0x70997970c51812dc3a010c7d01b50e0d17dc79c8"
PASSWORD = "walletrow123"
LOCK = "walletlock1"
MARK = "row:mark"
READ = "row:read:300"
QUIET = "row:quiet:900"
STILL = "row:still:1800"
OWN = "row:again:900"
# The answer of a pool call's review holds the whole code of the contract,
# which the wallet reads in and checks before the review is up
# (act/review_gate.rs): it is given the time a payment's review is.
REVIEWED = ["row:review:300", "wait:30"]
RESTART = "row:restart"
CLIP = re.compile(r"\[ROW-CLIP\] (\S+) (\d+)")
TRANSFER = "a9059cbb"
# The third anvil development account, which a withdrawal pays.
THIRD = "0x3c44cdddb6a900fa2b585dd299e03d12fa4293bc"
# The calls of the depth 26 pool (capsule_wallet_nonos shield/pool_check.rs,
# pool_spend_check.rs): a deposit pays, an insert, a private send and a
# withdrawal settle.
PAY, SETTLE_CALL = "0xea3fd77a", "0x1d521d84"
# The second wallet of a private send is the second published phrase on
# this image; the row's remove proves a wallet by its backup password
# (remove/press.rs), and the one backup on /data is of WORDS.
SECOND_WALLET = ("the row would restore the second published phrase on this image and remove "
                 "it again, and its remove proves a wallet by the password of its own backup "
                 "(remove/press.rs), which only WORDS has on /data: walked by a person with "
                 "image.py")


def press(n):
    """Press number `n` of the screen, counted from 0, nothing focused."""
    return ["key:tab"] * (n + 1) + ["key:ret", "wait:3"]


def last(n=0):
    """The press `n` before the last one, nothing focused."""
    return ["key:tab"] + ["key:left"] * (n + 1) + ["key:ret", "wait:3"]


def held(name=None):
    """Sign the review on screen: a second of focus, then Enter held. The
    shot `name` is taken as Enter is let go, while the wallet still says
    why a hold came to nothing."""
    return ["wait:3", "key:pgdn", "wait:2", "hold:ret:2500",
            *([f"shot:{name}"] if name else []), "wait:20"]


OPEN = ["key:ctrl+alt+t", "logged:[APP] Terminal: window open at:120", "wait:3",
        "key:esc", "wait:3", "key:ctrl+grave_accent",
        "then:[WORLD] stepped: the shell in front:60",
        "type:wallet", "key:ret", "then:[TERM-OPEN] Wallet opened:60", "wait:15"]

# The first start of the installed disk (kept/first-hour.steps), then the wallet.
FIRST = ["until:name=desktop_shell:1800", "then:[SHELL] lock passphrase: asked:900",
         f"type:{LOCK}", "key:ret", "wait:2", f"type:{LOCK}", "key:ret",
         "then:[SHELL] lock passphrase: kept on disk:300", "desktop:120",
         "logged:[NET-CORE] lease :300", *OPEN]

# Power off by the Power key (tools/nonos_boot_walk/off.steps).
OFF = ["key:power", "then:[SHELL] power off asked: Power Off or Cancel:300", "key:tab",
       "wait:3", "key:ret", "then:[POWER] leave::300"]

# The Terminal of a later start opens on the side the first left it on, the
# shell, where Ctrl+` would step out to the street: it is raised and typed at.
REOPEN = ["key:ctrl+alt+t", "logged:[APP] Terminal: window open at:120", "key:ctrl+alt+t",
          "then:[APP] Terminal: window raised:60",
          "type:wallet", "key:ret", "then:[TERM-OPEN] Wallet opened:60", "wait:15"]

AGAIN = ["until:name=desktop_shell:1800", "then:[SHELL] lock screen up:900", f"type:{LOCK}",
         "key:ret", "then:[SHELL] lock screen: unlocked:300", "desktop:120",
         "logged:[NET-CORE] lease :300", *REOPEN]

# Local dev chain, the chip after Mainnet and Sepolia in Settings
# (chain_nets.rs), from any screen of the Private side: Esc first clears
# a failure said, whose Dismiss would come before the chips. A choice of
# it is not kept across boots (state/network.rs). Settings reads nothing
# (live_view.rs), so the account is read on Home.
DEV_CHAIN = ["key:esc", "wait:2", *press(0), *press(7), *press(10), *press(2), "key:r",
             READ, "wait:20", QUIET]


# The look for further accounts of the words (accounts/scan_run.rs), on the
# dev chain: Accounts from the Ethereum side's Home, the look its last press.
# A restore begins one on the network it was made on, Mainnet here, and one
# that could not read there is not asked again on another; the settle
# account is the old path's second address, read with the third batch.
# The press stops a look under way (scan_run.rs press), so it waits until
# no further account was read for a while.
LOOK = [*press(1), "wait:3", *press(9), "wait:5", STILL, MARK, *last(), READ, "wait:90"]


def clip():
    """What the clipboard holds, printed on serial by a program run in the
    Terminal, then the wallet in front again: a nox1 text is longer than
    a command line takes, so it is pasted into the program, by the keys the
    Terminal keeps for itself while one runs (event/clip.rs)."""
    return ["key:ctrl+alt+t", "then:[APP] Terminal: window raised:60",
            "type:cpython -c \"import sys; t = sys.stdin.readline().strip(); "
            "print('[ROW-CLIP]', t if t.startswith('0x') else t[:12], len(t))\"",
            "key:ret", "wait:8", "key:ctrl+shift+v", "key:ret", "then:[ROW-CLIP]:120",
            "type:wallet", "key:ret", "wait:10"]


# What a form still holds of the last amount goes before the next is typed.
EMPTY = ["key:backspace"] * 12


def pay_form(to, amount, asset=0):
    """The Send form of the Ethereum side, filled and reviewed and signed.
    Esc leaves the Sent screen of the last payment for Home. In the form
    Tab moves between its fields, so F6 begins the way to a press: the
    asset, then the address, which is focused no more once a payment was
    typed (send_keys.rs)."""
    pick = [["key:f6"] + ["key:tab"] * n + ["key:ret", "wait:2"] for n in (9 + asset, 7)]
    return ["key:esc", "wait:2", *press(4), *pick[0], *pick[1], f"type:{to}", "key:tab", *EMPTY,
            f"type:{amount}", "key:ret", "wait:30", *held()]


# Removing the wallet once its backup password proves it (remove/press.rs):
# Settings row 8 is the last press; on Remove, the press that takes the
# backup password comes just before Go back, and once proved the hold
# comes just before Go back. One node cannot say whether the pool keeps a
# payout, so the first hold is answered by what could not be checked and
# the second removes it (remove/act.rs). Enter holds this button only while
# it is focused (arm/moves.rs), and a scroll takes the focus (focus_key.rs),
# so the page is scrolled before the button is reached. With nothing left
# to ask, the second falls on the first screen, whose form Esc leaves.
HOLD_REMOVE = ["key:pgdn", "wait:2", "key:tab", "key:left", "key:left", "wait:3",
               "hold:ret:2500", "wait:20"]
REMOVE = [QUIET, *press(7), "key:pgdn", "wait:2", *last(), *last(1), f"type:{PASSWORD}",
          "key:ret", "wait:150", *HOLD_REMOVE, *HOLD_REMOVE, "key:esc", "wait:10"]


def read_after(walk, at):
    """The accounts the wallet read after mark number `at` of the case."""
    marks = walk.marks
    start = marks[at][0] if at < len(marks) else len(walk.heard.reads)
    return walk.heard.reads[start:]


def proof_create(walk, mark, block, text):
    read = read_after(walk, 0)
    if not read:
        return "FAIL", "the wallet read no account through the dev chain"
    walk.created = read[0]
    return "PASS", f"{read[0]} read through the dev chain"


def proof_saved(walk, mark, block, text):
    return "LATER", "held by the restore from the file"


# A wallet reads the pool once when it opens: one that was never removed
# has read it and starts no job (shield/open_ensure.rs).
OPENED = "] job pool sync: starting\n"


def proof_file(walk, mark, block, text):
    if walk.created is None:
        return "FAIL", "no wallet was created to restore"
    between, after = walk.heard.reads[walk.marks[0][0]:walk.marks[1][0]], read_after(walk, 1)
    if between:
        return "FAIL", f"the removed wallet still read {between[0]}"
    if OPENED not in text[walk.serial_marks[1]:]:
        return "FAIL", "no wallet opened the pool after the wipe, so the first one was never removed"
    if walk.created not in after:
        return "FAIL", f"after the restore the wallet read {after[:1] or 'no account'}, not {walk.created}"
    return "PASS", f"{walk.created} read again after the wipe and the restore from the file"


def proof_words(walk, mark, block, text):
    after = read_after(walk, 1)
    missing = [a for a in (DEPOSIT, SETTLE) if a not in after]
    if missing:
        return "FAIL", f"the accounts of the words not read: {', '.join(missing)}"
    return "PASS", f"{DEPOSIT} and the settle account {SETTLE} read"


def proof_receive(walk, mark, block, text):
    said = CLIP.findall(text[walk.serial_at:])
    if len(said) < 2:
        return "FAIL", f"{len(said)} of the 2 copies reached the clipboard"
    private, eth = said[-2], said[-1]
    if not private[0].startswith("nox1") or int(private[1]) < 100:
        return "FAIL", f"the Private side copied {private[0]} ({private[1]} characters)"
    if eth[0].lower() != DEPOSIT:
        return "FAIL", f"the Ethereum side copied {eth[0]}, not {DEPOSIT}"
    return "PASS", f"nox1 of {private[1]} characters and {DEPOSIT} copied"


def transfer(token, to, units):
    return (token.lower(), "0x" + TRANSFER + to[2:].rjust(64, "0") + format(units, "064x"))


def proof_send(walk, mark, block, text):
    sent = row_node.sent_from(walk.port, DEPOSIT, block)
    want = [("ETH", lambda t: t[0] == PAYEE and t[1] == 10**16),
            ("NOX", lambda t: (t[0], t[2].lower()) == transfer(row_node.NOX, PAYEE, 10**18)),
            ("USDC", lambda t: (t[0], t[2].lower()) == transfer(row_node.USDC, PAYEE, 10**6))]
    for name, match in want:
        found = [t for t in sent if match(t)]
        if len(found) != 1 or not found[0][3]:
            return "FAIL", f"{name}: {len(found)} payments to {PAYEE} on the fork, " \
                           f"{'ran' if found and found[0][3] else 'none ran'}"
    return "PASS", "0.01 ETH, 1 NOX and 1 USDC to the second account, each receipt ran"


def proof_kept(walk, mark, block, text):
    after = read_after(walk, 0)
    again = row_node.sent_from(walk.port, DEPOSIT, block)
    if DEPOSIT not in after:
        return "FAIL", "after the restart the wallet did not read its account"
    if again:
        return "FAIL", f"{len(again)} payments sent again after the restart"
    return "PASS", "the wallet kept on the disk read its account again and sent nothing again; " \
                   "Activity itself is on the shot"


def proof_down(walk, mark, block, text):
    if walk.heard.sent[mark[1]:] or row_node.sent_from(walk.port, DEPOSIT, block):
        return "FAIL", "a payment went out with the node down"
    return "PASS", "nothing was sent while the node did not answer"


def carried(walk, mark):
    """What the relay carried to the node in the case, said: how many raw
    transactions and their nonces, so a payment the wallet never sent is
    told from one the node did not keep."""
    nonces = [row_node.nonce_of(raw) for raw in walk.heard.sent[mark[1]:]]
    return f"the relay carried {len(nonces)} to the node, nonces {nonces}"


def proof_slow(walk, mark, block, text):
    sent = [t for t in row_node.sent_from(walk.port, DEPOSIT, block) if t[1] == 10**15]
    if len(sent) != 1 or not sent[0][3]:
        return "FAIL", f"{len(sent)} payments of 0.001 ETH through the slow node; {carried(walk, mark)}"
    return "PASS", "one payment of 0.001 ETH through the slow node, and it ran"


def proof_stuck(walk, mark, block, text):
    sent = [t for t in row_node.sent_from(walk.port, DEPOSIT, block) if t[1] == 10**15]
    nonces = sorted(t[4] for t in sent)
    if len(sent) != 2 or not all(t[3] for t in sent) or nonces[1] != nonces[0] + 1:
        return "FAIL", f"{len(sent)} payments once the node mined, nonces {nonces}; " \
                       f"{carried(walk, mark)}"
    return "PASS", f"both payments ran once the node mined, nonces {nonces}"


# The Private side from the Ethereum side's Home, then its Notes once a
# reading of the pool has ended: each of its presses is off while a job
# runs (button_flow.rs), so a press waits for the job before it.
PRIVATE = [*press(2), "wait:3", *press(0), "wait:5"]
NOTES = [*press(5), QUIET, *press(10), "then:job pool sync: done:900", QUIET]
CONFIRMED = ["then:job pool sync: starting:600", "then:job pool sync: done:900", QUIET, *press(5)]


def pool_calls(walk, account, block, selector):
    """The calls `account` sent the pool after `block` that start with
    `selector`, each (value, ran)."""
    pool = row_node.pool_pin()[0]
    return [(t[1], t[3]) for t in row_node.sent_from(walk.port, account, block)
            if t[0] == pool and t[2].lower().startswith(selector)]


def proof_deposit(walk, mark, block, text):
    paid = pool_calls(walk, DEPOSIT, block, PAY)
    if len(paid) != 1 or paid[0] != (5 * 10**15, True):
        return "FAIL", f"{len(paid)} deposits from {DEPOSIT} to the pool, {paid[:1]}"
    inserted = pool_calls(walk, SETTLE, block, SETTLE_CALL)
    if len(inserted) != 1 or not inserted[0][1]:
        return "FAIL", f"the deposit ran, and {len(inserted)} inserts from the settle account"
    return "PASS", "0.005 ETH paid into the pool from the deposit account, inserted by the settle account"


def proof_withdraw(walk, mark, block, text):
    settled = pool_calls(walk, SETTLE, block, SETTLE_CALL)
    if len(settled) != 1 or not settled[0][1]:
        return "FAIL", f"{len(settled)} settles from the settle account for the withdrawal"
    before = int(row_node.rpc(walk.port, "eth_getBalance", THIRD, hex(block)) or "0x0", 16)
    after = int(row_node.rpc(walk.port, "eth_getBalance", THIRD, "latest") or "0x0", 16)
    if after - before != 10**15:
        return "FAIL", f"the third account holds {after - before} wei more, not 10**15"
    return "PASS", "0.001 ETH withdrawn from the pool to the third account, settled by the settle account"


def funded(walk):
    """The accounts a case of `fund` pays into."""
    return [DEPOSIT, SETTLE]


NOT_HERE = "walked by a person with image.py"

STEPS = {
    "create a wallet, 24 words with the LONEWOLF tag": {
        "steps": [MARK, *press(0), "wait:75", "key:ret", "wait:3", "key:ret", "wait:5", *DEV_CHAIN],
        "proof": proof_create,
    },
    "save an encrypted backup of the words": {
        "steps": [*press(7), "key:pgdn", "wait:2", *last(2), f"type:{PASSWORD}", "key:tab", "key:left",
                  "key:ret", "wait:1", f"type:{PASSWORD}", "key:ret", "wait:150", "key:esc",
                  "wait:2"],
        "proof": proof_saved,
    },
    "wipe, then restore from the backup file": {
        "steps": [*REMOVE, MARK, "wait:30", MARK, *press(2), *press(8), f"type:{PASSWORD}",
                  "key:ret", "wait:150", *press(8), "wait:10", *DEV_CHAIN, OWN],
        "proof": proof_file,
    },
    "restore from the words, same addresses on both sides": {
        "steps": [*REMOVE, MARK, "wait:10", MARK, *press(1), f"type:{WORDS}", "key:ret",
                  "wait:15", *DEV_CHAIN, *LOOK],
        "proof": proof_words,
    },
    "receive on both sides": {
        "steps": ["key:esc", "wait:2", *press(0), *press(3), "wait:60", "key:ret", "wait:3", *clip(),
                  *press(1), "wait:5", "key:ret", "wait:3", *clip()],
        "proof": proof_receive,
    },
    "send ETH, NOX and USDC": {
        "node": "fund",
        "steps": [*press(2), MARK, "key:r", READ, "wait:20", *pay_form(PAYEE, "0.01"), *pay_form(PAYEE, "1", asset=1),
                  *pay_form(PAYEE, "1", asset=2)],
        "proof": proof_send,
    },
    "deposit into the pool": {
        "steps": [*PRIVATE, *NOTES, *press(8), *EMPTY, "type:0.005", MARK, "key:ret",
                  "then:job pool deposit: done:600", *REVIEWED, *held("deposit-held"), *CONFIRMED,
                  MARK, *press(8), "then:job pool prove: done:900", *REVIEWED, *held(),
                  *CONFIRMED],
        "proof": proof_deposit,
    },
    "private send to a second wallet, from the settle account": {"cannot": SECOND_WALLET},
    "the second wallet receives it": {"cannot": SECOND_WALLET},
    "withdraw": {
        "steps": ["key:esc", "wait:2", *NOTES, *press(9), f"type:{THIRD}", "key:tab",
                  *EMPTY, "type:0.001", MARK, "key:ret", "then:job pool prove: done:900",
                  *REVIEWED, *held("withdraw-held"), *CONFIRMED],
        "proof": proof_withdraw,
    },
    "Activity on both sides after a restart": {
        "steps": [RESTART, *AGAIN, MARK, *DEV_CHAIN, *press(6), "wait:10", *press(1),
                  "wait:10"],
        "proof": proof_kept,
    },
    "node down": {
        "node": "stop",
        "steps": [*pay_form(PAYEE, "0.001"), "key:esc", "wait:2"],
        "proof": proof_down,
    },
    "two nodes that disagree": {"not_here": "the development image reaches one node (dev_chain.py)"},
    "slow node": {
        "node": "slow",
        "steps": [*press(2), "key:r", "wait:60", *pay_form(PAYEE, "0.001"), "wait:120"],
        "proof": proof_slow,
    },
    "stuck payment and its replacement": {
        "node": "stall",
        "steps": [*pay_form(PAYEE, "0.001"), "wait:30", *pay_form(PAYEE, "0.001"), "wait:30"],
        "proof": proof_stuck,
    },
    "fee rise between review and send": {"not_here": NOT_HERE},
    "the keyring stops answering or restarts": {"not_here": NOT_HERE},
    "app closed at each step": {"not_here": NOT_HERE},
}


def keys_text():
    """The steps of every case that has some, a line each, under its name."""
    out = []
    for name, step in STEPS.items():
        if step.get("steps"):
            out += [f"# {name}", *step["steps"]]
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    print(keys_text(), end="")
