# nonos_ruby: CRuby for NONOS

CRuby 4.0.9 (`tools/nonos_ruby/pins.py`) built as native NONOS programs on
the NONOS C library (`userland/nonos_musl`): a static `miniruby` and a
static `ruby` with its extension libraries and encodings linked in, each
the same static PIE a C program is. Nothing here runs under the Linux
personality. This page is for someone building or changing the port; it
states what was built and what was run on the build machine. On a booted
NONOS, `ruby` runs the upstream tests in the development capsule
`userland/capsule_ruby_test`.

## Parts

- [Building, how it stays native, and what is configured out](docs/building.md)
- [The tests, and what the probe recorded](docs/tests.md)
- [What the C library does not answer, the test capsule, and what is not done](docs/gaps.md)

## Installed size

What `build.sh` installs for a program to run, in bytes: `ruby`, stripped,
9 152 424 on x86_64 and 9 184 200 on aarch64, and the standard library
under `lib/ruby/4.0.0`, 782 files of 6 417 150; the longest path, 95
bytes, is `lib/ruby/4.0.0/rubygems/vendor/molinillo/lib/molinillo/dependency_graph/add_edge_no_circular.rb`. Left out: the bundled
gems (1053 files, 8 867 380), which a program loads only by name, and the
headers and `libruby-static.a`, which build C extensions NONOS cannot load.
The build directory path is written into `ruby`, so its size moves with
that path by a few bytes.
