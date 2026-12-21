# Classification: what stays, what moves, what is deleted

Every subtree of `src/` gets one of five outcomes. The full table, one row per path prefix, is the appendix; [method.md](method.md) gives the script that applies it. This page gives the rule, the decisions and the reasons.

| Class | Meaning | phys | code |
|---|---|---:|---:|
| K | Stays in ring 0 as it is, apart from the object-model changes of [07-target-object-model.md](07-target-object-model.md) | 134,781 | 68,469 |
| R | Stays in ring 0 in a reduced form; the rest moves or is deleted | 51,949 | 27,531 |
| U | Moves to a named userland service | 96,019 | 49,693 |
| D | Deleted: dead or inert today, or made redundant by a move | 67,067 | 41,054 |
| X | Not compiled for x86_64; the same rules apply to it when another architecture ships | 47,100 | 22,897 |

The phys figures for K and R are the current sizes of the code that stays. The target size of ring 0 is worked out in [13-migration-plan.md](13-migration-plan.md).

## Parts

- [The rule and the destination services](04-classification-rule.md)
- [Decisions by area: K, R, U and D](04-classification-decisions.md)

## What the classification does not decide

- **The object model.** K code keeps its function and changes its representation: the 44-bit word becomes capabilities to objects, named inboxes become endpoints. That change is in [07-target-object-model.md](07-target-object-model.md).
- **Target sizes.** An R row "what stays" is a design statement; the line budget it implies is in [13-migration-plan.md](13-migration-plan.md).
- **Other architectures.** The X trees (47,100 lines) follow the same rules; their own audit is out of scope while x86_64 is the only release target.

## The classification table

The full table is [classes.tsv](classes.tsv), tab-separated: path prefix under `src/`, class, destination, as [its header row](classes.tsv#L1 "prefix") names the columns. Each file takes the row of its longest matching prefix. Under `src/hardware`, a `*_capsule` directory without a row is `U init`, and its `client/` and `protocol/` are `D` unless the capsule is nvme, ahci, virtio_blk or usb_msc, whose clients go to storage. `classify.py` in [method.md](method.md) reads it as it is.
