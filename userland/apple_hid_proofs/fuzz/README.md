# apple_hid_proofs fuzz

The cargo-fuzz targets for [`capsule_driver_apple_hid`](../../capsule_driver_apple_hid/README.md), the driver of the
built-in keyboard and trackpad of an Apple silicon Mac, over what each of them sends.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`apple_pad_driver`](fuzz_targets/apple_pad_driver.rs#L59 "fuzz_target!(") | With a key held, no record of the trackpad lets it go; the click goes down and up in turn and is up once the relay closes; no report moves the pointer past the cap of the gesture engine. | nightly ([list](../../../fuzz/targets.json)) |
| [`apple_keys_driver`](fuzz_targets/apple_keys_driver.rs#L59 "fuzz_target!(") | Any reports of the keyboard, with Fn and media keys, lost records and time between them: no key comes up that is not down, and none is down once the relay closes. | nightly ([list](../../../fuzz/targets.json)) |
| [`apple_mouse_driver`](fuzz_targets/apple_mouse_driver.rs#L58 "fuzz_target!(") | Any reports of the trackpad as a mouse, among finger reports and new descriptors: a button goes down and up in turn and is up once the relay closes, and a key held stays. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- Run for 60 s on 2026-12-24, about 0.75 million inputs, no failure. With the click not let go at the close, or a bad report
  of the trackpad releasing the keys, it failed at once.
- The multitouch report alone is fuzzed against a model by `apple_pad` in [hid_decode](../../hid_decode/fuzz/README.md), and the
  relay by `hid_relay` in [apple_proofs](../../apple_proofs/fuzz/README.md).
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

```
cd userland/apple_hid_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run apple_pad_driver -- -max_total_time=1800
```
