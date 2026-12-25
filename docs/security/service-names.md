# Service names

Many checks decide who a caller is by the service name it holds:

- the kernel held drivers, reachable only by the services that drive them
  ([`callers_of`](../../src/services/registry/held.rs#L53 "callers_of"));
- the administrative calls of the network stack (`authz.rs` in
  [`capsule_net_dns`](../../userland/capsule_net_dns/src/server/authz.rs#L38 "admin"),
  [`capsule_net_ip`](../../userland/capsule_net_ip/src/server/authz.rs#L34 "authorized"),
  [`capsule_net_l2`](../../userland/capsule_net_l2/src/server/authz.rs#L32 "authorized") and
  [`capsule_net_nym`](../../userland/capsule_net_nym/src/server/authz.rs#L41 "admin"));
- the file store installer gate (`capsule_vfs`);
- the policy and wallpaper setters;
- `input_router` pointer grabs;
- every app check that a control message came from `desktop_shell`.

A name is only as good as the rule for who may hold one.

## Who may hold a name

A capsule in the kernel image registers the names its spawn site gives it. At
run time a capsule may register only its own endpoint, or one of five
`net.*` names when it holds the right to register
([`allowed`](../../src/syscall/microkernel/ipc/register_allowed.rs#L25-L45 "allowed"),
[`RUNTIME_REGISTRABLE`](../../src/services/registry/reserved.rs#L39-L40 "RUNTIME_REGISTRABLE")).

A capsule loaded from the file store with `MkCapsuleLoad` declares its names
in its signed manifest. Since K18 the kernel holds those names to a rule
before anything is spawned ([`check`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/names.rs#L33-L46 "check"),
[`admit_loaded`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L52-L74 "admit_loaded")). A reply inbox
`endpoint.<x>.reply` counts as the name `<x>` ([`stem`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L31-L45 "stem")).

- The inboxes of the kernel itself (`endpoint.<number>`) and `proc.` names are
  those of nobody ([kernel inbox](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L39 "kernel_inbox")).
- Every name a spawn site in this image declares, and every name under it,
  belongs to the namespace that the capsule of spawn site is signed under
  ([`baked_names.rs`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs#L17 "service"),
  [`APPS`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs#L20 "APPS"), [owner rule](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L62-L65 "owner")).
  Only the NONOS root signs `systems.nonos.*`.
- Every `driver.*` and `net.*` name belongs to `systems.nonos.<that name>`,
  whether or not the image carries it ([`FAMILIES`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs#L28 "FAMILIES"),
  [member rule](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L66-L69 "families")).
- A publisher capsule, one whose namespace is not `systems.nonos.*`,
  declares only its own namespace, or names under it:
  `com.example.game_2048` or `com.example.game_2048.worker`, and the reply
  `endpoint.com.example.game_2048.reply`
  ([`OutsideNamespace`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L70-L72 "publisher")).

The rule reads nothing about who is running. A store capsule that declares
`compositor` is refused while the compositor runs, in the second after it
ends and before init restarts it, and after init has given up restarting it.

The reservation lasts as long as the image. It ends for a name only when a
later signed kernel image no longer carries that spawn site.
`scripts/check_baked_names.py` holds the tables to the image spawn sites
and to each capsule `Capsule.mk` namespace, and runs a self-test
([`--self-test`](../../scripts/check_baked_names.py#L52 "add_argument"),
[`tools/nix/checks.nix:443`](../../tools/nix/checks.nix#L443 "check_baked_names")).

A refused load answers `EPERM`, -1
([`src/syscall/microkernel/capsule_load/errno.rs:44`](../../src/syscall/microkernel/capsule_load/errno.rs#L44 "ReservedName")).
That is apart from `EACCES` for a signature or proof that fails
([`src/syscall/microkernel/capsule_load/errno.rs:65`](../../src/syscall/microkernel/capsule_load/errno.rs#L65 "TrustAnchor")), and
`EEXIST` for a name a live instance already holds
([`src/syscall/microkernel/capsule_load/errno.rs:38`](../../src/syscall/microkernel/capsule_load/errno.rs#L38 "EndpointCollision")).

## See also

- [Capsule isolation](capsule-isolation.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [IPC services](../userland/ipc-services.md)
