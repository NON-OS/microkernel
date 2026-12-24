# capsule_desktop_shell: the lock screen, kept release roots and the trust prompt

This page covers the lock screen, the release roots the shell keeps, and the prompt it shows before a developer key is trusted.

## Lock screen

Super+L, the lid closing (when Settings says so) and the idle count lock the
screen, and only with a passphrase set (`server/lock/`, `state/lock/`,
`render/lock/`). Locked, the chrome is in the trusted band, over the
whole canvas and alone: no window, menu, toast or prompt shows, and each
output has the time, the date and the field (its place from the compositor
OUTPUT_RECTS). The router is told (SESSION_LOCK) with the fields' rectangles:
it sends the shell every event and draws the pointer only over a field, and
it is told again each second while locked. A key edits the field and Enter
sends it to the keyring (OP_LOCK_CHECK); the volume, brightness and lid keys
still work, nothing else does. Wrong entries are counted by the keyring and,
after three, held back with a count down on screen. The passphrase is
chosen and changed in a prompt of the shell in the same band, which
Settings opens (OP_LOCK_PROMPT); where none is set the shell asks once a boot.
The sealed record of the keyring is kept at `/nonos/lock/record` on a boot that
keeps what is written; the shell is its only writer and hands it back to a
keyring that restarted. A boot with a passphrase set starts locked, so the
passphrase is the login; a shell that restarts while the router holds the
lock covers the screen again at once.

The wallpaper shows round the clock and the field, dimmed. The shell marks
its layer as the lock screen (`OP_SCENE_SUBMIT`, the `CURTAIN` flag), and under
a marked layer the compositor draws the picture of the wallpaper service and
nothing else. The ground is opaque until the compositor has said the layer is
marked, whenever that is not known, and while the wallpaper service does not
run (`state/lock/veil.rs`, `server/trusted_band.rs`); the mark goes once the
right passphrase was given. The clock, the field and the note are on an opaque
card, so none of them is read off the picture. No file is read for it: the
service draws the picture built into it and those pinned by hash in the
image. So the chosen wallpaper may show before the first unlock: it is always
the built-in picture or a catalog picture whose bytes match its pinned hash.

## Kept release roots

The kernel seals the list of release roots the person enrolled; the shell
keeps the sealed bytes at `/nonos/lock/release-roots.sealed`, beside the
lock record, in the tree of the store only the shell reaches. It holds no
key and reads none of the bytes; the only length it knows is the bound of
the wire (`nonos_lock::roots_wire::ROOTS_MAX`).

At start (`server/roots/hand.rs`) the shell hands the keyring the file as
read, or no file (`OP_ROOTS_LOAD`), once a boot. A file is taken as soon as
vfs has the early records in. "No file" is believed only once the whole
store settled, and only from a store that loaded whole or a machine where
no disk service answered (`state/roots/found.rs`). An empty file, one past
the bound, one that does not read whole, or a store that did not load whole
is held back: the keyring then gives up and enrolment of release apps stays
shut for that boot, and the shell writes nothing.

After the hand-over (`server/roots/keep.rs`) the shell asks the keyring
for a sealed list newer than the one it wrote (`OP_ROOTS_STATE`). Before
its first write the shell checks that the store has loaded a disk whole and
still shows exactly what was handed over (`state/roots/seen.rs`): a disk
that binds after a hand-over of no file can hold a list nobody handed
over, and that list is never written over. A newer list is then written
whole under the one name and persisted (`state/roots/keep.rs`). A sealed
list has one length, so the store replaces the record in one sector write
and a crash leaves the old list or the new one. A write or persist that
fails leaves the record on the disk as it was, is said once in the debug
record and in a toast, and is tried again each round. A boot that keeps
nothing writes nothing and says so. Until a newer list is on the disk, the
next boot restores the list that is there: a root enrolled since ends at
the restart, and a root removed since comes back. The toast says which,
"A removed root returns at restart until saved" when the list offered
lacks a root of the list on the disk (`state/roots/removed.rs`). A boot
whose hand-over was not taken, and a write that met a record not handed
over, after which nothing more is written or told, say that release root
changes this boot undo at restart. A hand-over the kernel answered with
`E_IO`, a seal key it could not derive, says release apps cannot be
enrolled this boot (`state/roots/toast.rs`).

A round runs every two seconds on the thread that serves the frame loop.
What a round asks on its own waits 300 ms at most, and a service that
gives no answer is asked less often, up to every eight seconds
(`state/roots/pace.rs`).

## Trust prompt

`OP_ASK_TRUST_KEY` raises the prompt "Trust this developer key?" in the
trusted band: the app name, "Apps signed by this key run on this machine
with the rights they ask for.", and "Developer key" with its id, BLAKE3-256
of the key in 64 lowercase hex digits in groups of four, spelt by
`nonos_market_proto::key_id` exactly as the Marketplace card shows it. The
buttons are Trust and Not now. Another program raised it, so it takes the
answers of `state/ctx/consent_guard.rs`: no input for its first 600 ms,
then only a click on Trust approves it; Enter or any other key never does,
and Esc or a press outside declines. While the panel cuts the id, Trust is
held. On Trust the shell sends the key alone to `market.index` as
OP_TRUST_LOCAL (11), which the market takes only from the pid that owns
`desktop_shell`, and says "Trusted the developer key of <app>" on status 0,
else "The market did not take the key (<status>)"; a decline says "Not
trusted" (`state/trust_words.rs`). Host proofs:
`userland/shell_trusted_proofs` (`trust_ask_tests.rs`,
`trust_prompt_tests.rs`, `untrust_ask_tests.rs`). `OP_ASK_UNTRUST_KEY` raises
"Stop trusting this developer key?" the same way, with Stop trusting and Keep.

`OP_ASK_REVIEW` raises "Post this review?" the same way, with the same
answers: the app, the stars, the words in quotes and what posting means.
Only a click on Post sends `OP_WRITE_REVIEW` (14) to the market, which signs
with the review key of the machine; the toast says "Posted the review of
<app>" or "Review not posted:" and why, in words (`state/review_words.rs`,
`review_ask_tests.rs`).
