# capsule_settings: lifecycle and failures

How `capsule_settings` starts, serves and fails; part of [capsule_settings](../README.md).

## Runtime lifecycle

On open, `hydrate` reads every field it knows from `policy`. `hydrate_fields`
stops at the first read that timed out, so a silent policy service costs one
timeout rather than one per field, and the status strip says the values shown
are not the stored ones ([`src/settings/ipc/hydrate_pass.rs`](../src/settings/ipc/hydrate_pass.rs)). Each edit sends
the matching set and, on success, the shell notice.

## Failure model

- Policy unreachable: values shown are defaults, and the status strip says
  so.
- A set the policy service refuses leaves the old value.
- No adapter, no lease or no TPM: the Wi-Fi section says which.
- A scan or join that will not run says why on the Wi-Fi page: the switch
  is off, no driver is running, or the highlighted row is not one the scan
  found ([`src/settings/state/wifi/refusal.rs`](../src/settings/state/wifi/refusal.rs)).
- Bluetooth not running, or not answering within 500 ms: the Bluetooth
  page says which, shows nothing it said before, and its keys ask
  nothing. A refusal is said in the service words
  ([`src/bluetooth/panel/notice.rs`](../src/bluetooth/panel/notice.rs)).
- Kept wallpapers that were not read show `--`, and a change to them is
  refused rather than written over the stored set.
