# ADR 0024, review: both reviews and where each finding is met

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md).

## The first review

The first draft shipped each bundle as an import of the disk plan, pinned
by a signed capsule and served by vfs from the data volume. A security
review rejected it with six blockers. This revision drops the imports.

| # | Finding | Severity | Where it is met |
|---|---|---|---|
| 1 | The seal was circular | blocker | No signed file in a bundle; bundles, roots, seal, kernel in that order ([trust](0024-toolchains-in-a-verified-region-trust.md)) |
| 2 | An installed disk carries no imports | blocker | The installer streams `NONOS-TOOLS` ([region](0024-toolchains-in-a-verified-region-region.md)) |
| 3 | A live boot copies each bundle into RAM | blocker | Read in place, never through the loader copy |
| 4 | `MkDataImport` binds nothing to its caller | blocker | No import, name or record; records baked in the kernel |
| 5 | vfs could not serve volume files safely | blocker | `MkToolchainRead` by a mark; vfs gains no cap; `/toolchains` read only |
| 6 | No release route starts a program from a bundle | blocker | The [start](0024-toolchains-in-a-verified-region-start.md) amendment, accepted with conditions after its security review, each met there; T8 built after it, unit by unit ([plan](0024-toolchains-in-a-verified-region-plan.md)). Open: starting what a person builds on a release, the local form, waits on a later record, which Done needs |
| 7 | 256 enrollment slots, about 170 used | major | T2 counts; T7 waits on a reviewed change if they do not fit |
| 8, 9 | The import call and the 30 imports | major | No import |
| 10 | Format hazards | major | Every rule written in [format](0024-toolchains-in-a-verified-region-format.md) |
| 11, 12 | Who reads the bytes; dependencies of Done | minor | Public bytes, stated; both named in Done |

## The second review

The second review accepted the revision with conditions:

| # | Condition | Where it is met |
|---|---|---|
| 1 | The table was covered only by the root, checked once (blocker) | The whole body is chunked from byte 0; the root is over the fixed sizes and the chunk hashes ([format](0024-toolchains-in-a-verified-region-format.md)) |
| 2 | The vfs mark from a namespace | A mark for the pid `spawn_vfs_capsule` gets, cleared at death, never by `MkCapsuleLoad` ([trust](0024-toolchains-in-a-verified-region-trust.md)) |
| 3 | 64 bundles did not fit one sector; the list was unchecked | A 4 KiB list of name and start, lengths from the records, with its refusals ([region](0024-toolchains-in-a-verified-region-region.md)) |
| 4 | No installer read path | The installer mark, streamed reads, read back, region and kernel from one image |
| 5 | The region could never grow | Sized to the ceiling; the update rewrites it, the list last |
| 6 | Parts refused every real pair | Directories merge; a meeting file refuses the part |
| 7 | A finder for the partition on a stick | Its own GUID and lookup apart from `places`; the stick gets the entry |
| 8 | The cost of a chunk a read | A bounded cache of checked chunks, its budget measured in T4 |
| 9 | Sizes from a hostile list | Sizes from the baked records only; hashes streamed, checked at first read |
| 10 | Hash then copy | Hashed and copied from one buffer no driver reaches; shootdowns between chunks |
| 11 | Enrolled ELF equals bundle ELF | The seal refuses a program that differs |
| 12 | No listing call | `MkToolchainList` |
| 13 | The seal order | Corrected: bundles, roots, seal and enrollment, kernel |

## The third review

The third review accepted with two conditions and five text fixes:

| # | Finding | Where it is met |
|---|---|---|
| 1 | The installer mark named no real identity | The existing check of both installers, pid and measurement, for the life of the process ([trust](0024-toolchains-in-a-verified-region-trust.md)) |
| 2 | A write refusal cannot stop a driver | The claim corrected; every client path refuses; drivers meet the chunk check ([region](0024-toolchains-in-a-verified-region-region.md)) |
| 3 | vfs could not check a part root | `MkToolchainList` gives the root; a mismatch refuses the bundle, logged |
| 4 | Every bundle hashed at mount | Mounted on first lookup |
| 5 | The installer could not read the hashes | It hashes the checked body itself; kernel identity by the measured digest |
| 6 | Stick imports could meet the region | The image build refuses that plan |
| 7 | Held hashes never evicted | The build sums them against a kernel budget |

## The fourth check

The fourth check found the third-round conditions met and asked for four
fixes, made here: vfs holds the checked table of a mounted bundle under a
cap the build checks, rather than reading entries one at a time; the
installer hashes the same span of the kernel file the loader hashed, with a
call of T6 for the handed-over hash; an empty bundle ends at its table, in
the text and a test; and stale comments of the first draft are gone from
the crate.

The records file was first to be baked into the sealed trust set, which
only the owner reseals. It is committed beside it instead and published
with the release, so anyone can check what a release kernel trusts; a
build override is for development only, refused by a release.

Each unit from T4 on is reviewed as a diff before it lands.

## T6d, the update

The design review accepted with conditions, met as the
[update](0024-toolchains-in-a-verified-region-update.md) page records. The
first diff review accepted with three conditions, all met: the fault
sweeps fail when a target failure is taken for a stick failure and clears
the list; the text of a stopped update says the list is not settled, and
the page names a disk that refuses the clear; doc comments on private
items became plain comments. Its advice is taken too: the clear is swept
at every request and sent once more when it fails, and a fresh plan with
an update reason is refused, both under test. The second diff review
accepted, with two wording fixes to the tests and a doc comment, made.
