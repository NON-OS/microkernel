# BREAK IT: the capture runbook

A red-team assault on the NØNOS STARKs, filmed in one take on a Kali
Linux VM under KVM at 3840x2160 and 60 frames a second, lossless, every
key typed into the VM at a typing pace, every figure the output of a
command. This page is what the build host runs; `../README.md` covers the
pipeline it uses.

## What the host needs

- KVM, QEMU (`qemu-system-x86_64`), Xvfb, ffmpeg with libx264 and libaom,
  Python 3 with numpy and Pillow, from a clean checkout at the film commit.
- 210 GB free beside the takes at 1080p60, 390 GB at 2160p60: `media capture` refuses with less.
- The Kali VM disk below, prepared once, kept read-only: each take runs it
  as a snapshot (`snapshot=on`), so every take starts from the same disk.

## Preparing the Kali VM

1. Fetch the official Kali QEMU image (kali.org, `kali-linux-<version>-qemu-amd64`),
   check its sha256 against the published sums, and record both in the
   take notes.
2. Boot it once for set-up with a normal window (not filmed). Inside:
   - host name `kali`; the user `kali`; automatic login to the Xfce desktop;
   - prompt free of names: in `~/.bashrc`, `PS1='\w $ '`;
   - `sudo apt install tmux fonts-jetbrains-mono`; the terminal (QTerminal)
     set to JetBrains Mono, a dark theme, no transparency, the cursor
     steady (no blink: a blinking cursor keeps the screen from settling);
   - Xfce scaling at 2x, so the 4K frame reads as a 1080 desktop does;
     panel set to hide; notifications off; screen lock and blanking off;
   - `~/.tmux.conf`: `set -g status-right ""`, `set -g status-left ""`,
     `set -g pane-border-status top`, `set -g pane-border-format " #{pane_title} "`;
   - a session started at login, full screen in the terminal: window 1
     split into three panes titled `PROVE` (top left), `ATTACK` (top
     right) and `FUZZ` (bottom), and window 2 named `LOCAL DEV CHAIN`;
   - the STARK red-team tool, the prover and the verifier, built at the
     commit STARK names, and anvil with the test contracts deployed by the
     STARK script, dev key only. Nothing in the VM reaches a public chain:
     the VM network is restricted to the VM (`restrict=on`).
3. Shut it down cleanly. That disk is the film disk.

## Rehearsal, then the take

Run the scene once and read its stills, then measure the run lengths the
scene waits on (`attack_secs`, `families_secs`, `chain_secs`, `fuzz_secs`)
from the rehearsal stills and the tool output:

```sh
tools/nonos-media/media capture --machine vm --image kali-film.qcow2 \
  --scene break-it --raster 2160p60 --out tools/nonos-media/takes/break-it-2160p60 \
  --set prove_cmd='...' --set attack_cmd='...' --set fuzz_cmd='...' \
  --set families_cmd='...' --set chain_cmd='...' --set tally_cmd='...' \
  --set attack_secs=N --set families_secs=N --set chain_secs=N --set fuzz_secs=N
```

The commands come from STARK exactly as sent. The take fails if any frame
is dropped or duplicated, or if any step does not happen; it leaves the
FFV1 master, the step marks, the stills and `take.json` (commit, VM disk
sha256, step script sha256, the command line).

## What the scene does

`scenes/break-it.steps`: the VM boots to the tmux session; in PROVE the
prove command is typed and run; in FUZZ the fuzzer starts and keeps
running; in ATTACK the bit-flip attack is typed (the one corrected typo of
the film is here) and runs with its live counter; then the forgery
families; then window 2, LOCAL DEV CHAIN, the on-chain check; then the
tally; then back to the fuzzer for its final counter. Keys go to the VM as
key presses at 60 to 90 words a minute with lognormal jitter, a pause
before each Enter, never pasted (`nonos_media/typist.py`).

## Leak rules

No host terminal, host name, user name, path or address is on screen: the
VM display is the only thing on the X display filmed, the prompt is
`\w $ `, the tmux status line is empty, and `media capture` refuses a
typed line that names the host, its user, a path outside the VM home or an
address. The VM host name is `kali`.
