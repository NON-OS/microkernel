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
