# Design principles: Refuse rather than fall back

Part of [Design principles](design-principles.md).

## Refuse rather than fall back

When something cannot be done safely, the code refuses and says why, instead of
taking a weaker path.

- No route beats the wrong route. A chosen network that is not running gives
  `Down`, never `Direct` (`pick` in
  [`userland/nonos_route_link/src/pick.rs:118-125`](../../userland/nonos_route_link/src/pick.rs#L118-L125 "Direct")). The wallet chain reads go
  over Nym or Tor even when Direct is chosen (`private_only` in
  [`userland/nonos_route_link/src/pick.rs:83-97`](../../userland/nonos_route_link/src/pick.rs#L83-L97 "private_only")).
- No factory address on the wire. The e1000 driver fails when it has no
  randomness for a station address, rather than fall back to the address in its
  EEPROM (`draw` in
  `userland/capsule_driver_e1000/src/init/station_address.rs:17-32`).
- No clock sync that names the machine. net.ntp asks a time server only when
  Direct is chosen (`step` in `userland/capsule_net_ntp/src/decide.rs:17-45`).
  No image built from a build profile starts it: init has `spawn_ntp` only when
  `nonos-capsule-net-core` is off
  ([`src/userspace/init/spawn_plan/network/mod.rs:31-32`](../../src/userspace/init/spawn_plan/network/mod.rs#L31-L32 "spawn_legacy_stack")), and no build profile
  turns on `nonos-capsule-net-ntp` (`tools/nix/config.nix`). The one kernel that
  carries it, the `nonos-mk-ntp-test` smoke test, has no [policy
  store](glossary-peer-list.md#policy-store), so net.ntp there cannot read Direct and asks
  nothing.
- No guessed CPU. The kernel runs on every core, and a CPU whose APIC id is in
  no descriptor halts rather than run as the boot CPU with the process
  and authority of another CPU (`cpu_id` in [`src/smp/cpu_id.rs:40-51`](../../src/smp/cpu_id.rs#L40-L51 "cpu_id")).
- No guessed Linux call. A call the Linux personality does not serve answers
  ENOSYS and names itself on the log (`unserved` in
  [`userland/capsule_linux/src/linux/serve/unserved.rs:23-43`](../../userland/capsule_linux/src/linux/serve/unserved.rs#L23-L43 "unserved")).

## Small files, and mod.rs only declares

The house rule is a file of at most 75 lines that does one thing, and a `mod.rs`
that only declares modules and re-exports them; `verification/ASSUMPTIONS.md`
calls it the 75-line rule. `nonos-ci/run-static-checks.sh` enforces it for the
bootloader: a bootloader `mod.rs` with anything but declarations fails
(`boot_mod_bodies` at [`nonos-ci/run-static-checks.sh:2483-2503`](../../nonos-ci/run-static-checks.sh#L2483-L2503 "firmware_sig")), and so does
one past 75 lines (`boot_mod_oversize` at
[`nonos-ci/run-static-checks.sh:2506-2512`](../../nonos-ci/run-static-checks.sh#L2506-L2512 "f")).

In the kernel it is a convention, not a check. 1,082 of the 7,528 Rust files under
`src/` are longer than 75 lines, and 36 of its 956 `mod.rs` files define a
function. Counted from the repository root on 2026-12-20:

```sh
find src -name '*.rs' -print0 | xargs -0 wc -l | awk '$2 != "total" && $1 > 75' | wc -l      # 1082
find src -name mod.rs | wc -l                                                                # 956
grep -lE '^\s*(pub(\([a-z]+\))? )?(const )?(unsafe )?fn ' $(find src -name mod.rs) | wc -l    # 36
```
