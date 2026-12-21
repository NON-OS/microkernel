# macOS left intact

Row A-16: installing NØNOS leaves the macOS of the user as it was. Its volume
group is untouched and its boot policy stays at Full Security. The evidence
is `bputil -d` run in macOS before the install and again after it. The
fields below must read the same both times. Only these settings are
recorded here: the output also holds the machine chip ID, its volume
group and key group UUIDs and the policy hashes, which identify one
machine and stay out of the repository.

## Before the install

Recorded on the M5 (macOS 26.6, build 25G72), from macOS:

| Field | Value |
|---|---|
| OS Type | macOS |
| OS Pairing Status | Not Paired |
| Pairing Integrity | Valid |
| Signature Type | BAA |
| Board ID, Chip ID | 0x24, 0x8142 |
| Production Status (CPRO), Security Mode (CSEC) | 1, 1 |
| Local Boot (lobo) | 1 |
| OS Version (love) | 25.7.72.0.0,0 |
| User Authorized Kext List, Auxiliary Kernel Cache, Kext Receipt, CustomKC or fuOS hashes | absent |
| Security Mode | Full |
| 3rd Party Kexts Status | Disabled |
| User-allowed and DEP-allowed MDM Control | Disabled |
| SIP Status | Enabled |
| Signed System Volume Status | Enabled |
| Kernel CTRR Status | Enabled |
| Boot Args Filtering Status | Enabled |

## After the install

The same `bputil -d`, run in macOS after NØNOS is installed, must show
every field above unchanged. The policy nonce hashes and the next stage
image hash change whenever macOS updates; they are not compared.
The policy of NØNOS is a separate one, for its own volume group, and
`bputil -d -v <NØNOS group>` shows it.

Not yet shown: the after record, taken at the A1 run
([install-a1-dev.md](install-a1-dev.md)).

## What the output says about the installer checks

`recovery.sh` ([`recovery.rs:88`](../../tools/nonos-install-mac/src/recovery.rs#L88 "bputil")) runs in recoveryOS and goes on
only if `bputil -d -v` for the NONOS group holds `: Paired` and
`one true recoveryOS` ([`recovery.rs:89-90`](../../tools/nonos-install-mac/src/recovery.rs#L89-L90 "Paired")), the two matches the Asahi installer `step2.sh`
makes (AsahiLinux/asahi-installer at 0259acb983e7, lines 30 and 67). In
macOS the M5 prints `OS Type : macOS` and `OS Pairing Status : Not
Paired`, so neither match holds there, as it should not.
