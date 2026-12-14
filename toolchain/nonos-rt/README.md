# nonos-rt

`nonos_rt` is the startup object of a Rust `std` program on NONOS: it provides `_start`, which calls the `main` rustc emits and hands its return value to the kernel through the `MEXT` exit call ([`Cargo.toml:4`](Cargo.toml#L4 "_start"), [`src/lib.rs:32`](src/lib.rs#L32 "_start")). It plays the part a libc `crt0` plays on a hosted target, so application source stays unmodified. It guarantees that `_start` never returns: every arch path ends in a `noreturn` trap.

The build emits it as `nonos_rt.o`, one per user target, and every `std` capsule links it ([`mk/20-build.mk:349`](../../mk/20-build.mk#L349 "NONOS_RT_OBJ"), [`mk/20-build.mk:394`](../../mk/20-build.mk#L394 "NONOS_RT_OBJ")). The packaging scripts use it too ([`nonos-pack.sh:17`](../nonos-pack.sh#L17 "nonos-rt")), and the [`nonos-sysroot`](../nonos-sysroot/README.md) build places it beside `std` ([`capsules.nix:77`](../../tools/nix/capsules.nix#L77 "nonos_rt.o")).

[`src/lib.rs:31-35`](src/lib.rs#L31 "no_mangle")
```rust
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    let code = main(0, core::ptr::null());
    arch::exit(N_MK_EXIT, code as i64);
}
```

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `_start` and the `MEXT` tag, built with `tag4` ([`lib.rs:25`](src/lib.rs#L25 "N_MK_EXIT")) |
| [`src/arch/x86_64.rs`](src/arch/x86_64.rs) | `syscall` with the number in `rax`, the code in `rdi` ([`x86_64.rs:23`](src/arch/x86_64.rs#L23 "syscall")) |
| [`src/arch/aarch64.rs`](src/arch/aarch64.rs) | `svc #0` with `x8` and `x0` ([`aarch64.rs:23`](src/arch/aarch64.rs#L23 "svc")) |
| [`src/arch/riscv64.rs`](src/arch/riscv64.rs) | `ecall` with `a7` and `a0` ([`riscv64.rs:24`](src/arch/riscv64.rs#L24 "ecall")) |
| [`src/arch/mod.rs`](src/arch/mod.rs) | selects `exit` by `target_arch` |

The kernel defines the same tag as `MkExit` ([`defs.rs:46`](../../src/syscall/numbers/defs.rs#L46 "MkExit")).

## Run it

```sh
cd toolchain/nonos-rt && cargo rustc --release --target ../../userland/x86_64-nonos-user.json -Zbuild-std=core -- --emit obj=nonos_rt.o
```

The command is the rule at [`mk/20-build.mk:397`](../../mk/20-build.mk#L397 "nonos-rt") with a local output path. The crate has no tests; a host `cargo test` stops with "entry symbol `main` declared multiple times", as seen here on 2026-12-14.

## Limits

- `main` is called with `argc` 0 and a null `argv`; arguments and environment reach the program another way, not through `_start` ([`src/lib.rs:33`](src/lib.rs#L33 "null")).
- No stack setup, TLS or constructors run here; that is left to the kernel spawn path and `std`.
- Only x86_64, aarch64 and riscv64 compile; any other target has no `exit`.
