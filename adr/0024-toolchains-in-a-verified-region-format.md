# ADR 0024, format: the bundle, its chunks and its root

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.

## The `nonos-tc/1` bundle

All integers little endian. Sizes are fixed, so an entry is found by its
index and a path by halving the sorted table:

```text
  header, 128 bytes   0..8 magic "NONOSTC1", 8..12 version 1,
                      12..16 entry count, 16..24 table length,
                      24..32 body length, 32..64 name, NUL padded,
                      64..128 zero
  entry, 320 bytes    0..256 path, NUL padded, relative to the root;
                      256..260 mode; 260..264 kind;
                      264..272 offset; 272..280 length;
                      280..312 root of the bundle a part names, else zero;
                      312..320 zero
  payloads            each on a 4096-byte boundary, in table order; the
                      body is the header, the table and the payloads
  chunk hashes        on the next 4096-byte boundary after the body:
                      32 bytes a chunk, BLAKE3 of each 64 KiB of the body
                      from byte 0; the last chunk is short
```

The root of a bundle is BLAKE3 over the magic, the name field, the body
length, the table length and the chunk hashes, in that order. The header
and the table lie in the chunks like any payload, so every byte a reader
takes, an entry included, passes the check of its chunk at the read. The
kernel bakes, per bundle, the name, the root, the body length and the table
length, 80 bytes, and takes every size from there, never from the disk.

## The rules a reader checks before it serves a byte

- The magic, the version, at most 65 536 entries, a table length equal to
  the header and the entries, a body length that ends at the last byte of
  the last payload (or at the end of the table when there is no file), at most 262 144 chunks (16 GiB of body), and zeros everywhere
  the layout keeps them.
- The name: lowercase letters, digits, `.`, `-`, `_`, starting with a
  letter or digit, at most 32 bytes.
- Each path: relative, at most 256 bytes, printable ASCII, no empty, `.`
  or `..` component. The longest path of each toolchain is measured in T2
  before the field is frozen.
- Paths in strictly rising order, so none repeats; every parent a
  directory entry, so no file and no part is the parent of another path.
- Kind and mode together: a file is 0644 or 0755 with its payload; a
  directory is 040755 with offset and length zero; a part is 040755 with
  offset and length zero, a name as its path, not the name of its own
  bundle, and the nonzero root of the bundle it names.
- Payloads disjoint: each on the boundary, after the table and the payload
  before it, ending inside the body, with checked sums. There are no
  links; a second name ships its bytes twice.

## Parts

A part names a bundle by name and root together, so rustc gets the one
LLVM it was built with. A part may not name a part. Mounted, the two trees
merge: a directory of one meeting a directory of the other is one
directory. A file meeting a file or a directory, or a part whose root is
not the root the kernel gives for that name, refuses the whole bundle,
logged, rather than serving it without its part. rustc and LLVM each carry `bin`, `lib`
and `include`, and T5 tests their real trees.

## What goes in

Stripped programs and libraries, targets `x86_64-nonos-user` and
`aarch64-nonos-user`, the sysroot each compiler needs, and the sources a
runtime reads to run: `GOROOT/src` for Go, the standard library of Python
as files. No debug data, no tests, no documentation, nothing signed, and
nothing secret: a bundle is public bytes, readable by anyone who reads the
disk.

## The budget

The packer measures each bundle and holds it to a budget it keeps; one past
its budget fails, naming its size, its budget and its ten largest entries.
The image build holds the sum of all bundles to one ceiling, and an
installed region is sized to that ceiling
([region](0024-toolchains-in-a-verified-region-region.md)). No bundle is
measured yet: rustc on NONOS has no recorded size
([`README.md:123`](../userland/nonos_rustc/README.md#L123 "no size")).
T2 measures each and writes the first budgets. The kernel holds 32 bytes of
chunk hash a 64 KiB chunk of a bundle in use: 512 KiB a GiB.
