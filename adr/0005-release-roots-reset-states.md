# ADR 0005, states: the kept list each boot, and the answer of every step

**Status:** proposed, 2026-12-11. Part of [ADR 0005](0005-release-roots-reset.md). The states, operations and numbers below are proposed; the errno constants and the operations 1 to 15 they join exist.

## The state of the kept list (proposed)

The kernel keeps one state for the boot, beside the flag that allows one restore ([`src/security/dev_roots/early_rule.rs:47`](../src/security/dev_roots/early_rule.rs#L47 "called")). It moves once from `Unasked` and at most once more, to `Reset`.

| Code | State | Entered when |
|---|---|---|
| 0 | `Unasked` | the boot starts |
| 1 | `Restored` | a list checked and loaded, its count in bits 8 to 15 |
| 2 | `Refused(Seal)` | the bytes the keyring handed in do not match their seal under the key of the current epoch |
| 3 | `Refused(Shape)` | the seal matches and `decode` refuses a byte, the magic included ([`src/security/dev_roots/sealed_rule.rs:78-82`](../src/security/dev_roots/sealed_rule.rs#L78-L82 "decode")) |
| 4 | `Refused(Clash)` | the list checks, but a root is already held or the table has no room ([`src/security/dev_roots/restore_rule.rs:67-71`](../src/security/dev_roots/restore_rule.rs#L67-L71 "NO_ROOM")); also the third refusal of the rule, `NOT_PLACED`, a root the table refuses while the roots are placed, after which none is kept ([`src/security/dev_roots/restore_rule.rs:79-89`](../src/security/dev_roots/restore_rule.rs#L79-L89 "place_all")). The room and clash check runs first and `decode` refuses a repeated root, so `NOT_PLACED` is a guard; it is the same fault of the table as a clash and clears on reboot the same way |
| 5 | `Refused(Length)` | the keyring hands in a record that is not 1021 bytes (below) |
| 6 | `Refused(Epoch)` | the epoch counter could not be read, or the index at its handle is not its definition ([rollback](0005-release-roots-reset-rollback.md)); no list is checked |
| 7 | `NoKey` | no key of the machine could be derived. Today a list that no TPM answers for makes op 14 answer 0, record that the list could not be checked, and seal nothing for the boot, since the driver answers "no TPM" for a TPM that is there and fails too ([`src/security/dev_roots/restore.rs:77`](../src/security/dev_roots/restore.rs#L77 "Key::Unchecked")); a TPM that answers but fails to derive the key makes it answer `EIO`, record the failure, and keep enrolment and every seal shut for the boot ([`src/security/dev_roots/restore.rs:78`](../src/security/dev_roots/restore.rs#L78 "Key::Failed"), [`src/security/dev_roots/early_rule.rs:74-85`](../src/security/dev_roots/early_rule.rs#L74-L85 "settle")). Either way the list on the disk is neither lost nor written over |
| 8 | none | kept free: an enrol before the restore is refused with `EAGAIN` ([`src/syscall/microkernel/workbench_consent/enrol.rs:46-48`](../src/syscall/microkernel/workbench_consent/enrol.rs#L46-L48 "ERRNO_AGAIN")), so no list is newer than the kept one before it |
| 9 | `Reset` | a reset was applied this boot |

Bit 16 of every state is set when a reset on this boot would not be final, or, in `Reset`, was not: the counter is absent, the owner authorization is not sealed, or no approval covers the PCR 4 of this boot. The kernel fixes it once, when it reads the epoch.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
    [*] --> Unasked: boot
    Unasked --> Restored: RESTORE_ROOTS, list checks
    Unasked --> Refused: RESTORE_ROOTS, seal, shape or length
    Unasked --> Clash: RESTORE_ROOTS, root held
    Unasked --> Epoch: RESTORE_ROOTS, counter unreadable or foreign
    Unasked --> NoKey: RESTORE_ROOTS, no key
    Refused --> Reset: APPLY_RESET_ROOTS, code typed back
    Reset --> [*]: next boot restores the empty list
```

Why there is no state for a version. The seal is checked before the layout ([`src/security/dev_roots/restore_rule.rs:41-49`](../src/security/dev_roots/restore_rule.rs#L41-L49 "seal_matches")), and the seal key is bound to PCR 9, the kernel hash ([`src/security/tpm/machine_key/pcrs.rs:21-24`](../src/security/tpm/machine_key/pcrs.rs#L21-L24 "BOUND_PCRS")). A list sealed by another kernel, newer or older, fails its seal first and reads `Refused(Seal)`. A matching seal over a wrong magic can only come from this same kernel, which writes one layout, so it is a fault of shape like any other and is not told apart.

Why the length needs no new call: op 14 takes the length the keyring gives with the bytes. A length past what a list for every slot of the table would take is refused before anything is read, and any other length than 1021 is checked as readable and refused unread ([`src/syscall/microkernel/workbench_consent/roots.rs:91-101`](../src/syscall/microkernel/workbench_consent/roots.rs#L91-L101 "Misshapen")); either way the boot is restored, the refusal is recorded as "its length is not that of a kept list" ([`src/security/dev_roots/restore.rs:70-71`](../src/security/dev_roots/restore.rs#L70-L71 "Misshapen")), and the answer is `EACCES`. Proposed: the restore keeps that reason as `Refused(Length)`. This state rests on the word of the keyring and the shell that the bytes were the kept record, as `Refused(Seal)` and `Refused(Shape)` do. The kernel attests only what it did with what it was given, and the strip says no more than that ([consent](0005-release-roots-reset-consent.md)). A shell or keyring that lies can get a reset offered for a good record; the person still has to type the code, and the trust this puts in the keyring and the shell is open question 3 of the [first page](0005-release-roots-reset.md).

## The operations (proposed)

Three operations join MkWorkbenchConsent after `READ_SEALED` (15) ([`src/syscall/microkernel/workbench_consent/ops.rs:43`](../src/syscall/microkernel/workbench_consent/ops.rs#L43 "READ_SEALED")). All three belong to the owner of `desktop_shell`; any other caller gets `EPERM` before anything is read ([`src/syscall/microkernel/workbench_consent/ops.rs:65-67`](../src/syscall/microkernel/workbench_consent/ops.rs#L65-L67 "ERRNO_PERM")). The ticket is withdrawn with `WITHDRAW` (6), as other shell asks are.

- `ASK_RESET_ROOTS` (16): no arguments; a ticket.
- `APPLY_RESET_ROOTS` (17, ticket, out): `out` takes the sealed empty list of 1021 bytes. It collects a reset ticket only.
- `ROOTS_STATE` (18): the code of the table above, the count in bits 8 to 15, the flag in bit 16. Never an errno for a caller that passes the endpoint check.

`APPLY` (5) is owned by `desktop_shell` too ([`src/syscall/microkernel/workbench_consent/ops.rs:59`](../src/syscall/microkernel/workbench_consent/ops.rs#L59 "desktop_shell")) and collects every kind but a publish and an enrol ([`src/security/workbench/ask/apply.rs:32-34`](../src/security/workbench/ask/apply.rs#L32-L34 "apply")). Proposed: it excludes a reset as well, and `APPLY_RESET_ROOTS` collects with a filter that takes a reset alone, as `apply_enrol` takes an enrol alone ([`src/security/workbench/ask/enrol.rs:29-30`](../src/security/workbench/ask/enrol.rs#L29-L30 "apply_enrol")). Either way a ticket of the wrong kind is voided and answers `EACCES` ([`src/security/workbench/ask/apply.rs:66-69`](../src/security/workbench/ask/apply.rs#L66-L69 "fits")), so a reset is never applied without `out` and the steps below, and no other approval is ever redeemed as a reset.

## The answer of each step

`ASK_RESET_ROOTS`, by state, before an ask is made (proposed in `would_take`, which already refuses an ask the kernel would not apply, [`src/security/workbench/ask/take.rs:27-30`](../src/security/workbench/ask/take.rs#L27-L30 "would_take")):

| State | Answer | Why |
|---|---|---|
| `Unasked` | `ENOENT` | no kept record was offered this boot; nothing to reset |
| `Restored`, `Refused(Clash)` | `EEXIST` | the list is good; a clash clears on reboot, since console roots last one boot |
| `NoKey`, `Refused(Epoch)` | `ENODEV` | nothing could be sealed, or the epoch to seal under is unknown |
| `Reset` | `EALREADY` | a list newer than the kept one exists this boot |
| `Refused(Seal, Shape, Length)` | the ask, as below | |

Then the ask itself, with the errnos every ask gives ([`src/syscall/microkernel/workbench_consent/errno.rs:35-42`](../src/syscall/microkernel/workbench_consent/errno.rs#L35-L42 "AskError")): `EBUSY` while another ask stands, `EAGAIN` during the wait after a voided ask, `ENODEV` when the kernel does not write the screen last, `EIO` when the generator gives nothing, else a ticket. The ticket holds the reason, the count and whether the reset is final, as the strip showed them.

`APPLY_RESET_ROOTS`, in order:

| Step | Answer on failure | What has changed when it fails |
|---|---|---|
| `out` is writable for 1021 bytes | `EFAULT` | nothing |
| the ticket is a reset ticket of this caller, answered | `EINPROGRESS` waiting, `EACCES` declined, wrong or of another kind, `ENOENT` lapsed or not this caller | nothing |
| the state is still a refused one | `ESTALE` | nothing; the approval is spent |
| for a final ticket only: advance the epoch counter by one, under its policy | `EIO`, the TPM refused the increment | nothing; the strip promised a final reset, so none is made |
| remove every release root from the table, forget admissions | cannot fail | |
| seal the empty list under the current epoch, at the next generation | `ENODEV` | the table is cleared and the state is `Reset`; where the epoch moved, every older list fails; a reboot offers the reset again |
| write the list to `out` | `EFAULT` | the reset stands; `ROOTS_STATE` reads `Reset` and the next boot offers the reset again |
| | `1` | the reset stands and the shell holds the new list |

A ticket that was not final never advances the counter, even if an approval appears later in the boot: the reset does no more than the strip said.

Order matters at the counter. Advancing first means a failure after it can only narrow: older lists die, no list is loaded, and the user is asked again next boot. Sealing first would hand the shell a list that an old record could still outrank.

The generation. The empty list is sealed through the same path as every list, at `GENERATION` plus one ([`src/security/dev_roots/sealed.rs:70`](../src/security/dev_roots/sealed.rs#L70 "GENERATION")), so after enrols made this boot it carries the next generation, never a lower one, and the rule that a later list never carries a lower generation holds ([`src/security/dev_roots/sealed_rule.rs:47-55`](../src/security/dev_roots/sealed_rule.rs#L47-L55 "after_restore")). Across epochs the generation decides nothing: an older epoch fails its seal.

## What the shell does with each answer (proposed, the keeping half)

- `1`: withdraw `/nonos/lock/release-roots.sealed`, write the new 1021 bytes, persist, and read it back through keyring operation 36. A failed persist is tried again each tick, as the verifier record is ([`userland/capsule_desktop_shell/src/server/lock/keep.rs:37-39`](../userland/capsule_desktop_shell/src/server/lock/keep.rs#L37-L39 "write")).
- `ESTALE`, `EALREADY`, `EEXIST`: read `ROOTS_STATE` again and drop the line from the lock screen.
- `EACCES`, `ENOENT`: keep the line; the user may ask again after the wait.
- `EIO`, `ENODEV`: show "The reset could not be finished; restart and try again".

The audit lines name the state, the reason, the epoch and whether it moved, never the code and never a key.
