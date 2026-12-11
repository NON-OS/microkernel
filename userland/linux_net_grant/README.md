# linux_net_grant

The guest family of a Linux personality, granted the anonymity network by the
front that carries its streams, without the personality ever holding Network
(userland/capsule_linux/design/network-grant.md).

The kernel reports facts (`Facts`, MkFamilyFact); this crate decides:
whether a family may have a grant (`decide`), whether a sender is served now
(`Grants::admits`), and whether a stream may go where it asks
(`Grants::may_reach`). Every grant is bound to one family by the kernel
generation for it, checked on every request.

It is no_std and holds no state of its own beyond the grant table a front
keeps. It is used by [capsule_linux](../capsule_linux/README.md),
[capsule_net_anon](../capsule_net_anon/README.md) and
[capsule_socks5](../capsule_socks5/README.md); the design is
[network-grant.md](../capsule_linux/design/network-grant.md).

## Tests

```
cargo test --manifest-path userland/linux_net_grant/Cargo.toml
```

19 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/tests/vouched.rs` | 6 | A grant by policy: NET_ANON in a policy vouched as a local trailer and a program proved in the same family, and nothing for bytes that are not a policy or a blob measured another way |
| `src/tests/reach.rs` | 4 | A box is read from the argv of the kernel alone and reaches only its destinations, a policy grant reaches anywhere on its network, and a sender with neither Network nor a grant is not served |
| `src/tests/rows.rs` | 5 | A grant serves only the family it was made for: none while the family changes, the next family under the pid is refused, ended families are reaped, and a full table keeps its rows |
| `src/tests/fronts.rs` | 4 | The fronts read as text: net.anon numbers the grant ops as this crate does, both fronts gate every request and stream open, and neither logs or keeps the argv |

The CI lane is `userland/linux_net_grant` (`tools/nix/test-lanes.json`).

## Limits

It decides from the facts it is handed. That the facts of the kernel are true,
and that a front asks before every stream, is shown in the kernel and in
each front, not here.
