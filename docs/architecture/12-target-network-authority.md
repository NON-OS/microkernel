# Target kernel: narrow network authority for the Linux personality

## Today

Network authority is the Network capability bit (bit 2). It grants no system call; on the system-call gate its only effect is to disqualify its holder from `MkAttestDoc` ([`src/syscall/caps/checks/system.rs:62-69`](../../src/syscall/caps/checks/system.rs#L62-L69 "can_attest_doc")). It is a property the service registry adds to eleven network services, so that only a holder of the bit may send to them ([`src/services/registry/policy.rs:26-38`](../../src/services/registry/policy.rs#L26-L38 "NETWORK_SERVICES"), [`src/services/registry/policy.rs:88-96`](../../src/services/registry/policy.rs#L88-L96 "required_caps")).

The Linux personality runs in several roles, each a separate spawn of the same signed ELF with a different endpoint and a different subset of its manifest optional capabilities ([`src/userspace/capsule_linux/roles.rs:23-72`](../../src/userspace/capsule_linux/roles.rs#L23-L72 "Role"), [`src/userspace/capsule_linux/role_spawn.rs:36-56`](../../src/userspace/capsule_linux/role_spawn.rs#L36-L56 "spawn_role")). The run role starts without Network. When the program it is about to run has `NET_ANON` in its policy, the personality asks to be started again (userland/capsule_linux/src/linux/run_net.rs:56-72 (deleted)): it calls `MkLinuxRunNet` and exits, the kernel checks that the caller is the run role started for that package and queues the package for init (src/syscall/microkernel/linux_run_net.rs:39-60 (deleted)), and init spawns the whole personality again as `app.linux.run.net`, whose extra capability is Network (src/userspace/capsule_linux/run_net.rs:29-36 (deleted)). That role re-binds the policy and refuses any program without `NET_ANON` (userland/capsule_linux/src/linux/run_net.rs:36-49 (deleted)).

Three consequences:

1. **The whole personality holds Network** for the run: its file code, its terminal, its signal machinery, every guest process it serves, and the socket path of the one program whose policy grants it is a small part of that. A bug anywhere in 82,441 lines of personality is a bug with network authority.
2. **Network is all or nothing.** The bit opens every network service: `net.tcp`, `net.udp`, `net.dns` and `net.sockets` as well as the anonymity fronts. The rule that the stream of a guest goes only through Tor or Nym, never Direct (`userland/capsule_linux/src/linux/net/guest_route.rs:17-33`), and only to the destinations its policy names, is enforced by the personality own code, which holds the authority to break it.
3. **The network bit is not proved.** The attestation statement covers the manifest required capabilities (`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:81`); Network is optional for the personality, added by the role (src/userspace/capsule_linux/run_net.rs:35 (deleted)).

The restart also costs a whole spawn of the personality (verification, load, stacks, endpoints) before a networked program can start.

## Parts

- [The design and the interim authority of the anonymity fronts](12-target-network-authority-interim.md)
- [The target netgrant, what the personality can do, and the migration](12-target-network-authority-netgrant.md)
