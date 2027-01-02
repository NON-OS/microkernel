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
`row:looked:S` until its look for accounts read the settle account of
the words since the last mark,
`row:again:S` until it read the account it was created with, and
`row:review:S` until the answer to a review's batch went back to the
wallet since the last mark: a call of the pool is reviewed on fresh reads
of the node once its job is done, and a hold before the review is up signs
nothing. `row:buried:S` waits until the node mined what the wallet sent
last, then mines the blocks the wallet counts a payment done by;
`row:deep:S` does so for the payments of every case before.
The keys are played on the wallet's own screens by wallet_screen_proofs
(tests/screens/row_walk.rs) from row_keys.txt, which
`python3 tools/wallet_e2e/row_steps.py` prints.

The phrases typed are the published test phrases whose accounts
nonos_hd/tests/lonewolf_accounts.rs pins. Every payment is made on the
fork alone."""

import re
from pathlib import Path

import row_node

# nonos_hd/tests/lonewolf_accounts.rs: the words, the deposit account
# (index 0 of m/44'/60'/0'/0/i) and the settle account (index 1).
WORDS = ("vast danger castle sample yellow fog brisk salad leisure dragon orchard ticket all "
         "pause blind plate timber silent annual cycle write dolphin skirt border")
DEPOSIT = "0x59815b1198992f74d6c6de738ad8694315c6e04d"
SETTLE = "0xbb58d8cf1e30bc49b3dad0666dfd206f0effd46e"
# The second anvil development account, which every public payment goes to.
PAYEE = "0x70997970c51812dc3a010c7d01b50e0d17dc79c8"
PASSWORD = "walletrow123"
LOCK = "walletlock1"
MARK = "row:mark"
READ = "row:read:300"
QUIET = "row:quiet:900"
STILL = "row:still:1800"
LOOKED = "row:looked:1800"
OWN = "row:again:900"
# The answer of a pool call's review holds the whole code of the contract,
# which the wallet reads in and checks before the review is up
# (act/review_gate.rs): it is given the time a payment's review is.
REVIEWED = ["row:review:300", "wait:30"]
# A wallet with a payment not yet final is not removed (remove/unsettled.rs),
# and the look at each goes by turns every 12 s (app_refresh_due.rs).
SETTLED = ["row:deep:300", "wait:180"]
RESTART = "row:restart"
CLIP = re.compile(r"\[ROW-CLIP\] (\S+) (\d+)")
TRANSFER = "a9059cbb"
# The account a withdrawal pays. The pool pays ETH with 2300 gas
# (nox/vyper/src/shield_payout.vy), so this one has no code: the development
# accounts of anvil carry a delegation on mainnet, which that gas does not run.
THIRD = "0xd285e1e76bb592ec8141b631d73e8613ef24aa35"
# The calls of the depth 26 pool (capsule_wallet_nonos shield/pool_check.rs,
# pool_spend_check.rs): a deposit pays, an insert, a private send and a
# withdrawal settle.
PAY, SETTLE_CALL = "0xea3fd77a", "0x1d521d84"
# The second wallet of a private send: the second phrase of the same file, its
# settle account, and the nox1 address the shield gives its words
# (capsule_shield ops/pool_address_test.rs). What it holds goes to
# another account with no code.
SECOND_WORDS = ("strong water nest spy ocean charge coast clog kitchen gentle monkey able legend "
                "glue memory social fame lecture sight liar hood blame banner struggle")
SECOND_SETTLE = "0x9a03fc454b32d303a89da420369815ca415d03a2"
SECOND_NOX1 = (Path(__file__).resolve().parents[2]
               / "userland/wallet_proofs/fixtures/nox1-second-phrase.txt").read_text().strip()
FOURTH = "0x1da694522d3bc6e2567e5f720065c7d3c5c7659d"
# The deposit, in thousandths of an ETH, and where all of it goes: a wallet
# with a note left in the pool is not removed (remove/unsettled.rs).
PAID_IN, SENT_ON, TAKEN_OUT = 5, 2, 3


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
# The press stops a look under way (scan_run.rs press), and a slow node can
# make one seem over, so it is pressed only while the settle account is
# unread and nothing was read for a while: a look it stopped goes on by the
# next press.
LOOK = [*press(1), "wait:3", *press(9), "wait:5", LOOKED, STILL]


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
TO_REMOVE = [QUIET, *press(7), "key:pgdn", "wait:2", *last()]
GONE = [*HOLD_REMOVE, *HOLD_REMOVE, "key:esc", "wait:10"]
REMOVE = [*TO_REMOVE, *last(1), f"type:{PASSWORD}", "key:ret", "wait:150", *GONE]
# A wallet with no backup on this computer is proved by its words, typed on
# the same screen.
REMOVE_BY_WORDS = [*TO_REMOVE, f"type:{WORDS}", "key:ret", "wait:10", *GONE]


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
CONFIRMED = ["row:buried:300", "then:job pool sync: starting:600",
             "then:job pool sync: done:900", QUIET, *press(5)]


def pool_calls(walk, account, block, selector):
    """The calls `account` sent the pool after `block` that start with
    `selector`, each (value, ran)."""
    pool = row_node.pool_pin()[0]
    return [(t[1], t[3]) for t in row_node.sent_from(walk.port, account, block)
            if t[0] == pool and t[2].lower().startswith(selector)]


def eth(milli):
    """Thousandths of an ETH as a person types them."""
    return f"0.{milli:03}"


def spend(to, milli, shot):
    """A form of the pool filled, proved, reviewed and signed, to the reading
    that follows it."""
    return [f"type:{to}", "key:tab", *EMPTY, f"type:{eth(milli)}", MARK, "key:ret",
            "then:job pool prove: done:900", *REVIEWED, *held(shot), *CONFIRMED]


def proof_deposit(walk, mark, block, text):
    paid = pool_calls(walk, DEPOSIT, block, PAY)
    if len(paid) != 1 or paid[0] != (PAID_IN * 10**15, True):
        return "FAIL", f"{len(paid)} deposits from {DEPOSIT} to the pool, {paid[:1]}"
    inserted = pool_calls(walk, SETTLE, block, SETTLE_CALL)
    if len(inserted) != 1 or not inserted[0][1]:
        return "FAIL", f"the deposit ran, and {len(inserted)} inserts from the settle account"
    return "PASS", f"{eth(PAID_IN)} ETH paid into the pool from the deposit account, " \
                   "inserted by the settle account"


def settled(walk, account, block, to=None, milli=0):
    """Why the case is not the one settle of `account` that ran, or that it
    did not pay `milli` thousandths of an ETH to `to`; None when it is."""
    calls = pool_calls(walk, account, block, SETTLE_CALL)
    if len(calls) != 1 or not calls[0][1]:
        return f"{len(calls)} settles from {account}"
    if to is None:
        return None
    before, after = (int(row_node.rpc(walk.port, "eth_getBalance", to, at) or "0x0", 16)
                     for at in (hex(block), "latest"))
    if after - before != milli * 10**15:
        return f"{to} holds {after - before} wei more, not {milli} * 10**15"
    return None


def proof_private_send(walk, mark, block, text):
    why = settled(walk, SETTLE, block)
    if why:
        return "FAIL", f"{why} for the private send"
    return "PASS", f"{eth(SENT_ON)} ETH sent inside the pool to the second phrase, " \
                   "settled by the settle account"


def proof_second(walk, mark, block, text):
    if len(walk.marks) < 2 or SECOND_SETTLE in walk.heard.reads[:walk.marks[1][0]]:
        return "FAIL", "the second phrase was opened before the first wallet was removed"
    why = settled(walk, SECOND_SETTLE, block, FOURTH, SENT_ON)
    if why:
        return "FAIL", f"{why} for what the second wallet received"
    return "PASS", f"the second phrase found {eth(SENT_ON)} ETH in the pool and withdrew it to an " \
                   "account with no code"


def proof_withdraw(walk, mark, block, text):
    why = settled(walk, SETTLE, block, THIRD, TAKEN_OUT)
    if why:
        return "FAIL", f"{why} for the withdrawal"
    return "PASS", f"{eth(TAKEN_OUT)} ETH withdrawn from the pool to an account with no code, " \
                   "settled by the settle account"


def funded(walk):
    """The accounts a case of `fund` pays into."""
    return [DEPOSIT, SETTLE, SECOND_SETTLE]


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
        "steps": [*PRIVATE, *NOTES, *press(8), *EMPTY, f"type:{eth(PAID_IN)}", MARK, "key:ret",
                  "then:job pool deposit: done:600", *REVIEWED, *held("deposit-held"), *CONFIRMED,
                  MARK, *press(8), "then:job pool prove: done:900", *REVIEWED, *held(),
                  *CONFIRMED],
        "proof": proof_deposit,
    },
    "private send to a second wallet, from the settle account": {
        "steps": ["key:esc", "wait:2", *NOTES, *press(4), *spend(SECOND_NOX1, SENT_ON, "send-held")],
        "proof": proof_private_send,
    },
    "withdraw": {
        "steps": ["key:esc", "wait:2", *NOTES, *press(9), *spend(THIRD, TAKEN_OUT, "withdraw-held")],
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
    "the second wallet receives it": {
        "steps": ["key:esc", *press(0), *SETTLED, *REMOVE_BY_WORDS, MARK, "wait:10", MARK,
                  *press(1), f"type:{SECOND_WORDS}", "key:ret", "wait:15", *DEV_CHAIN, *NOTES,
                  *press(9), *spend(FOURTH, SENT_ON, "second-held")],
        "proof": proof_second,
    },
    "fee rise between review and send": {"not_here": NOT_HERE},
    "the keyring stops answering or restarts": {"not_here": NOT_HERE},
    "app closed at each step": {"not_here": NOT_HERE},
}


def keys_text():
    """The steps of every case that has some, a line each, under its name, then
    the press row.looked makes."""
    out = []
    for name, step in STEPS.items():
        if step.get("steps"):
            out += [f"# {name}", *step["steps"]]
    out += ["# the look goes on", *last()]
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    print(keys_text(), end="")
