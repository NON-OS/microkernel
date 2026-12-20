# Verification status: Kani and Verus

Part of [the verification status](STATUS.md): the Kani and Verus jobs, what
they check and the harnesses each runs.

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
