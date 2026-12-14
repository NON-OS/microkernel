# nsh on a NØNOS guest: probe the live guest

Steps 3 and 3a: probe the live guest with `nsh-probe`, then run the real client up to its first refusal. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

## 3. Probe the live guest (done, under TCG)

A guest that makes its own host keys holds no enrolment until step 4, and
turns the probe away with `UNENROLLED` before HOST_PROOF. Its attestation
key, PCRs and host keys are in its enrolment request instead
(`nsh-enrol inspect --doc enrol.doc`). The probe below is for a guest that
holds its records; the runs recorded here were made on images that baked a
development identity in.

The enrolment certificate binds the attestation of the TPM key and PCRs 0, 1, 2
and 7, and the image from step 1 carries those of the proof spec. So the client
refuses the live guest at the attestation check, before any credential is
sent. That is the correct outcome. Read the live values without logging in:

```
cd userland/nsh_client
cargo run --release --features cli,nonos --bin nsh-probe -- \
    --connect 127.0.0.1:2222 --host db-1.eu.example \
    --fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 \
    --authority ../../target/dev/nsh-client/authority.public \
    --key ../../target/dev/nsh-client/user.secret \
    --grant ../../target/dev/nsh-client/grant \
    --out ../../target/dev/nsh-probe [--loader HEX]
```

The probe checks the signature of the host and enrolment as `nsh` does, keeps
the HOST_PROOF document and registry entries, and aborts before USER_AUTH.
It writes `doc`, `entries` and `found` to `--out`, and prints the
attestation key, PCRs 0, 1, 2 and 7, each PCR 4 application, PCRs 8 and 9,
and every Network holder with its capability mask. When the loader is known
(`--loader`, or the only PCR 4 application), and exactly one entry holds
nsh.front mask (`0x1d`, or `0x11d` on a development twin, whose kernel
adds Debug), it also writes `releases`.

The digest of the loader is the Authenticode SHA-256 of the image
`EFI/BOOT/BOOTX64.EFI`, the one PCR 4 application that is not that of the firmware.

Probe only over a path you control: the loopback forward on the machine that
runs QEMU, never across a network. The probe takes the attestation key from
whoever answers, checked only against host keys this machine made; anyone
who sits on the path could answer with an attestation key of their own, and
step 4 would enrol it. Compare the `ak` line with the guest serial console
or the TPM state before enrolling when you can. None of these values is
trusted yet; the next login checks them all against what is made from them.

## 3a. The client up to its first refusal (done, under TCG)

With the `releases` line the probe wrote, run the client of step 5 against
the same guest. It checks, in this order (`nsh_client/src/nonos.rs`,
`host_check.rs`): the document parses and carries this handshake
challenge; the TPM quote verifies under the attestation key of the document;
PCRs 8 and 9 are those of the release; the firmware log replays to the quoted
PCRs 0, 1, 2, 4, 7 and 14 and the loader is the PCR 4 application; then
PCR 14 capsules must each be admitted by the root of the vendor. Every
capsule of a development image is admitted on its Merkle path alone, so
the client stops there, before the enrolment key and PCRs are compared
and before any credential is sent:

```
nsh: refused the host before sending any credential: PCR 14 holds capsules
admitted on their path alone, as a development image are; a release
host are admitted by the proof of the vendor [Host(Attest(PathOnly))]
```

The guest says `[NSH-FRONT] refused or ended: Aborted(Policy)`, the client
having aborted. Each check of this step has its own name in the brackets: `Log` (the log does not parse), `Replay` (it does not replay
to a quoted PCR), `BootApplication`, `Loader`, `PathOnly`, and `NotVendor`
(no capsule, or one a person root or a local build admitted). A client
from before that change says `[Host(Attest(Log))]` for all of them; to tell
which there, run `nsh_attest::log::replay` and `nsh_attest::steps::capsules`
on the probe `doc`. On the guests below every replayed PCR matched, PCR 4
held one application, and `capsules` answered `Pcr14(PathOnly)` for every
capsule (69 on one image, 70 on another). That refusal is by design; how a
development release passes it is a decision not yet taken, and until
then steps 4 to 6 change nothing on a development image: the path-only
refusal comes before the enrolment is compared.
