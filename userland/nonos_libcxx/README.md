# nonos_libcxx: the C++ runtime for NONOS

LLVM C++ runtime, libc++, libc++abi and libunwind, built as static
archives on the NONOS C library (`userland/nonos_musl`) for x86_64 and
aarch64, with `nonos-c++`, which compiles and links a C++ program as
`nonos-cc` does a C one. The release is LLVM 21.1.8, the one
`tools/nix/pins.nix` pins as `llvmPackages_21`.

## Building

```
userland/nonos_musl/build.sh target/nonos_musl                  # or target/nonos_musl-aarch64 aarch64
userland/nonos_libcxx/build.sh target/nonos_libcxx              # or target/nonos_libcxx-aarch64 aarch64
target/nonos_libcxx/nonos-c++ -std=c++23 -O2 -o app app.cc
```

`build.sh` fetches the project tarball of the release, held to the sha256 it
pins (`LLVM_DL` names a directory that already holds it), unpacks only the
trees a runtimes build reads, and installs the three runtimes into a copy
of the C library sysroot (`$OUT/sysroot`). It needs clang 19 or later, as
libc++ 21 does: the dev shell clang 21 is.

## How it runs

| Part | On NONOS |
|---|---|
| allocation, strings, containers, iostreams, `std::format`, `std::filesystem` | the C library: files over vfs_pool, the heap over MkMmap |
| `std::thread`, `std::mutex`, `std::condition_variable` | pthreads over MkThreadSpawn and the futex of the kernel |
| `std::atomic::wait` and `notify` | `syscall(SYS_futex)`, which the C library serves (`<linux/futex.h>` in its overlay names the operations) |
| exceptions | libc++abi over the libunwind of LLVM. `nonos-c++` links with `--eh-frame-hdr`, and libunwind finds the index through `dl_iterate_phdr`, over the program headers crt1 passes as AT_PHDR |
| shared libraries | none: NONOS has no dynamic loader, so `nonos-c++ -shared` is refused, as `nonos-cc -shared` is |

Every program `nonos-c++` links is a static PIE whose only relocations are
relative, as the loader of the kernel applies them.
