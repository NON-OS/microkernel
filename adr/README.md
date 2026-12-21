# Architecture decision records

Each record here settles one change to NØNOS that crosses a boundary: the
kernel, the trust path, a system call or a public format. A record states
its status at its top; the table copies each status as the record gave it
on 2026-12-20, and the record itself is the source.

A record is proposed until a review accepts it, and accepted with conditions
when the review names what must hold before each part lands. Accepted is a
decision, not a build.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-toolkit-design-system.md) | one design system, in the toolkit | proposed, 2026-10-16 |
| [0002](0002-thread-redirect.md) | a thread of a process redirected at its next return to user mode | proposed, 2026-12-06 |
| [0003](0003-publish-time-quote.md) | a quote made at publish time, so a second machine can check the receipt of an app | accepted, 2026-12-14 |
| [0004](0004-spawn-image-staged-in-frames.md) | the spawn image staged in frames, outside the kernel heap | accepted with conditions, 2026-12-12 |
| [0005](0005-release-roots-reset.md) | a consented reset of a bad kept list of release roots | proposed, 2026-12-11 |
| [0006](0006-clang-lld-image-bound.md) | clang and ld.lld on NONOS, the image bound and starting what they build | accepted with conditions, 2026-12-12 |
| [0007](0007-dev-set-scoped.md) | a development image builds and enrolls only the dev_only capsules it carries | accepted with conditions, 2026-12-12 |
| [0007](0007-thread-signals.md) | a signal sent to another thread of the process | accepted, 2026-12-20 |
| [0008](0008-trap-origin-pin.md) | the kernel holds where a native program may trap from | accepted with conditions, 2026-12-15 |
| [0009](0009-memory-objects.md) | memory objects and address spaces as capability objects | accepted, 2026-12-20 |
| [0010](0010-tpm-attestation-to-ring-3.md) | the attestation document is read and written in ring 3 | accepted, 2026-12-20 |
| [0011](0011-acpi-device-scan-stays.md) | the ACPI device scan stays in ring 0 | proposed, 2026-12-20 |
| [0012](0012-product-calls-to-services.md) | product system calls become requests to services | proposed, 2026-12-20 |
| [0013](0013-init-as-root-task.md) | init becomes the root task | proposed, 2026-12-20 |
| [0014](0014-storage-capsule.md) | the file layer and disk discovery move to a storage capsule | accepted, 2026-12-20 |
| [0015](0015-surfaces-as-memory-objects.md) | surfaces become shared memory objects the compositor owns | proposed, 2026-12-20 |
| [0016](0016-broker-mechanism-and-policy.md) | the broker keeps the windows, a device manager picks the driver | accepted, 2026-12-20 |
| [0017](0017-futex-and-yield.md) | futex and yield as target calls | accepted, 2026-12-20 |
| [0018](0018-timers-onto-notifications.md) | one-shot timers onto notifications | accepted, 2026-12-20 |
| [0019](0019-thread-objects.md) | threads as capability objects | accepted, 2026-12-20 |
| [0020](0020-device-calls.md) | the device, IOMMU and interrupt calls of the target surface | proposed, 2026-12-20 |
| [0021](0021-suspend-to-idle.md) | suspend to idle, ordered in ring 3 and parked in ring 0 | proposed, 2026-12-20 |
| [0022](0022-capsule-spawn-table.md) | one table for the built-in capsule spawners | proposed, 2026-12-20 |
| [0023](0023-debug-console-object.md) | the debug console as a capability object | accepted, 2026-12-20 |
| [0024](0024-toolchains-in-a-verified-region.md) | the toolchains in a verified read-only region | proposed, 2026-12-21 |

Two records carry the number 0007.

Most records from 0009 on belong to the move to capabilities that name
objects; [the target object model](../docs/architecture/07-target-object-model.md)
is the design they follow, and [object capabilities](../docs/kernel/object-capabilities.md)
says what of it runs today.
