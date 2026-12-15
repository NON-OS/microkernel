# NØNOS verification status

Last local run: 2026-12-15, at `4c3023d92` on `main`, on one x86_64 Linux
machine. Kani and Verus are not installed there; their results below are
from the `verify` workflow on `b0e908d48`, the same day.

## Runnable proofs

Command:

```sh
for c in crypto_proofs net_proofs kernel_proofs driver_proofs usb_proofs \
         fs_proofs stark_proofs nvme_proofs usb_msc_proofs \
         virtio_net_proofs xhci_proofs virtio_blk_proofs e1000_proofs \
         rtl8139_proofs; do
  ( cd userland/$c && PATH="$HOME/.cargo/bin:$PATH" cargo test --release )
done
( cd nonos-bootloader/boot_proofs && PATH="$HOME/.cargo/bin:$PATH" cargo test --release )
```

Result, summed over the test binaries of each crate:

```text
crypto_proofs        96 passed; 0 failed
net_proofs           81 passed; 0 failed
kernel_proofs      3467 passed; 0 failed
driver_proofs        20 passed; 0 failed
usb_proofs          155 passed; 0 failed
fs_proofs           578 passed; 0 failed
stark_proofs        207 passed; 0 failed
nvme_proofs         200 passed; 0 failed
usb_msc_proofs      136 passed; 0 failed
virtio_net_proofs    88 passed; 0 failed
xhci_proofs         296 passed; 0 failed
virtio_blk_proofs    79 passed; 0 failed
e1000_proofs         50 passed; 0 failed
rtl8139_proofs       47 passed; 0 failed
boot_proofs          79 passed; 0 failed
```

## Kani

The `kani` job runs `fs_proofs`; `proof-crates-kani` runs one job per crate.
Every crate with a Kani harness is in that matrix or excluded with the
finding that holds it out; `nonos-ci/kani_matrix_check.py` fails the static
checks otherwise (NKA-2026-035).

```text
fs_proofs                      7 of 7 harnesses verified
userland/kernel_proofs        23 of 23
userland/arch_paging_proofs   14 of 14
userland/mechanism_proofs     14 of 14
userland/wallet_proofs         8 of 8
userland/shield_core           7 of 7
userland/nonos_mac             6 of 6
nonos-bootloader/boot_proofs   5 of 5
userland/nvme_proofs           5 of 5
userland/usb_msc_proofs        5 of 5
userland/virtio_blk_proofs     5 of 5
userland/crypto_proofs         4 of 4
userland/rtl8139_proofs        4 of 4
nonos-attest-path              3 of 3
userland/e1000_proofs          3 of 3
userland/xhci_proofs           3 of 3
userland/nonos_nox_broker      3 of 3
userland/nonos_nox_license     3 of 3
userland/nonos_nox_receipt     3 of 3
userland/bt_usb_proofs         2 of 2
userland/sync_proofs           2 of 2
userland/driver_proofs         1 of 1
userland/virtio_net_proofs     1 of 1
```

Excluded: `stark_proofs`, which does not finish in an hour on one core
(NKA-2026-150).

## Verus

Command:

```sh
cd verification/verus
verus --crate-type=lib src/lib.rs
```

Result:

```text
verification results:: 39 verified, 0 errors
```

Proof functions, by file:

- `capabilities.rs`: `revoke_is_monotonic`, `revoke_drops_the_right`,
  `attenuation_confines`, `grant_preserves_and_adds`,
  `empty_token_grants_nothing`.
- `ipc_lengths.rs`: `zero_length_is_rejected`, `oversized_message_is_rejected`,
  `accepted_message_is_bounded`, `send_reply_share_the_same_length_gate`.
- `page_permissions.rs`: `encoded_pte_is_present`,
  `writable_bit_matches_permission`, `user_bit_matches_permission`,
  `executable_bit_matches_permission`, `no_wx_when_permission_rejects_wx`,
  `permission_subset_is_monotonic`.
- `page_global.rs`: `a_user_entry_is_never_global`,
  `a_kernel_entry_keeps_global_when_asked`, `global_changes_no_other_bit`.
- `stark_attestation.rs`: `accept_requires_all_three`,
  `forgery_not_enrolled_is_refused`, `wrong_context_is_refused`,
  `cap_never_exceeds_count`, `cap_never_exceeds_remaining`,
  `cap_is_exact_when_it_fits`, `take_advances`, `take_stays_in_bounds`.

## Lean

Three packages, each with its own pinned toolchain:

```sh
( cd verification/lean && lake build )             # Lean v4.15.0
( cd formal && lake build )                         # Lean v4.15.0
( cd verification/extraction/lean && lake build )   # Lean v4.30.0-rc2
```

Result:

```text
verification/lean              Build completed successfully.  1586 theorems, 155 modules
formal                         Build completed successfully.
verification/extraction/lean   Build completed successfully (5795 jobs).  0 errors, 0 sorryAx
```

`verification/lean` states the code properties and names the Rust proof that
discharges each; the mapping is in `lean/README.md`. `formal` is the
specification of the capability core and its invariants. The extraction
package proves Aeneas-generated Lean from the Rust of the kernel against that
specification. Its trusted holes are the 18 in `extraction/holes.md`, held
by `tools/ratchets/proof_holes.py`, and its axioms are those in
`extraction/ASSUMPTIONS.md`, held by `tools/ratchets/stated_axioms.py`.

## CI pinning

- Kani: `model-checking/kani-github-action@v1`, `kani-version: "0.67.0"`.
- Verus: `release/0.2026.06.28.1847ab3`, asset
  `verus-0.2026.06.28.1847ab3-x86-linux.zip`.
- Lean: the `lean-toolchain` of each package, installed by elan.
