# A guest family network, granted without Network

The kernel reports facts, and a userland service decides. This replaces
the respawn into a network role
(`app.linux.term.net`, `app.linux.run.net`), after which the whole
personality held Network.

## What was wrong with the respawn

A run the policy grants of whose program NET_ANON started in a role without
Network, proved and bound its program, asked the kernel by `MkLinuxRunNet`,
exited with `LINUX_ASK_NET`, and was started again in a role holding Network,
where it read, proved and bound its program again.

- **Time.** The first role and the second spawn gate cost 0.65 to 0.78 s on
  the least-loaded TCG boot (docs/release-evidence/0.9.3/lock/bm.serial.log
  lines 1886 to 1919), a median 1.1 s on KVM across 11 runs
  (kvm-guest-gate), and 44 to 56 s in the loaded boot-2.
- **Isolation.** The second role held Network for the whole run. An 82K-line
  capsule that answers hostile guests' system calls could then reach
  `net.tcp`, `net.ip`, `net.udp`, `net.dns` and every other direct service:
  the rule that the streams of a guest leave only over Nym or Tor was the
  personality to keep, and nothing below it kept it.

## The design

```
 guest ─trap─▶ personality (ForeignExec, no Network)
                   │ GRANT, then streams
                   ▼
        net.socks5 / net.anon (Network)  ──MkFamilyFact──▶ kernel
          decide the grant, carry streams                  (facts only)
```

## Parts

- [The kernel: facts and plumbing, nothing about Linux](network-grant-kernel.md)
- [Userland: the decision, and the personality](network-grant-userland.md)
- [The alternative where the kernel decides, and open questions](network-grant-alternatives.md)

## What each part is trusted for

- **Kernel:** the measured set is only what it verified; argv is what it set
  at spawn; a sender pid is the sender; the registry exception names two
  services.
- **net.anon, net.socks5:** grant only on the checks of [the userland decision](network-grant-userland.md#userland-the-decision); carry only
  anonymity streams (unchanged).
- **The personality:** prove before run; the box and policy destination
  lists; no guest reaching the memory of another. It is no longer trusted to keep
  a guest off the direct network: it cannot reach it.
