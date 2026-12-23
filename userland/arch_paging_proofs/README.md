# arch_paging_proofs

Host proofs for the page-table descriptor encoders of each backend, compiled
side by side from the kernel tree by `#[path]`: `src/arch/paging/descriptor`
(the x86_64 and riscv64 encoders, the aarch64 bits, build and read) and the
aarch64 memory attribute kinds. A boot only exercises one of them, so this is
where they are compared. `src/wx_every_arch_tests.rs` reads the bits each
backend's `leaf` sets as the hardware reads them: a user page is writable and
executable at user level only when its flag word asked for both, and on
aarch64 and riscv64 never one the kernel may execute. The crate also checks the civil calendar conversion in
`src/sys/clock/civil` in both directions, which the CMOS clock and the PL031
each use one way. It also holds the `TLBI VAAE1IS` operand
(`src/arch/aarch64/mmu/tlbi_operand.rs`) to the layout of the architecture: no TTL
hint and no RES0 bit for any address, and VA[55:12] in bits 43:0. A page EL0 may run is
brought into step with instruction fetch before it is mapped, over a model of the
caches (`src/arch/aarch64/cpu/code_sync.rs`). 54 tests, and 8 Kani proofs (`cargo kani`) that the `proof-crates-kani` job
of `verify.yml` runs.

Run with `cargo test --release` from this directory. `nix flake check` runs
the same as `proofs-arch_paging_proofs`, with overflow checks on and clippy. See [the proofs page](../../docs/overview/proving-the-kernel.md).
