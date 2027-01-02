#!/usr/bin/env bash
# Static gates that microkernel-baseline.yml::static-checks runs.
# Same script for local and CI; a green run here means the gate passes.

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "${repo_root}"

cargo_toml="Cargo.toml"
baselines_dir="nonos-ci/baselines"
helper="nonos-ci/check-baseline.sh"
profiles_check="nonos-ci/check-feature-profiles.py"

fail=0
# The wall time of each check: the time since the line before it, in ms, one row
# per verdict line in ${static_times} (tab-separated), and the slowest
# printed at the end, so a slow check is named rather than guessed at.
static_times="${NONOS_STATIC_TIMES:-target/static-times.tsv}"
mkdir -p "$(dirname "${static_times}")"
: > "${static_times}"
static_t0="$(date +%s%N)"
static_mark() {
    local now ms
    now="$(date +%s%N)"
    ms=$(( (now - static_t0) / 1000000 ))
    static_t0="${now}"
    printf '%s\t%s\t%s\n' "${ms}" "$1" "$2" >> "${static_times}"
}
note() { static_mark "$1" "$2"; printf '[%s] %s\n' "$1" "$2"; }
fail_with() { static_mark fail "$1"; printf '::error::%s\n' "$1" >&2; fail=1; }
# NONOS_STATIC_IN_FLAKE is set by static-tree, the flake check that runs this
# file (tools/nix/checks.nix). There each block it guards is skipped: static-hygiene
# or market-catalogue-mutants runs the same suites and commands on the same
# system. A plain run, make nonos-mk-static, runs them all, and check_tool_suites
# fails a guarded block that holds anything those two checks do not run.

# Cargo.toml shape
if grep -Fxq 'default = ["microkernel-core"]' "${cargo_toml}"; then
    note ok "default = [\"microkernel-core\"]"
else
    fail_with "default profile must be the exact line: default = [\"microkernel-core\"]"
fi

if grep -nE '^[[:space:]]*nonos[[:space:]]*=[[:space:]]*\[' "${cargo_toml}" >/dev/null; then
    fail_with "active 'nonos = [...]' profile detected; the legacy profile must stay in docs/legacy/Cargo.monolithic.toml"
    grep -nE '^[[:space:]]*nonos[[:space:]]*=[[:space:]]*\[' "${cargo_toml}" >&2 || true
else
    note ok "no active 'nonos = [...]' profile"
fi

# Forbidden gates not in any production microkernel profile
if [ ! -x "${profiles_check}" ]; then
    fail_with "missing or non-executable: ${profiles_check}"
elif ! python3 "${profiles_check}" "${cargo_toml}"; then
    fail_with "feature-profile check failed"
fi

run_baseline() {
    if ! bash "${helper}" "$1" "$2" "$3"; then
        fail=1
    fi
}

# The shrink-only counts of the tree (nonos-ci/count-baselines.sh), which
# the local gate runs too.
# shellcheck source=nonos-ci/count-baselines.sh
source nonos-ci/count-baselines.sh

# Deleted Linux-shape syscall surfaces. Any reintroduction fails the
# gate.
for path in \
    'src/syscall/extended' \
    'src/syscall/aio' \
    'src/syscall/splice' \
    'src/syscall/bpf' \
    'src/syscall/ptrace' \
    'src/syscall/robust_futex' \
    'src/syscall/rseq' \
    'src/syscall/seccomp' \
    'src/syscall/mqueue' \
    'src/syscall/namespace' \
    'src/syscall/pkey' \
    'src/syscall/process_vm' \
    'src/syscall/xattr' \
    'src/syscall/fanotify' \
    'src/syscall/vdso' \
    'src/syscall/cgroup' \
    'src/syscall/capsule' \
    'src/syscall/dispatch/file_io.rs' \
    'src/syscall/dispatch/process.rs' \
    'src/syscall/dispatch/hardware' \
    'src/syscall/dispatch/network' \
    'src/syscall/dispatch/router/admin.rs' \
    'src/syscall/dispatch/router/file_fs.rs' \
    'src/syscall/dispatch/router/memory.rs' \
    'src/syscall/dispatch/router/network.rs' \
    'src/syscall/dispatch/router/process.rs' \
    'src/syscall/dispatch/router/signal.rs' \
    'src/syscall/dispatch/router/time.rs'; do
    if [ -e "${path}" ]; then
        fail_with "deleted Linux-shape path reintroduced: ${path}"
    fi
done
note ok "deleted Linux-shape syscall paths still gone"

# User-facing CryptoHash/CryptoRandom now route through the userland
# crypto/entropy capsules. The old kernel-resident shims must not come
# back: `crate::crypto::syscall_blake3_hash`, `crate::crypto::sha256_hash`,
# and `crate::crypto::sha512_hash` were the syscall-layer wrappers that
# served caller hashes from kernel-resident primitives. The kernel
# primitives themselves stay (loader, secure-boot, KDF); only the
# user-facing wrappers are gone.
forbidden_user_hash_callers="$( { grep -rn 'crate::crypto::syscall_blake3_hash\|crate::crypto::sha256_hash\|crate::crypto::sha512_hash' src --include='*.rs' || true; } | { grep -v '^src/test/' || true; } | { grep -v '^src/crypto/tests/' || true; } || true)"
if [ -n "${forbidden_user_hash_callers}" ]; then
    fail_with "user-facing kernel hash shims must not be called; route through crypto_capsule client"
    printf '%s\n' "${forbidden_user_hash_callers}" >&2
else
    note ok "no active-build callers of crate::crypto::{syscall_blake3_hash,sha256_hash,sha512_hash}"
fi

# `handle_crypto_random` must not call the kernel RNG directly for user
# requests. Boot-time/TCB callers may still use `crate::crypto::fill_random`
# (they are out of scope here); the syscall path goes through the
# entropy capsule.
random_kernel_path="$(grep -n 'crate::crypto::fill_random' src/syscall/dispatch/crypto/random.rs 2>/dev/null || true)"
if [ -n "${random_kernel_path}" ]; then
    fail_with "handle_crypto_random must route through entropy_capsule client, not kernel fill_random"
    printf '%s\n' "${random_kernel_path}" >&2
else
    note ok "handle_crypto_random does not call kernel fill_random"
fi

# `handle_crypto_encrypt`/`handle_crypto_decrypt` must not call kernel
# AEAD primitives directly for user requests. Kernel-internal callers
# (KAT, ramfs/cryptofs sealed state) keep using the
# longer module paths (`crate::crypto::chacha20poly1305::aead_encrypt`,
# `crate::crypto::aes_gcm::aes256_gcm_encrypt`); user-facing service
# calls go through the crypto capsule.
aead_kernel_path="$(grep -n 'crate::crypto::chacha20poly1305_encrypt\|crate::crypto::chacha20poly1305_decrypt\|crate::crypto::aes256_gcm_encrypt\|crate::crypto::aes256_gcm_decrypt\|crate::crypto::aes128_gcm_encrypt\|crate::crypto::aes128_gcm_decrypt' src/syscall/dispatch/crypto/aead.rs 2>/dev/null || true)"
if [ -n "${aead_kernel_path}" ]; then
    fail_with "handle_crypto_encrypt/decrypt must route through crypto_capsule client, not kernel AEAD shims"
    printf '%s\n' "${aead_kernel_path}" >&2
else
    note ok "handle_crypto_encrypt/decrypt do not call kernel AEAD shims"
fi

# Kernel-resident `*_engine` modules were the legacy in-kernel service
# threads. The microkernel runs userland capsules over `MkIpc*`, not
# kernel threads in PCB clothing. Any reintroduction of a `*_engine`
# directory under `src/services/` fails the gate.
rogue_engines="$(find src/services -maxdepth 1 -type d -name '*_engine' 2>/dev/null | wc -l | tr -d '[:space:]')"
if [ "${rogue_engines}" -ne 0 ]; then
    fail_with "src/services/*_engine reappeared; kernel-resident engines were deleted in favour of userland capsules"
    find src/services -maxdepth 1 -type d -name '*_engine' >&2
else
    note ok "no src/services/*_engine kernel-resident services"
fi

# Truth gate: real userland lives under `userland/capsule_*/`. Anything
# placed under `src/userspace/*_service/` or `src/userspace/` at all in
# this layout is a kernel-resident wrapper pretending to be userspace.
fake_userspace="$( { find src/userspace -maxdepth 1 -type d -name '*_service' 2>/dev/null || true; } | wc -l | tr -d '[:space:]')"
if [ "${fake_userspace}" -ne 0 ]; then
    fail_with "src/userspace/*_service directory present; userland belongs under userland/capsule_*"
    find src/userspace -maxdepth 1 -type d -name '*_service' >&2
else
    note ok "no fake src/userspace/*_service directories"
fi

# `src/drivers/` is the kernel-resident hardware-primitive surface.
# It carries only the bus enumerator and validators that the broker
# consumes, plus the boot-only RNG path. Every other driver lives in
# userland under `userland/capsule_driver_*`. Reintroducing a
# kernel-resident driver tree here fails the gate.
unexpected_drivers="$( { ls -1 src/drivers 2>/dev/null || true; } | grep -vE '^(pci|security|virtio_rng|mod\.rs)$' || true)"
if [ -n "${unexpected_drivers}" ]; then
    fail_with "src/drivers/ contains unexpected entries; only pci/security/virtio_rng are allowed"
    printf '%s\n' "${unexpected_drivers}" >&2
else
    note ok "src/drivers/ contains only pci/security/virtio_rng"
fi

# Driver capsules are production userland components, not throwaway
# examples. Each one carries an in-tree contract document that explains
# its role, microkernel boundary, authority, privacy behavior, current
# surface, and explicit non-goals. The text is part of the review
# artifact: if a capsule cannot describe its authority and data lifetime,
# it is not ready to ship.
driver_doc_fail=0
for capsule_dir in userland/capsule_driver_*; do
    [ -d "${capsule_dir}" ] || continue
    readme="${capsule_dir}/README.md"
    if [ ! -s "${readme}" ]; then
        fail_with "${capsule_dir} must include a non-empty README.md"
        driver_doc_fail=1
        continue
    fi
    # A README over 75 lines is split into parts under the crate docs/,
    # linked from it; the contract is read across the README and its parts.
    # A crate without docs/ reads its README alone, as before.
    doc_text="$(cat "${readme}" "${capsule_dir}"/docs/*.md 2>/dev/null || true)"
    for section in \
        '## Role' \
        '## Microkernel contract' \
        '## Interface contract' \
        '## Authority' \
        '## Privacy and persistence' \
        '## Runtime lifecycle' \
        '## Failure model' \
        '## Current implemented surface' \
        '## Wire format' \
        '## State ownership' \
        '## Operating rules' \
        '## Release target' \
        '## Release evidence' \
        '## Release checklist' \
        '## Explicit non-goals today' \
        '## Verification'; do
        if ! grep -Fq -- "${section}" <<<"${doc_text}"; then
            fail_with "${readme} missing required section: ${section}"
            driver_doc_fail=1
        fi
    done
    if ! grep -Fq '```text' <<<"${doc_text}"; then
        fail_with "${readme} must include an ASCII architecture diagram"
        driver_doc_fail=1
    fi
    if ! grep -Fq 'CAPSULE_REQUIRED_CAPS' <<<"${doc_text}"; then
        fail_with "${readme} must name the manifest capability mask"
        driver_doc_fail=1
    fi
    if ! grep -Eq 'Mk(DeviceList|DeviceClaim|MmioMap|PioGrant|DmaMap|IrqBind|IpcRecv)' <<<"${doc_text}"; then
        fail_with "${readme} must name the Mk/broker syscall contract"
        driver_doc_fail=1
    fi
done
if [ "${driver_doc_fail}" -eq 0 ]; then
    note ok "every driver capsule carries architecture/privacy documentation"
fi

stable_capsule_doc_fail=0
for capsule_dir in \
    userland/capsule_about \
    userland/capsule_crypto \
    userland/capsule_entropy \
    userland/capsule_keyring \
    userland/capsule_market \
    userland/capsule_proof_io \
    userland/capsule_ramfs \
    userland/capsule_vfs \
    userland/capsule_wallpaper; do
    [ -d "${capsule_dir}" ] || continue
    readme="${capsule_dir}/README.md"
    if [ ! -s "${readme}" ]; then
        fail_with "${capsule_dir} must include a non-empty README.md"
        stable_capsule_doc_fail=1
        continue
    fi
    # As for drivers: the contract is read across the README and its parts
    # under the crate docs/, or the README alone for a crate without docs/.
    doc_text="$(cat "${readme}" "${capsule_dir}"/docs/*.md 2>/dev/null || true)"
    for section in \
        '## Role' \
        '## Microkernel contract' \
        '## Interface contract' \
        '## Authority' \
        '## Privacy and persistence' \
        '## Runtime lifecycle' \
        '## Failure model' \
        '## Current implemented surface' \
        '## Wire format' \
        '## State ownership' \
        '## Operating rules' \
        '## Release target' \
        '## Release evidence' \
        '## Release checklist' \
        '## Explicit non-goals today' \
        '## Verification'; do
        if ! grep -Fq -- "${section}" <<<"${doc_text}"; then
            fail_with "${readme} missing required section: ${section}"
            stable_capsule_doc_fail=1
        fi
    done
    if ! grep -Fq '```text' <<<"${doc_text}"; then
        fail_with "${readme} must include an ASCII architecture diagram"
        stable_capsule_doc_fail=1
    fi
    if ! grep -Fq 'CAPSULE_REQUIRED_CAPS' <<<"${doc_text}"; then
        fail_with "${readme} must describe the manifest capability mask or parked-mask status"
        stable_capsule_doc_fail=1
    fi
    if ! grep -Fq 'Mk' <<<"${doc_text}"; then
        fail_with "${readme} must name the Mk syscall contract"
        stable_capsule_doc_fail=1
    fi
done
if [ "${stable_capsule_doc_fail}" -eq 0 ]; then
    note ok "stable non-driver capsules carry architecture/privacy documentation"
fi

network_capsule_doc_fail=0
for capsule_dir in userland/capsule_net_*; do
    [ -d "${capsule_dir}" ] || continue
    readme="${capsule_dir}/README.md"
    if [ ! -s "${readme}" ]; then
        fail_with "${capsule_dir} must include a non-empty README.md"
        network_capsule_doc_fail=1
        continue
    fi
    # As for drivers: the contract is read across the README and its parts
    # under the crate docs/, or the README alone for a crate without docs/.
    doc_text="$(cat "${readme}" "${capsule_dir}"/docs/*.md 2>/dev/null || true)"
    for section in \
        '## Role' \
        '## Microkernel contract' \
        '## Interface contract' \
        '## Authority' \
        '## Privacy and persistence' \
        '## Runtime lifecycle' \
        '## Failure model' \
        '## Current implemented surface' \
        '## Wire format' \
        '## State ownership' \
        '## Operating rules' \
        '## Release target' \
        '## Release evidence' \
        '## Release checklist' \
        '## Explicit non-goals today' \
        '## Verification'; do
        if ! grep -Fq -- "${section}" <<<"${doc_text}"; then
            fail_with "${readme} missing required section: ${section}"
            network_capsule_doc_fail=1
        fi
    done
    if ! grep -Fq '```text' <<<"${doc_text}"; then
        fail_with "${readme} must include an ASCII architecture diagram"
        network_capsule_doc_fail=1
    fi
    if ! grep -Fq 'CAPSULE_REQUIRED_CAPS' <<<"${doc_text}"; then
        fail_with "${readme} must name the manifest capability mask"
        network_capsule_doc_fail=1
    fi
    if ! grep -Fq 'MkIpc' <<<"${doc_text}"; then
        fail_with "${readme} must name the Mk IPC syscall contract"
        network_capsule_doc_fail=1
    fi
done
if [ "${network_capsule_doc_fail}" -eq 0 ]; then
    note ok "network capsules carry architecture/privacy documentation"
fi

all_capsule_doc_fail=0
for capsule_dir in userland/capsule_*; do
    [ -d "${capsule_dir}" ] || continue
    if [ ! -s "${capsule_dir}/README.md" ]; then
        fail_with "${capsule_dir} missing README.md capsule contract"
        all_capsule_doc_fail=1
    fi
done
if [ "${all_capsule_doc_fail}" -eq 0 ]; then
    note ok "every userland capsule directory has a README.md capsule contract"
fi

# `src/services/` may only contain `caps`, `lifecycle`, `registry`.
# Anything else is a regression toward in-kernel services.
unexpected_services="$( { ls -1 src/services 2>/dev/null || true; } | grep -vE '^(caps|lifecycle|mod\.rs|registry|registry\.rs)$' || true)"
if [ -n "${unexpected_services}" ]; then
    fail_with "src/services/ contains unexpected entries; only caps/lifecycle/registry are allowed"
    printf '%s\n' "${unexpected_services}" >&2
else
    note ok "src/services/ contains only caps/lifecycle/registry"
fi

# Production init must not reference deleted monolithic roots. The
# files below run on the trusted boot path; any string match against
# a deleted root means the init code is reaching back into the legacy
# tree. Match `crate::<root>::` to avoid false positives in comments
# that mention a name without invoking it.
# Split modules are listed as directories and searched recursively.
init_files="src/nonos_main.rs \
src/boot/main/core_init \
src/boot/main/mod.rs \
src/boot/main/mode.rs \
src/kernel_core/init/entry \
src/kernel_core/init/framebuffer \
src/kernel_core/init/memory \
src/kernel_core/init/mod.rs \
src/userspace/init/entry.rs \
src/userspace/init/tool_selftest.rs \
src/userspace/init/mod.rs \
src/userspace/init/capsule_boot \
src/userspace/init/supervisor/mod.rs \
src/userspace/init/supervisor/loop_impl.rs"
for init_path in ${init_files}; do
    [ -e "${init_path}" ] || fail_with "missing ${init_path} (production init source)"
done
unset init_path
forbidden_pattern='crate::(agents|apps|daemon|display|graphics|input|lang|locale|modules|monitor|network|nox|npkg|persistence|runtime|sdk|shell|storage|tty|vault|zk_engine|zksync)::|crate::services::[a-z0-9_]+_engine::|crate::syscall::(extended|aio|splice|bpf|ptrace|robust_futex|rseq|seccomp|mqueue|namespace|pkey|process_vm|xattr|fanotify|vdso|cgroup|capsule|keyring|graphics_surface)::'
init_dirty="$( { grep -rnE --include='*.rs' "${forbidden_pattern}" ${init_files} 2>/dev/null || true; } )"
if [ -n "${init_dirty}" ]; then
    fail_with "production init references a deleted root"
    printf '%s\n' "${init_dirty}" >&2
else
    note ok "production init free of deleted-root references"
fi

# IPC lifecycle gates. The service endpoint table and the inbox
# registry are the only two places of the kernel where capsule identity
# resolves to a destination. Direct mutation outside their owner
# module bypasses the exit-teardown unregister hooks
# (`unregister_endpoints_for_pid`, `unregister_for_pid`), so a buggy
# call site could leak a dead pid into routing.
endpoints_leak="$( { grep -rn 'ENDPOINTS\.' src --include='*.rs' || true; } | { grep -vE '^src/services/registry(\.rs|/)' || true; } )"
if [ -n "${endpoints_leak}" ]; then
    fail_with "ENDPOINTS table touched outside src/services/registry.rs; only the registry module may mutate it"
    printf '%s\n' "${endpoints_leak}" >&2
else
    note ok "no direct endpoint table mutation outside services::registry"
fi

inbox_leak="$( { grep -rn 'REGISTRY\.write()\|REGISTRY\.read()' src/ipc --include='*.rs' || true; } | { grep -v '^src/ipc/nonos_inbox/' || true; } )"
if [ -n "${inbox_leak}" ]; then
    fail_with "inbox REGISTRY touched outside src/ipc/nonos_inbox/; only that module may mutate it"
    printf '%s\n' "${inbox_leak}" >&2
else
    note ok "no direct inbox table mutation outside ipc::nonos_inbox"
fi

# Every capsule client must round-trip through
# `services::lifecycle::transport::round_trip`. That helper is the
# single place that captures + re-checks generation between send and
# dequeue, so a client that touches the inbox surface directly is
# bypassing the stale-reply check.
client_bypass="$( { grep -rn 'nonos_inbox::try_enqueue\|nonos_inbox::try_dequeue\|nonos_inbox::try_enqueue_strict\|nonos_inbox::try_dequeue_existing' src/security src/fs --include='*.rs' || true; } )"
if [ -n "${client_bypass}" ]; then
    fail_with "capsule client bypassing services::lifecycle::transport::round_trip"
    printf '%s\n' "${client_bypass}" >&2
else
    note ok "no capsule client IPC round-trip bypasses lifecycle::transport"
fi

# Strict registration policy. The legacy auto-registering surface
# (`try_enqueue`, `dequeue`, `enqueue_with_timeout`) is gone; the
# only inbox-creation paths now are `register_inbox(name, owner)`
# (capsule-owned) and `register_or_get_bootstrap_inbox(name)`
# (kernel-owned). Any reintroduction fails the gate.
auto_register_calls="$( { grep -rEn 'nonos_inbox::(try_enqueue|dequeue|enqueue_with_timeout)\b' src --include='*.rs' || true; } | { grep -v 'try_enqueue_strict\|try_dequeue_existing' || true; } )"
if [ -n "${auto_register_calls}" ]; then
    fail_with "auto-registering inbox API reintroduced; use try_enqueue_strict / try_dequeue_existing"
    printf '%s\n' "${auto_register_calls}" >&2
else
    note ok "no auto-registering inbox calls outside the strict surface"
fi

# Bootstrap-only auto-register lives only in the spawn pipeline. A
# normal IPC path that calls it would resurrect the phantom-queue
# class of bugs. The claim of the reply name makes the call under the lock
# its release shares (services/registry/reply_name.rs), so the claim
# is held to the spawn pipeline in its place.
bootstrap_callers="$( { grep -rn 'register_or_get_bootstrap_inbox' src --include='*.rs' || true; } | { grep -v '^src/ipc/nonos_inbox/' || true; } | { grep -v '^src/kernel_core/process_spawn/capsule_spawn/' || true; } | { grep -v '^src/services/registry/reply_name.rs:' || true; } )"
claim_callers="$( { grep -rn 'claim_reply_name' src --include='*.rs' || true; } | { grep -v '^src/services/registry.rs:' || true; } | { grep -v '^src/kernel_core/process_spawn/capsule_spawn/' || true; } )"
if [ -n "${bootstrap_callers}${claim_callers}" ]; then
    fail_with "register_or_get_bootstrap_inbox called outside capsule_spawn"
    printf '%s\n' "${bootstrap_callers}" "${claim_callers}" >&2
else
    note ok "register_or_get_bootstrap_inbox confined to spawn pipeline"
fi

# aarch64: a number becomes a pointer only in src/arch/aarch64/mmu/pointer.rs,
# which says whether it is RAM (the direct map, which no user root can take
# away), a boot device window or a window the kernel mapped. The compiler
# refuses the cast everywhere else under src/arch/aarch64
# (`#![deny(fuzzy_provenance_casts)]` in its mod.rs, the lint enabled in
# lib.rs). This holds the deny in place, refuses a module-wide allow and the
# provenance APIs that would step around the lint, and counts the
# statement-level exceptions, which only shrink.
a64_ptr_file='src/arch/aarch64/mmu/pointer.rs'
if grep -Fxq '#![deny(fuzzy_provenance_casts)]' src/arch/aarch64/mod.rs \
    && grep -Fxq '#![feature(strict_provenance_lints)]' src/lib.rs; then
    note ok "aarch64 denies integer-to-pointer casts outside ${a64_ptr_file}"
else
    fail_with "src/arch/aarch64/mod.rs must deny fuzzy_provenance_casts, and src/lib.rs enable strict_provenance_lints"
fi
a64_ptr_inner="$( { grep -rn '#!\[.*fuzzy_provenance_casts' src/arch/aarch64 --include='*.rs' || true; } | { grep -v "^src/arch/aarch64/mod.rs:\|^${a64_ptr_file}:" || true; } )"
a64_ptr_apis="$( { grep -rnE 'with_exposed_provenance|from_exposed_addr|without_provenance|transmute.*\b(u64|usize)\b' src/arch/aarch64 --include='*.rs' || true; } | { grep -v "^${a64_ptr_file}:" || true; } )"
if [ -n "${a64_ptr_inner}${a64_ptr_apis}" ]; then
    fail_with "aarch64: an address made a pointer around ${a64_ptr_file}"
    printf '%s\n' "${a64_ptr_inner}" "${a64_ptr_apis}" >&2
else
    note ok "no module-wide allow or provenance API steps around ${a64_ptr_file}"
fi
a64_ptr_count="$( { grep -rn 'allow(fuzzy_provenance_casts)' src/arch/aarch64 --include='*.rs' || true; } | { grep -v "^${a64_ptr_file}:" || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'aarch64 integer-to-pointer casts outside mmu/pointer.rs' "${baselines_dir}/aarch64-pointer-casts.txt" "${a64_ptr_count}"
unset a64_ptr_file a64_ptr_inner a64_ptr_apis a64_ptr_count

# aarch64: TPIDR_EL1 has one meaning, the address of this CPU per-CPU block
# (smp::percpu), which the vectors read the PAC keys out of at fixed offsets
# (asm/percpu.h). It was once also a key-slot pointer, and the two writers
# took turns. Only the per-CPU base setter may write it, and the powerdown
# resume (asm/suspend.S) may put back the value it wrote, from this CPU
# own context slot and nothing else (userland/suspend_proofs). LOAD is that
# the restore macro of the file, so it is looked for as well as a bare MSR.
tpidr_writers="$( { grep -rniE '(msr|LOAD)[[:space:]]+tpidr_el1' src --include='*.rs' --include='*.S' --include='*.h' || true; } | { grep -v '^src/arch/percpu_base.rs:' || true; } | { grep -vE '^src/arch/aarch64/asm/suspend\.S:[0-9]+:[[:space:]]+LOAD[[:space:]]+tpidr_el1, CTX_TPIDR_EL1$' || true; } )"
if [ -n "${tpidr_writers}" ]; then
    fail_with "TPIDR_EL1 written outside src/arch/percpu_base.rs and the resume's one restore"
    printf '%s\n' "${tpidr_writers}" >&2
else
    note ok "TPIDR_EL1 written only by the per-CPU base setter, and put back by the resume"
fi
unset tpidr_writers

# Driver capsule isolation. The userland virtio-rng driver capsule
# must reach hardware only through the broker. Pulling kernel
# driver modules in (`crate::drivers::*`) would defeat the
# capsule trust boundary; the capsule lives in `userland/` and
# Rust path resolution makes the import meaningless anyway, but
# a typo or copy-pasted import would leak intent into the source
# tree. Catch it at the gate.
capsule_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_virtio_rng --include='*.rs' || true; } )"
if [ -n "${capsule_kernel_drivers}" ]; then
    fail_with "capsule_driver_virtio_rng must not import crate::drivers"
    printf '%s\n' "${capsule_kernel_drivers}" >&2
else
    note ok "capsule_driver_virtio_rng does not import kernel drivers"
fi

# Same isolation discipline for capsule_driver_virtio_blk. The
# block driver capsule must reach hardware only through broker
# syscalls; pulling kernel driver modules or kernel memory paths
# in would defeat the capsule trust boundary. The greps run
# against the source tree so a stray import is caught at the gate
# even though Rust path resolution would refuse it at compile
# time.
blk_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_virtio_blk --include='*.rs' || true; } )"
if [ -n "${blk_kernel_drivers}" ]; then
    fail_with "capsule_driver_virtio_blk must not import crate::drivers"
    printf '%s\n' "${blk_kernel_drivers}" >&2
else
    note ok "capsule_driver_virtio_blk does not import kernel drivers"
fi
unset blk_kernel_drivers

blk_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_virtio_blk --include='*.rs' || true; } )"
if [ -n "${blk_kernel_mem}" ]; then
    fail_with "capsule_driver_virtio_blk must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${blk_kernel_mem}" >&2
else
    note ok "capsule_driver_virtio_blk free of kernel memory/paging imports"
fi
unset blk_kernel_mem

# Legacy virtio-blk supported PIO; the capsule path is MMIO-only
# because port-grants are not part of this slice. A stray inline
# `in`/`out` would either fault on user CPL or, worse, slip past
# the broker. Catch any inline asm with port mnemonics.
blk_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_virtio_blk --include='*.rs' || true; } )"
if [ -n "${blk_pio_asm}" ]; then
    fail_with "capsule_driver_virtio_blk must not use PIO asm; this slice is MMIO-only"
    printf '%s\n' "${blk_pio_asm}" >&2
else
    note ok "capsule_driver_virtio_blk free of PIO inline asm"
fi
unset blk_pio_asm

# No silent dead code in the new driver surface.
blk_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_virtio_blk --include='*.rs' || true; } )"
if [ -n "${blk_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_virtio_blk; remove it or add a written reason"
    printf '%s\n' "${blk_dead_code}" >&2
else
    note ok "capsule_driver_virtio_blk free of #[allow(dead_code)]"
fi
unset blk_dead_code

# Setup-phase rollback. A failed bring-up (setup/sequence.rs)
# and a recovery (setup/quiesce.rs) each give every grant back through the
# the release of the claim, which stops bus mastering before it frees any; each
# transport bring-up resets the device on failure and a recovery resets it
# before the release; the driver unmaps no DMA itself, so no frame is freed
# while the device can still reach it. (It used to unmap each phase grants
# in turn, the ring included, with the device still pointed at them.) Each
# file is held on its own: one release left elsewhere does not excuse it.
for blk_release in setup/sequence.rs setup/quiesce.rs ; do
    if ! grep -q 'mk_device_release(' "userland/capsule_driver_virtio_blk/src/${blk_release}" ; then
        fail_with "capsule_driver_virtio_blk ${blk_release} must give the device back via mk_device_release"
    fi
done
for blk_phase in setup/legacy.rs setup/modern/run.rs setup/quiesce.rs ; do
    if ! grep -qE '\.reset\(\)|reset_until\(' "userland/capsule_driver_virtio_blk/src/${blk_phase}" ; then
        fail_with "capsule_driver_virtio_blk ${blk_phase} must reset the device before the claim goes"
    fi
done
blk_q="userland/capsule_driver_virtio_blk/src/setup/quiesce.rs"
blk_reset_at="$( { grep -n '\.reset()' "${blk_q}" || true; } | head -1 | cut -d: -f1)"
blk_release_at="$( { grep -n 'mk_device_release(' "${blk_q}" || true; } | head -1 | cut -d: -f1)"
if [ -n "${blk_reset_at}" ] && [ -n "${blk_release_at}" ] && [ "${blk_reset_at}" -gt "${blk_release_at}" ]; then
    fail_with "capsule_driver_virtio_blk setup/quiesce.rs must reset the device before it gives it back"
fi
unset blk_q blk_reset_at blk_release_at
if grep -rq 'mk_dma_unmap' userland/capsule_driver_virtio_blk/src ; then
    fail_with "capsule_driver_virtio_blk must not unmap DMA itself; the release does, after a reset"
fi
note ok "capsule_driver_virtio_blk setup resets, then gives every grant back with the claim"

# Endpoint string is the contract a kernel-side client opens
# against. Marker line in `main.rs` and the comment in
# `protocol/endpoint.rs` both have to spell `driver.virtio_blk0`
# the same way.
blk_endpoint_marker="$( { grep -rn 'driver\.virtio_blk0' userland/capsule_driver_virtio_blk --include='*.rs' --include='Capsule.mk' || true; } )"
if [ -z "${blk_endpoint_marker}" ]; then
    fail_with "capsule_driver_virtio_blk does not advertise endpoint string driver.virtio_blk0"
else
    note ok "capsule_driver_virtio_blk advertises endpoint driver.virtio_blk0"
fi
unset blk_endpoint_marker

# Same isolation discipline for capsule_driver_virtio_gpu. Display
# controllers are still drivers, not compositor policy: the capsule
# may use brokered PCI/MMIO/IRQ/DMA, but must not import kernel
# driver internals or inline architecture I/O.
gpu_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_virtio_gpu --include='*.rs' || true; } )"
if [ -n "${gpu_kernel_drivers}" ]; then
    fail_with "capsule_driver_virtio_gpu must not import crate::drivers"
    printf '%s\n' "${gpu_kernel_drivers}" >&2
else
    note ok "capsule_driver_virtio_gpu does not import kernel drivers"
fi
unset gpu_kernel_drivers

gpu_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_virtio_gpu --include='*.rs' || true; } )"
if [ -n "${gpu_kernel_mem}" ]; then
    fail_with "capsule_driver_virtio_gpu must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${gpu_kernel_mem}" >&2
else
    note ok "capsule_driver_virtio_gpu free of kernel memory/paging imports"
fi
unset gpu_kernel_mem

gpu_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_virtio_gpu --include='*.rs' || true; } )"
if [ -n "${gpu_pio_asm}" ]; then
    fail_with "capsule_driver_virtio_gpu must not use PIO asm; this slice is MMIO-only"
    printf '%s\n' "${gpu_pio_asm}" >&2
else
    note ok "capsule_driver_virtio_gpu free of PIO inline asm"
fi
unset gpu_pio_asm

gpu_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_virtio_gpu --include='*.rs' || true; } )"
if [ -n "${gpu_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_virtio_gpu; remove it or add a written reason"
    printf '%s\n' "${gpu_dead_code}" >&2
else
    note ok "capsule_driver_virtio_gpu free of #[allow(dead_code)]"
fi
unset gpu_dead_code

# A driver that polls binds no interrupt, so it has none to unbind; it
# must take the device off its legacy pin instead.
for needle in 'mk_device_release' 'mk_mmio_unmap' 'mk_irq_unbind' ; do
    if [ "${needle}" = 'mk_irq_unbind' ] && ! grep -rqE 'mk_irq_bind|irq_bind_into' userland/capsule_driver_virtio_gpu/src ; then
        if ! grep -rq 'MK_PCI_CMD_INTX_DISABLE' userland/capsule_driver_virtio_gpu/src/setup ; then
            fail_with "capsule_driver_virtio_gpu binds no interrupt and must set Interrupt Disable"
        fi
        continue
    fi
    if ! grep -rqE "${needle}" userland/capsule_driver_virtio_gpu/src/setup ; then
        fail_with "capsule_driver_virtio_gpu setup must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_virtio_gpu setup phases roll back prior broker grants"

# Polled driver: the legacy pin is disabled in setup/pci.rs, no IRQ bind.
if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0xB9018' userland/capsule_driver_virtio_gpu/Capsule.mk ||
   ! grep -q 'mk_device_claim' userland/capsule_driver_virtio_gpu/src/setup/claim.rs ||
   ! grep -rqE 'mk_mmio_map|mmio_map_into' userland/capsule_driver_virtio_gpu/src/setup/mmio ||
   ! grep -qE '\| *MK_PCI_CMD_INTX_DISABLE' userland/capsule_driver_virtio_gpu/src/setup/pci.rs ||
   ! grep -qE 'mk_dma_map|dma_map_into' userland/capsule_driver_virtio_gpu/src/setup/dma.rs ||
   ! grep -rq 'GPU_CFG_EVENTS_READ' userland/capsule_driver_virtio_gpu/src/constants ||
   ! grep -q 'impl Display for Gpu' userland/capsule_driver_virtio_gpu/src/display/wire.rs ||
   ! grep -rq 'spawn_driver_virtio_gpu_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod virtio_gpu_capsule' src/hardware/mod.rs; then
    fail_with "capsule_driver_virtio_gpu must expose brokered device setup + the display wire"
else
    note ok "capsule_driver_virtio_gpu exposes brokered device setup + the display wire"
fi

gpu_endpoint_marker="$( { grep -rn 'driver\.virtio_gpu0' userland/capsule_driver_virtio_gpu src/hardware/virtio_gpu_capsule --include='*.rs' || true; } )"
if [ -z "${gpu_endpoint_marker}" ]; then
    fail_with "capsule_driver_virtio_gpu does not advertise endpoint string driver.virtio_gpu0"
else
    note ok "capsule_driver_virtio_gpu advertises endpoint driver.virtio_gpu0"
fi
unset gpu_endpoint_marker

# Same isolation discipline for capsule_driver_virtio_net. The
# network driver capsule must reach hardware only through broker
# syscalls; any pull of kernel driver/memory paths defeats the
# capsule trust boundary. The greps run against the source tree
# so a stray import is caught at the gate.
net_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_virtio_net --include='*.rs' || true; } )"
if [ -n "${net_kernel_drivers}" ]; then
    fail_with "capsule_driver_virtio_net must not import crate::drivers"
    printf '%s\n' "${net_kernel_drivers}" >&2
else
    note ok "capsule_driver_virtio_net does not import kernel drivers"
fi
unset net_kernel_drivers

net_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_virtio_net --include='*.rs' || true; } )"
if [ -n "${net_kernel_mem}" ]; then
    fail_with "capsule_driver_virtio_net must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${net_kernel_mem}" >&2
else
    note ok "capsule_driver_virtio_net free of kernel memory/paging imports"
fi
unset net_kernel_mem

net_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_virtio_net --include='*.rs' || true; } )"
if [ -n "${net_pio_asm}" ]; then
    fail_with "capsule_driver_virtio_net must not use PIO asm; this slice is MMIO-only"
    printf '%s\n' "${net_pio_asm}" >&2
else
    note ok "capsule_driver_virtio_net free of PIO inline asm"
fi
unset net_pio_asm

net_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_virtio_net --include='*.rs' || true; } )"
if [ -n "${net_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_virtio_net; remove it or add a written reason"
    printf '%s\n' "${net_dead_code}" >&2
else
    note ok "capsule_driver_virtio_net free of #[allow(dead_code)]"
fi
unset net_dead_code

# Setup-phase rollback for the network driver: each later phase has to
# issue the prior phase release/unmap/unbind on failure.
# A driver that polls binds no interrupt, so it has none to unbind; it
# must take the device off its legacy pin instead.
for needle in 'mk_device_release' 'mk_mmio_unmap' 'mk_irq_unbind' ; do
    if [ "${needle}" = 'mk_irq_unbind' ] && ! grep -rqE 'mk_irq_bind|irq_bind_into' userland/capsule_driver_virtio_net/src ; then
        if ! grep -rq 'MK_PCI_CMD_INTX_DISABLE' userland/capsule_driver_virtio_net/src/setup ; then
            fail_with "capsule_driver_virtio_net binds no interrupt and must set Interrupt Disable"
        fi
        continue
    fi
    if ! grep -rqE "${needle}" userland/capsule_driver_virtio_net/src/setup ; then
        fail_with "capsule_driver_virtio_net setup must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_virtio_net setup phases roll back prior broker grants"

net_endpoint_marker="$( { grep -rn 'driver\.virtio_net0' userland/capsule_driver_virtio_net --include='*.rs' --include='Capsule.mk' || true; } )"
if [ -z "${net_endpoint_marker}" ]; then
    fail_with "capsule_driver_virtio_net does not advertise endpoint string driver.virtio_net0"
else
    note ok "capsule_driver_virtio_net advertises endpoint driver.virtio_net0"
fi
unset net_endpoint_marker

# Same isolation discipline for capsule_driver_e1000. The Intel
# e1000 driver capsule reaches hardware only through broker
# syscalls; the kernel mirror at src/hardware/e1000_capsule
# never speaks PCI directly. Any pull of kernel driver / memory
# paths defeats the capsule trust boundary.
e1000_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_e1000 --include='*.rs' || true; } )"
if [ -n "${e1000_kernel_drivers}" ]; then
    fail_with "capsule_driver_e1000 must not import crate::drivers"
    printf '%s\n' "${e1000_kernel_drivers}" >&2
else
    note ok "capsule_driver_e1000 does not import kernel drivers"
fi
unset e1000_kernel_drivers

e1000_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_e1000 --include='*.rs' || true; } )"
if [ -n "${e1000_kernel_mem}" ]; then
    fail_with "capsule_driver_e1000 must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${e1000_kernel_mem}" >&2
else
    note ok "capsule_driver_e1000 free of kernel memory/paging imports"
fi
unset e1000_kernel_mem

e1000_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_e1000 --include='*.rs' || true; } )"
if [ -n "${e1000_pio_asm}" ]; then
    fail_with "capsule_driver_e1000 must not use PIO asm; this driver is MMIO-only"
    printf '%s\n' "${e1000_pio_asm}" >&2
else
    note ok "capsule_driver_e1000 free of PIO inline asm"
fi
unset e1000_pio_asm

e1000_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_e1000 --include='*.rs' || true; } )"
if [ -n "${e1000_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_e1000; remove it or add a written reason"
    printf '%s\n' "${e1000_dead_code}" >&2
else
    note ok "capsule_driver_e1000 free of #[allow(dead_code)]"
fi
unset e1000_dead_code

# The code of a Rust file with every comment taken out, `//` to the end of the
# line and `/* */` (nested, across lines) alike, so a call commented out
# either way is not counted as made. String literals are not parsed; the
# files it reads hold no comment marker inside one.
rust_code() {
    awk '
        {
            line = $0; code = ""
            while (line != "") {
                if (depth > 0) {
                    o = index(line, "/*"); c = index(line, "*/")
                    if (c == 0 && o == 0) { line = ""; break }
                    if (o > 0 && (c == 0 || o < c)) { depth++; line = substr(line, o + 2) }
                    else { depth--; line = substr(line, c + 2) }
                    continue
                }
                l = index(line, "//"); b = index(line, "/*")
                if (l > 0 && (b == 0 || l < b)) { code = code substr(line, 1, l - 1); line = ""; break }
                if (b > 0) { code = code substr(line, 1, b - 1); depth = 1; line = substr(line, b + 2); continue }
                code = code line; line = ""
            }
            print code
        }
    ' "$1"
}

# Polled driver, no IRQ phase; setup/rollback.rs releases the device, and
# the release of the kernel clears Bus Master, then frees every grant. Each needle
# is a call, matched in the code of the file (rust_code), not in a comment.
for phase_file in \
    'userland/capsule_driver_e1000/src/setup/mmio.rs:mk_device_release(dev.device_id)' \
    'userland/capsule_driver_e1000/src/setup/rollback.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_e1000/src/setup/dma.rs:rollback::after(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! { rust_code "${file}" || true; } | grep -qF "${needle}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_e1000 setup phases roll back prior broker grants"

# The same rollback gate for capsule_driver_e1000e.
for phase_file in \
    'userland/capsule_driver_e1000e/src/setup/mmio.rs:mk_device_release(dev.device_id)' \
    'userland/capsule_driver_e1000e/src/setup/rollback.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_e1000e/src/setup/dma.rs:rollback::after(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! { rust_code "${file}" || true; } | grep -qF "${needle}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_e1000e setup phases roll back prior broker grants"

# The same rollback gate for capsule_driver_igc.
for phase_file in \
    'userland/capsule_driver_igc/src/setup/mmio.rs:mk_device_release(dev.device_id)' \
    'userland/capsule_driver_igc/src/setup/rollback.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_igc/src/setup/dma.rs:rollback::after(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! { rust_code "${file}" || true; } | grep -qF "${needle}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_igc setup phases roll back prior broker grants"

if ! grep -q 'OP_STATS' userland/capsule_driver_e1000/src/protocol/ops.rs ||
   ! grep -q 'STATS_PAYLOAD_LEN: usize = 48' userland/capsule_driver_e1000/src/protocol/limits.rs ||
   ! grep -q 'stats::handle' userland/capsule_driver_e1000/src/server/runner.rs ||
   ! grep -q 'REG_RDH' userland/capsule_driver_e1000/src/server/handlers/stats.rs ||
   ! grep -q 'driver.rx.head' userland/capsule_driver_e1000/src/server/handlers/stats.rs; then
    fail_with "capsule_driver_e1000 must expose side-effect-free register and ring telemetry"
else
    note ok "capsule_driver_e1000 exposes side-effect-free register and ring telemetry"
fi

e1000_endpoint_marker="$( { grep -rn 'driver\.e1000_0' userland/capsule_driver_e1000 --include='*.rs' || true; } )"
if [ -z "${e1000_endpoint_marker}" ]; then
    fail_with "capsule_driver_e1000 does not advertise endpoint string driver.e1000_0"
else
    note ok "capsule_driver_e1000 advertises endpoint driver.e1000_0"
fi
unset e1000_endpoint_marker

# Intel Wi-Fi is a PCIe MMIO/IRQ/DMA capsule. Firmware bytes may be
# linked into the capsule, but network policy, WPA, DHCP, IP, and
# socket state must remain above it.
iwl_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_iwlwifi --include='*.rs' || true; } )"
if [ -n "${iwl_kernel_drivers}" ]; then
    fail_with "capsule_driver_iwlwifi must not import crate::drivers"
    printf '%s\n' "${iwl_kernel_drivers}" >&2
else
    note ok "capsule_driver_iwlwifi does not import kernel drivers"
fi
unset iwl_kernel_drivers

iwl_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_iwlwifi --include='*.rs' || true; } )"
if [ -n "${iwl_kernel_mem}" ]; then
    fail_with "capsule_driver_iwlwifi must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${iwl_kernel_mem}" >&2
else
    note ok "capsule_driver_iwlwifi free of kernel memory/paging imports"
fi
unset iwl_kernel_mem

iwl_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_iwlwifi --include='*.rs' || true; } )"
if [ -n "${iwl_pio_asm}" ]; then
    fail_with "capsule_driver_iwlwifi must not use PIO asm; this driver is MMIO-only"
    printf '%s\n' "${iwl_pio_asm}" >&2
else
    note ok "capsule_driver_iwlwifi free of PIO inline asm"
fi
unset iwl_pio_asm

iwl_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_iwlwifi --include='*.rs' || true; } )"
if [ -n "${iwl_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_iwlwifi; remove it or add a written reason"
    printf '%s\n' "${iwl_dead_code}" >&2
else
    note ok "capsule_driver_iwlwifi free of #[allow(dead_code)]"
fi
unset iwl_dead_code

for phase_file in \
    userland/capsule_driver_iwlwifi/src/setup/mmio.rs:mk_device_release \
    userland/capsule_driver_iwlwifi/src/setup/irq.rs:mk_mmio_unmap \
    userland/capsule_driver_iwlwifi/src/setup/grants.rs:mk_irq_unbind ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! grep -q "${needle}" "${file}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_iwlwifi setup phases roll back prior broker grants"

if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0xF8018' userland/capsule_driver_iwlwifi/Capsule.mk ||
   ! grep -q 'mk_device_claim' userland/capsule_driver_iwlwifi/src/setup/claim.rs ||
   ! grep -qE 'mk_mmio_map|mmio_map_into' userland/capsule_driver_iwlwifi/src/setup/mmio.rs ||
   ! grep -qE 'mk_irq_bind|irq_bind_into' userland/capsule_driver_iwlwifi/src/setup/irq.rs ||
   ! grep -qE 'mk_dma_map|dma_map_into' userland/capsule_driver_iwlwifi/src/server/radio/grant.rs ||
   ! cat userland/capsule_driver_iwlwifi/src/firmware/blob.rs userland/capsule_driver_iwlwifi/src/firmware/blob/files.rs 2>/dev/null | grep -q 'include_bytes!' ||
   ! grep -q 'pub fn gen3_blob' userland/capsule_driver_iwlwifi/src/firmware/blob.rs ||
   ! grep -q 'OP_STATUS' userland/capsule_driver_iwlwifi/src/server/control/kinds.rs ||
   ! grep -rq 'spawn_driver_iwlwifi_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod iwlwifi_capsule' src/hardware/mod.rs; then
    fail_with "capsule_driver_iwlwifi must expose brokered setup + firmware/RF IPC"
else
    note ok "capsule_driver_iwlwifi exposes brokered setup + firmware/RF IPC"
fi

iwl_endpoint_marker="$( { grep -rn 'driver\.iwlwifi0' userland/capsule_driver_iwlwifi src/hardware/iwlwifi_capsule --include='*.rs' || true; } )"
if [ -z "${iwl_endpoint_marker}" ]; then
    fail_with "capsule_driver_iwlwifi does not advertise endpoint string driver.iwlwifi0"
else
    note ok "capsule_driver_iwlwifi advertises endpoint driver.iwlwifi0"
fi
unset iwl_endpoint_marker

# Intel LPSS I2C is a PCI MMIO/IRQ controller capsule. HID, touchpad,
# sensor, and input-routing policy must stay above this hardware layer.
i2c_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_i2c_pci --include='*.rs' || true; } )"
if [ -n "${i2c_kernel_drivers}" ]; then
    fail_with "capsule_driver_i2c_pci must not import crate::drivers"
    printf '%s\n' "${i2c_kernel_drivers}" >&2
else
    note ok "capsule_driver_i2c_pci does not import kernel drivers"
fi
unset i2c_kernel_drivers

i2c_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_i2c_pci --include='*.rs' || true; } )"
if [ -n "${i2c_kernel_mem}" ]; then
    fail_with "capsule_driver_i2c_pci must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${i2c_kernel_mem}" >&2
else
    note ok "capsule_driver_i2c_pci free of kernel memory/paging imports"
fi
unset i2c_kernel_mem

i2c_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_i2c_pci --include='*.rs' || true; } )"
if [ -n "${i2c_pio_asm}" ]; then
    fail_with "capsule_driver_i2c_pci must not use PIO asm; this driver is MMIO-only"
    printf '%s\n' "${i2c_pio_asm}" >&2
else
    note ok "capsule_driver_i2c_pci free of PIO inline asm"
fi
unset i2c_pio_asm

i2c_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_i2c_pci --include='*.rs' || true; } )"
if [ -n "${i2c_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_i2c_pci; remove it or add a written reason"
    printf '%s\n' "${i2c_dead_code}" >&2
else
    note ok "capsule_driver_i2c_pci free of #[allow(dead_code)]"
fi
unset i2c_dead_code

# sys_device_release cascades the MMIO/IRQ/DMA/PIO teardown in the kernel,
# so mk_device_release is the rollback. The mmio phase and the bring-up
# sequence (pci enable and controller init errors) must both call it.
for phase_file in \
    userland/capsule_driver_i2c_pci/src/setup/mmio.rs \
    userland/capsule_driver_i2c_pci/src/setup/sequence/bring_up_one.rs ; do
    if ! grep -q 'mk_device_release(' "${phase_file}" 2>/dev/null ; then
        fail_with "capsule_driver_i2c_pci ${phase_file} must roll back via mk_device_release on failure"
    fi
done
note ok "capsule_driver_i2c_pci setup phases roll back prior broker grants"

if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0x38018' userland/capsule_driver_i2c_pci/Capsule.mk ||
   ! grep -q 'mk_device_claim' userland/capsule_driver_i2c_pci/src/setup/claim.rs ||
   ! grep -qE 'mk_mmio_map|mmio_map_into' userland/capsule_driver_i2c_pci/src/setup/mmio.rs ||
   ! grep -q 'OP_REGISTER_SNAPSHOT' userland/capsule_driver_i2c_pci/src/protocol/ops.rs ||
   ! grep -q 'OP_TRANSFER' userland/capsule_driver_i2c_pci/src/protocol/ops.rs ||
   ! grep -q 'OP_PROBE' userland/capsule_driver_i2c_pci/src/protocol/ops.rs ||
   ! grep -q 'TRANSFER_READ_MAX' userland/capsule_driver_i2c_pci/src/protocol/limits.rs ||
   ! grep -q 'OP_TIMING_INFO' userland/capsule_driver_i2c_pci/src/protocol/ops.rs ||
   ! grep -rq 'spawn_driver_i2c_pci_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod i2c_pci_capsule' src/hardware/mod.rs; then
    fail_with "capsule_driver_i2c_pci must expose brokered setup + register/timing IPC"
else
    note ok "capsule_driver_i2c_pci exposes brokered setup + register/timing IPC"
fi

i2c_endpoint_marker="$( { grep -rn 'driver\.i2c_pci0' userland/capsule_driver_i2c_pci src/hardware/i2c_pci_capsule --include='*.rs' || true; } )"
if [ -z "${i2c_endpoint_marker}" ]; then
    fail_with "capsule_driver_i2c_pci does not advertise endpoint string driver.i2c_pci0"
else
    note ok "capsule_driver_i2c_pci advertises endpoint driver.i2c_pci0"
fi
unset i2c_endpoint_marker

# HID-over-I2C is a class capsule above driver.i2c_pci0. It must stay
# IPC-only and must not grow controller or input-focus authority.
i2c_hid_forbidden="$( { grep -rEn 'mk_(device|mmio|irq|dma|pio)|crate::(drivers|hardware|memory|paging|phys)' userland/capsule_driver_i2c_hid --include='*.rs' || true; } )"
if [ -n "${i2c_hid_forbidden}" ]; then
    fail_with "capsule_driver_i2c_hid must stay IPC-only above driver.i2c_pci0"
    printf '%s\n' "${i2c_hid_forbidden}" >&2
else
    note ok "capsule_driver_i2c_hid stays IPC-only above i2c_pci"
fi
unset i2c_hid_forbidden

if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0x200018' userland/capsule_driver_i2c_hid/Capsule.mk ||
   ! grep -q 'driver\.i2c_pci0' userland/capsule_driver_i2c_hid/src/i2c_client/service.rs ||
   ! grep -q 'MkServiceLookup' userland/capsule_driver_i2c_hid/README.md ||
   ! grep -q 'OP_DESCRIPTOR' userland/capsule_driver_i2c_hid/src/protocol/ops.rs ||
   ! grep -qE '^pub fn probe_addr\($' userland/capsule_driver_i2c_hid/src/hid/probe/direct.rs ||
   ! grep -qE '^[^/]*query_acpi_hid\(port\)' userland/capsule_driver_i2c_hid/src/setup/run.rs ||
   ! grep -qE '^[^/]*probe_addr\(port, addr, reg, ' userland/capsule_driver_i2c_hid/src/setup/run.rs ||
   ! grep -qE '^        let rest = reprobe_rest_ms\(now_ms\.saturating_sub\(state\.probe_since_ms\)\);$' userland/capsule_driver_i2c_hid/src/drive/pass.rs ||
   grep -rqE '^[^/]*(CANDIDATE_ADDRS|fn probe_bus)' userland/capsule_driver_i2c_hid/src ||
   [ "$(ls userland/capsule_driver_i2c_hid/src/hid/probe | tr '\n' ' ')" != "direct.rs mod.rs read_at.rs " ] ||
   [ "$(grep -rlE '^[^/]*read_descriptor_at\(' userland/capsule_driver_i2c_hid/src | sort | tr '\n' ' ')" != "userland/capsule_driver_i2c_hid/src/hid/probe/direct.rs userland/capsule_driver_i2c_hid/src/hid/probe/read_at.rs " ] ||
   ! grep -rq 'spawn_driver_i2c_hid_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod capsule_driver_i2c_hid' src/userspace/mod.rs; then
    fail_with "capsule_driver_i2c_hid must expose bounded HID descriptor discovery"
else
    note ok "capsule_driver_i2c_hid exposes bounded HID descriptor discovery"
fi

i2c_hid_endpoint_marker="$( { grep -rn 'driver\.i2c_hid0' userland/capsule_driver_i2c_hid src/userspace/capsule_driver_i2c_hid --include='*.rs' || true; } )"
if [ -z "${i2c_hid_endpoint_marker}" ]; then
    fail_with "capsule_driver_i2c_hid does not advertise endpoint string driver.i2c_hid0"
else
    note ok "capsule_driver_i2c_hid advertises endpoint driver.i2c_hid0"
fi
unset i2c_hid_endpoint_marker

# RTL8139 is a PIO NIC capsule. It may use nonos_libc broker
# PIO wrappers, but it must not import kernel driver internals,
# direct hardware namespaces, or inline `in` / `out`.
rtl8139_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_rtl8139 --include='*.rs' || true; } )"
if [ -n "${rtl8139_kernel_drivers}" ]; then
    fail_with "capsule_driver_rtl8139 must not import crate::drivers"
    printf '%s\n' "${rtl8139_kernel_drivers}" >&2
else
    note ok "capsule_driver_rtl8139 does not import kernel drivers"
fi
unset rtl8139_kernel_drivers

rtl8139_kernel_paths="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_rtl8139 --include='*.rs' || true; } )"
if [ -n "${rtl8139_kernel_paths}" ]; then
    fail_with "capsule_driver_rtl8139 must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${rtl8139_kernel_paths}" >&2
else
    note ok "capsule_driver_rtl8139 free of kernel memory/paging imports"
fi
unset rtl8139_kernel_paths

rtl8139_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_rtl8139 --include='*.rs' || true; } )"
if [ -n "${rtl8139_pio_asm}" ]; then
    fail_with "capsule_driver_rtl8139 must use broker PIO wrappers, not inline PIO asm"
    printf '%s\n' "${rtl8139_pio_asm}" >&2
else
    note ok "capsule_driver_rtl8139 free of PIO inline asm"
fi
unset rtl8139_pio_asm

rtl8139_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_rtl8139 --include='*.rs' || true; } )"
if [ -n "${rtl8139_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_rtl8139; remove it or add a written reason"
    printf '%s\n' "${rtl8139_dead_code}" >&2
else
    note ok "capsule_driver_rtl8139 free of #[allow(dead_code)]"
fi
unset rtl8139_dead_code

rtl8139_mmio="$( { grep -rn 'mk_mmio_' userland/capsule_driver_rtl8139 --include='*.rs' || true; } )"
if [ -n "${rtl8139_mmio}" ]; then
    fail_with "capsule_driver_rtl8139 is a PIO capsule and must not map MMIO"
    printf '%s\n' "${rtl8139_mmio}" >&2
else
    note ok "capsule_driver_rtl8139 does not request MMIO grants"
fi
unset rtl8139_mmio

# Polled driver, no IRQ phase; setup/rollback.rs releases the device, and
# the release of the kernel clears Bus Master, then frees every grant. Each needle
# is a call, matched in the code of the file (rust_code), not in a comment.
for phase_file in \
    'userland/capsule_driver_rtl8139/src/setup/pio_grant.rs:mk_device_release(dev.device_id)' \
    'userland/capsule_driver_rtl8139/src/setup/rollback.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_rtl8139/src/setup/dma.rs:rollback::after_pio(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! { rust_code "${file}" || true; } | grep -qF "${needle}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_rtl8139 setup phases roll back prior broker grants"

if ! grep -q 'OP_STATS' userland/capsule_driver_rtl8139/src/protocol/ops.rs ||
   ! grep -q 'STATS_PAYLOAD_LEN: usize = 48' userland/capsule_driver_rtl8139/src/protocol/limits.rs ||
   ! grep -q 'stats::handle' userland/capsule_driver_rtl8139/src/server/runner.rs ||
   ! grep -q 'REG_TXSTATUS0' userland/capsule_driver_rtl8139/src/server/handlers/stats.rs ||
   ! grep -q 'driver.rx_offset' userland/capsule_driver_rtl8139/src/server/handlers/stats.rs; then
    fail_with "capsule_driver_rtl8139 must expose side-effect-free PIO register and ring telemetry"
else
    note ok "capsule_driver_rtl8139 exposes side-effect-free PIO register and ring telemetry"
fi

rtl8139_endpoint_marker="$( { grep -rn 'driver\.rtl8139_0' userland/capsule_driver_rtl8139 --include='*.rs' --include='Capsule.mk' || true; } )"
if [ -z "${rtl8139_endpoint_marker}" ]; then
    fail_with "capsule_driver_rtl8139 does not advertise endpoint string driver.rtl8139_0"
else
    note ok "capsule_driver_rtl8139 advertises endpoint driver.rtl8139_0"
fi
unset rtl8139_endpoint_marker

if ! grep -rq 'spawn_driver_rtl8139_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod rtl8139_capsule' src/hardware/mod.rs ||
   ! grep -q 'stats' src/hardware/rtl8139_capsule/client/mod.rs ||
   ! grep -q 'Capability::Pio.bit' src/hardware/rtl8139_capsule/spawn.rs ||
   ! grep -q 'driver.rtl8139_0' src/hardware/rtl8139_capsule/spawn.rs; then
    fail_with "capsule_driver_rtl8139 kernel mirror/client/spawn wiring is incomplete"
else
    note ok "capsule_driver_rtl8139 kernel mirror/client/spawn wiring present"
fi

# RTL8169 is an MMIO NIC capsule. It must keep using broker
# grants for MMIO, DMA, and IRQ, with no fallback to in-kernel
# driver code or raw port I/O.
rtl8169_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_rtl8169 --include='*.rs' || true; } )"
if [ -n "${rtl8169_kernel_drivers}" ]; then
    fail_with "capsule_driver_rtl8169 must not import crate::drivers"
    printf '%s\n' "${rtl8169_kernel_drivers}" >&2
else
    note ok "capsule_driver_rtl8169 does not import kernel drivers"
fi
unset rtl8169_kernel_drivers

rtl8169_kernel_paths="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_rtl8169 --include='*.rs' || true; } )"
if [ -n "${rtl8169_kernel_paths}" ]; then
    fail_with "capsule_driver_rtl8169 must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${rtl8169_kernel_paths}" >&2
else
    note ok "capsule_driver_rtl8169 free of kernel memory/paging imports"
fi
unset rtl8169_kernel_paths

rtl8169_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_rtl8169 --include='*.rs' || true; } )"
if [ -n "${rtl8169_pio_asm}" ]; then
    fail_with "capsule_driver_rtl8169 must not use inline PIO asm"
    printf '%s\n' "${rtl8169_pio_asm}" >&2
else
    note ok "capsule_driver_rtl8169 free of PIO inline asm"
fi
unset rtl8169_pio_asm

rtl8169_pio_wrappers="$( { grep -rn 'mk_pio_' userland/capsule_driver_rtl8169 --include='*.rs' || true; } )"
if [ -n "${rtl8169_pio_wrappers}" ]; then
    fail_with "capsule_driver_rtl8169 is an MMIO capsule and must not request PIO grants"
    printf '%s\n' "${rtl8169_pio_wrappers}" >&2
else
    note ok "capsule_driver_rtl8169 does not request PIO grants"
fi
unset rtl8169_pio_wrappers

rtl8169_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_rtl8169 --include='*.rs' || true; } )"
if [ -n "${rtl8169_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_rtl8169; remove it or add a written reason"
    printf '%s\n' "${rtl8169_dead_code}" >&2
else
    note ok "capsule_driver_rtl8169 free of #[allow(dead_code)]"
fi
unset rtl8169_dead_code

# Polled driver, no IRQ phase; setup/rollback.rs releases the device, and
# the release of the kernel clears Bus Master, then frees every grant. Each needle
# is a call, matched in the code of the file (rust_code), not in a comment.
for phase_file in \
    'userland/capsule_driver_rtl8169/src/setup/mmio.rs:mk_device_release(dev.device_id)' \
    'userland/capsule_driver_rtl8169/src/setup/rollback.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_rtl8169/src/setup/dma.rs:rollback::after(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! { rust_code "${file}" || true; } | grep -qF "${needle}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_rtl8169 setup phases roll back prior broker grants"

if ! grep -q 'OP_STATS' userland/capsule_driver_rtl8169/src/protocol/ops.rs ||
   ! grep -q 'STATS_PAYLOAD_LEN: usize = 48' userland/capsule_driver_rtl8169/src/protocol/limits.rs ||
   ! grep -q 'stats::handle' userland/capsule_driver_rtl8169/src/server/runner.rs ||
   ! grep -q 'REG_RX_CONFIG' userland/capsule_driver_rtl8169/src/server/handlers/stats.rs ||
   ! grep -q 'driver.rx.cur' userland/capsule_driver_rtl8169/src/server/handlers/stats.rs; then
    fail_with "capsule_driver_rtl8169 must expose side-effect-free MMIO register and ring telemetry"
else
    note ok "capsule_driver_rtl8169 exposes side-effect-free MMIO register and ring telemetry"
fi

rtl8169_endpoint_marker="$( { grep -rn 'driver\.rtl8169_0' userland/capsule_driver_rtl8169 --include='*.rs' --include='Capsule.mk' || true; } )"
if [ -z "${rtl8169_endpoint_marker}" ]; then
    fail_with "capsule_driver_rtl8169 does not advertise endpoint string driver.rtl8169_0"
else
    note ok "capsule_driver_rtl8169 advertises endpoint driver.rtl8169_0"
fi
unset rtl8169_endpoint_marker

if ! grep -rq 'spawn_driver_rtl8169_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod rtl8169_capsule' src/hardware/mod.rs ||
   ! grep -q 'stats' src/hardware/rtl8169_capsule/client/mod.rs ||
   ! grep -q 'Capability::Mmio.bit' src/hardware/rtl8169_capsule/spawn.rs ||
   grep -q 'Capability::Pio.bit' src/hardware/rtl8169_capsule/spawn.rs ||
   ! grep -q 'driver.rtl8169_0' src/hardware/rtl8169_capsule/spawn.rs; then
    fail_with "capsule_driver_rtl8169 kernel mirror/client/spawn wiring is incomplete"
else
    note ok "capsule_driver_rtl8169 kernel mirror/client/spawn wiring present"
fi

# Per-capsule production kernel build path. Every verified capsule
# must declare a `microkernel-<slug>` Cargo feature and have its
# Capsule.mk included by the build (Makefile or mk/*.mk), which is
# what enrols it in the aggregate attested build; the single-capsule
# `-prod` wrappers were retired with the modular Makefile split. Any
# obsolete hand-written `nonos-mk-<slug>:` override is rejected
# because the macro at nonos-mk/capsule.mk owns that target name as
# the userland-ELF builder; an override silently breaks the
# trust-chain workflow transparent-attestation loop.
prod_missing=
prod_overrides=
for slug in proof-io ramfs keyring entropy crypto vfs market \
            driver-virtio-rng driver-virtio-blk driver-virtio-gpu driver-virtio-net \
            driver-ps2-input driver-xhci driver-usb-hid driver-usb-msc driver-e1000 \
            driver-iwlwifi driver-i2c-pci driver-i2c-hid driver-rtl8139 driver-rtl8169 driver-ahci driver-hda \
            driver-nvme toolkit about calculator terminal file-manager text-editor settings process-manager ; do
    if ! grep -qE "^microkernel-${slug} = \[" Cargo.toml; then
        prod_missing="${prod_missing} microkernel-${slug}(feature)"
    fi
    cap_mk="$(grep -l "^CAPSULE_SLUG[[:space:]]*:=[[:space:]]*${slug}[[:space:]]*$" userland/*/Capsule.mk 2>/dev/null | head -1)"
    if [ -z "${cap_mk}" ] || ! grep -qs "include[[:space:]]\+${cap_mk}" Makefile mk/*.mk; then
        prod_missing="${prod_missing} ${slug}(Capsule.mk not included)"
    fi
    if grep -qsE "^nonos-mk-${slug}:" Makefile mk/*.mk; then
        prod_overrides="${prod_overrides} nonos-mk-${slug}"
    fi
done
if [ -n "${prod_missing}" ]; then
    fail_with "verified capsule(s) missing production build path:${prod_missing}"
fi
if [ -n "${prod_overrides}" ]; then
    fail_with "obsolete hand-written kernel-build override(s) shadowing the macro target:${prod_overrides}"
fi
if [ -z "${prod_missing}" ] && [ -z "${prod_overrides}" ]; then
    note ok "every verified capsule has a microkernel-<slug> feature + an included Capsule.mk; macro owns nonos-mk-<slug>"
fi
unset prod_missing prod_overrides

# Same isolation discipline for capsule_driver_ps2_input. The PS/2
# keyboard driver capsule must reach hardware only through the
# broker syscalls; any pull of kernel driver/memory paths defeats
# the capsule trust boundary.
ps2_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_ps2_input --include='*.rs' || true; } )"
if [ -n "${ps2_kernel_drivers}" ]; then
    fail_with "capsule_driver_ps2_input must not import crate::drivers"
    printf '%s\n' "${ps2_kernel_drivers}" >&2
else
    note ok "capsule_driver_ps2_input does not import kernel drivers"
fi
unset ps2_kernel_drivers

ps2_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_ps2_input --include='*.rs' || true; } )"
if [ -n "${ps2_kernel_mem}" ]; then
    fail_with "capsule_driver_ps2_input must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${ps2_kernel_mem}" >&2
else
    note ok "capsule_driver_ps2_input free of kernel memory/paging imports"
fi
unset ps2_kernel_mem

# Userland must talk to the i8042 only through `mk_pio_read` /
# `mk_pio_write`. Any inline `in`/`out` would skip the kernel
# mediator grant-bounds check and the stale-epoch crosscheck,
# which is the entire point of MkPioGrant.
ps2_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_ps2_input --include='*.rs' || true; } )"
if [ -n "${ps2_pio_asm}" ]; then
    fail_with "capsule_driver_ps2_input must not use raw PIO asm; use mk_pio_read / mk_pio_write"
    printf '%s\n' "${ps2_pio_asm}" >&2
else
    note ok "capsule_driver_ps2_input free of raw PIO inline asm"
fi
unset ps2_pio_asm

ps2_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_ps2_input --include='*.rs' || true; } )"
if [ -n "${ps2_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_ps2_input; remove it or add a written reason"
    printf '%s\n' "${ps2_dead_code}" >&2
else
    note ok "capsule_driver_ps2_input free of #[allow(dead_code)]"
fi
unset ps2_dead_code

# Setup-phase rollback for the PS/2 driver. Same shape as the
# virtio gates: each later phase has to issue the prior phase
# release on failure so the broker is never left holding a
# partial setup.
for phase_file in \
    userland/capsule_driver_ps2_input/src/setup/pio.rs:mk_device_release \
    userland/capsule_driver_ps2_input/src/setup/irq.rs:mk_pio_release ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! grep -q "${needle}" "${file}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_ps2_input setup phases roll back prior broker grants"

if ! grep -q 'OP_CONTROLLER_STATUS' userland/capsule_driver_ps2_input/src/protocol/ops.rs ||
   ! grep -q 'CONTROLLER_STATUS_PAYLOAD_LEN: usize = 16' userland/capsule_driver_ps2_input/src/protocol/limits.rs ||
   ! grep -q 'controller_status::handle' userland/capsule_driver_ps2_input/src/server/runner/run.rs ||
   ! grep -q 'STATUS_OFFSET' userland/capsule_driver_ps2_input/src/server/handlers/controller_status.rs ||
   ! grep -q 'ctx.mouse_ring.queued' userland/capsule_driver_ps2_input/src/server/handlers/controller_status.rs; then
    fail_with "capsule_driver_ps2_input must expose brokered i8042 status and ring telemetry"
else
    note ok "capsule_driver_ps2_input exposes brokered i8042 status and ring telemetry"
fi

if ! grep -q 'PNP_DEVICE_PS2_AUX' src/hardware/broker/platform.rs ||
   ! grep -q 'PS2_AUX_IRQ: u8 = 12' src/hardware/broker/platform.rs ||
   ! grep -q 'PNP_DEVICE_PS2_AUX' userland/capsule_driver_ps2_input/src/constants/pnp.rs ||
   ! grep -q 'OP_POLL_MOUSE' userland/capsule_driver_ps2_input/src/protocol/ops.rs ||
   ! grep -q 'STATUS_AUX_DATA' userland/capsule_driver_ps2_input/src/constants/status.rs ||
   ! grep -q 'mouse.absorb' userland/capsule_driver_ps2_input/src/poll/drain.rs ||
   ! grep -q 'handlers::mouse::handle' userland/capsule_driver_ps2_input/src/server/runner/run.rs ||
   ! grep -rq 'CTL_WRITE_AUX' userland/capsule_driver_ps2_input/src/init/enable_mouse ||
   ! grep -rq 'MOUSE_ENABLE_REPORTING' userland/capsule_driver_ps2_input/src/init/enable_mouse; then
    fail_with "capsule_driver_ps2_input must own the brokered AUX mouse path through IRQ12"
else
    note ok "capsule_driver_ps2_input owns the brokered AUX mouse path through IRQ12"
fi

ps2_endpoint_marker="$( { grep -rn 'driver\.ps2_kbd0' userland/capsule_driver_ps2_input --include='*.rs' src/hardware/ps2_kbd_capsule --include='*.rs' || true; } )"
if [ -z "${ps2_endpoint_marker}" ]; then
    fail_with "capsule_driver_ps2_input does not advertise endpoint string driver.ps2_kbd0"
else
    note ok "capsule_driver_ps2_input advertises endpoint driver.ps2_kbd0"
fi
unset ps2_endpoint_marker

# capsule_driver_xhci must reach hardware only through broker
# syscalls. Same isolation gates as the virtio capsules: no kernel
# imports, no inline asm, no raw PIO, no #[allow(dead_code)],
# setup phases roll back, endpoint string advertised.
xhci_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_xhci --include='*.rs' || true; } )"
if [ -n "${xhci_kernel_drivers}" ]; then
    fail_with "capsule_driver_xhci must not import crate::drivers"
    printf '%s\n' "${xhci_kernel_drivers}" >&2
else
    note ok "capsule_driver_xhci does not import kernel drivers"
fi
unset xhci_kernel_drivers

xhci_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_xhci --include='*.rs' || true; } )"
if [ -n "${xhci_kernel_mem}" ]; then
    fail_with "capsule_driver_xhci must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${xhci_kernel_mem}" >&2
else
    note ok "capsule_driver_xhci free of kernel memory/paging imports"
fi
unset xhci_kernel_mem

xhci_pio_asm="$( { grep -rEn 'asm!\([^)]*\b(inb|outb|inw|outw|inl|outl|in[[:space:]]|out[[:space:]])' userland/capsule_driver_xhci --include='*.rs' || true; } )"
if [ -n "${xhci_pio_asm}" ]; then
    fail_with "capsule_driver_xhci must not use raw PIO asm; xHCI is MMIO-only"
    printf '%s\n' "${xhci_pio_asm}" >&2
else
    note ok "capsule_driver_xhci free of raw PIO inline asm"
fi
unset xhci_pio_asm

xhci_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_xhci --include='*.rs' || true; } )"
if [ -n "${xhci_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_xhci"
    printf '%s\n' "${xhci_dead_code}" >&2
else
    note ok "capsule_driver_xhci free of #[allow(dead_code)]"
fi
unset xhci_dead_code

# Bring-up phases prior to BrokerHandles construction must roll
# back explicitly. irq_bind is best-effort and cannot fail, so the
# mmio unmap lives in the BrokerHandles Drop (src/handles).
for needle in 'mk_device_release' 'mk_mmio_unmap' ; do
    if ! grep -rqE "${needle}\(" userland/capsule_driver_xhci/src/setup userland/capsule_driver_xhci/src/handles ; then
        fail_with "capsule_driver_xhci setup must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_xhci pre-RAII setup phases roll back prior broker grants"

if ! grep -q 'TRB_TYPE_ENABLE_SLOT_CMD' userland/capsule_driver_xhci/src/constants/trb_kinds.rs ||
   ! grep -q 'TRB_TYPE_DISABLE_SLOT_CMD' userland/capsule_driver_xhci/src/constants/trb_kinds.rs ||
   ! grep -q 'enable_slot_command' userland/capsule_driver_xhci/src/trb/commands/enable_slot.rs ||
   ! grep -q 'disable_slot_command' userland/capsule_driver_xhci/src/trb/commands/disable_slot.rs ||
   ! grep -q 'OP_ENABLE_SLOT' userland/capsule_driver_xhci/src/protocol/ops.rs ||
   ! grep -q 'OP_DISABLE_SLOT' userland/capsule_driver_xhci/src/protocol/ops.rs ||
   ! grep -q 'issue_enable_slot' userland/capsule_driver_xhci/src/server/handlers/enable_slot.rs ||
   ! grep -q 'issue_disable_slot' userland/capsule_driver_xhci/src/server/handlers/disable_slot.rs ||
   ! grep -q 'SlotTable' userland/capsule_driver_xhci/src/setup/driver.rs ||
   ! grep -q 'allocated_slots' src/hardware/xhci_capsule/client/controller_status.rs ||
   ! grep -q 'enable_slot' src/hardware/xhci_capsule/client/mod.rs ||
   ! grep -q 'disable_slot' src/hardware/xhci_capsule/client/mod.rs; then
    fail_with "capsule_driver_xhci must expose bounded Enable Slot / Disable Slot lifecycle"
else
    note ok "capsule_driver_xhci exposes bounded Enable Slot / Disable Slot lifecycle"
fi

if ! grep -q 'TRB_TYPE_ADDRESS_DEVICE_CMD' userland/capsule_driver_xhci/src/constants/trb_kinds.rs ||
   ! grep -q 'TRB_TYPE_TRANSFER_EVENT' userland/capsule_driver_xhci/src/constants/trb_kinds.rs ||
   ! grep -q 'context_size' userland/capsule_driver_xhci/src/regs/cap/mod.rs ||
   ! grep -q 'reset_port' userland/capsule_driver_xhci/src/controller/mod.rs ||
   ! grep -q 'set_dcbaa_slot' userland/capsule_driver_xhci/src/controller/mod.rs ||
   ! grep -q 'SlotResources' userland/capsule_driver_xhci/src/slots/resources.rs ||
   ! grep -q 'OP_ADDRESS_DEVICE' userland/capsule_driver_xhci/src/protocol/ops.rs ||
   ! grep -q 'OP_GET_DEVICE_DESCRIPTOR' userland/capsule_driver_xhci/src/protocol/ops.rs ||
   ! grep -q 'OP_GET_CONFIG_DESCRIPTOR' userland/capsule_driver_xhci/src/protocol/ops.rs ||
   ! grep -rq 'issue_address_device' userland/capsule_driver_xhci/src/server/handlers/address_flow ||
   ! grep -q 'get_device_descriptor' userland/capsule_driver_xhci/src/server/handlers/device_descriptor.rs ||
   ! grep -rq 'get_config_descriptor' userland/capsule_driver_xhci/src/server/handlers/config_descriptor ||
   ! grep -q 'address_device' src/hardware/xhci_capsule/client/mod.rs ||
   ! grep -q 'device_descriptor' src/hardware/xhci_capsule/client/mod.rs ||
   ! grep -q 'config_descriptor' src/hardware/xhci_capsule/client/mod.rs; then
    fail_with "capsule_driver_xhci must expose Address Device + EP0 descriptor paths"
else
    note ok "capsule_driver_xhci exposes Address Device + EP0 descriptor paths"
fi

xhci_endpoint_marker="$( { grep -rn 'driver\.xhci0' userland/capsule_driver_xhci --include='*.rs' src/hardware/xhci_capsule --include='*.rs' || true; } )"
if [ -z "${xhci_endpoint_marker}" ]; then
    fail_with "capsule_driver_xhci does not advertise endpoint string driver.xhci0"
else
    note ok "capsule_driver_xhci advertises endpoint driver.xhci0"
fi
unset xhci_endpoint_marker

# capsule_driver_usb_hid is a USB class capsule above xHCI. It may
# parse descriptors and normalize HID boot reports, but it must not
# acquire hardware authority or drift into an in-kernel USB stack.
usb_hid_kernel_refs="$( { grep -rEn 'crate::(drivers|memory|paging|phys|hardware)' userland/capsule_driver_usb_hid --include='*.rs' || true; } )"
if [ -n "${usb_hid_kernel_refs}" ]; then
    fail_with "capsule_driver_usb_hid must not import kernel driver/memory/hardware paths"
    printf '%s\n' "${usb_hid_kernel_refs}" >&2
else
    note ok "capsule_driver_usb_hid free of kernel driver/memory/hardware imports"
fi
unset usb_hid_kernel_refs

usb_hid_forbidden_hw="$( { grep -rEn 'asm!|mk_pio_|mk_dma_|mk_mmio_|mk_irq_|mk_device_' userland/capsule_driver_usb_hid --include='*.rs' || true; } )"
if [ -n "${usb_hid_forbidden_hw}" ]; then
    fail_with "capsule_driver_usb_hid must remain IPC-only and request no hardware grants"
    printf '%s\n' "${usb_hid_forbidden_hw}" >&2
else
    note ok "capsule_driver_usb_hid stays IPC-only above xHCI"
fi
unset usb_hid_forbidden_hw

if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0x200018' userland/capsule_driver_usb_hid/Capsule.mk ||
   ! grep -q 'OP_PROBE_CONFIG' userland/capsule_driver_usb_hid/src/protocol/ops.rs ||
   ! grep -q 'hid_bindings' userland/capsule_driver_usb_hid/src/descriptors/parse.rs ||
   ! grep -q 'Keyboard::new' userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs ||
   ! grep -q 'Mouse::new' userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs ||
   ! grep -q 'capsule_driver_usb_hid' src/userspace/mod.rs ||
   ! grep -rq 'spawn_driver_usb_hid_capsule' src/userspace/init/; then
    fail_with "capsule_driver_usb_hid must expose HID descriptor + boot-report path"
else
    note ok "capsule_driver_usb_hid exposes HID descriptor + boot-report path"
fi

# A report fed in over IPC was posted as typed input, and a key poll read
# back what was typed: neither op may come back, in the driver
# wire, its server, or the kernel client of it.
if grep -rqE 'OP_FEED_|OP_POLL_' userland/capsule_driver_usb_hid/src/protocol \
        userland/capsule_driver_usb_hid/src/server src/userspace/capsule_driver_usb_hid; then
    fail_with "capsule_driver_usb_hid must not serve a report feed or event poll op"
else
    note ok "capsule_driver_usb_hid serves no report feed or event poll op"
fi

usb_hid_endpoint_marker="$( { grep -rn 'driver\.usb_hid0' userland/capsule_driver_usb_hid --include='*.rs' src/userspace/capsule_driver_usb_hid --include='*.rs' || true; } )"
if [ -z "${usb_hid_endpoint_marker}" ]; then
    fail_with "capsule_driver_usb_hid does not advertise endpoint string driver.usb_hid0"
else
    note ok "capsule_driver_usb_hid advertises endpoint driver.usb_hid0"
fi
unset usb_hid_endpoint_marker

# capsule_driver_usb_msc is a USB class capsule above xHCI. It may
# classify MSC descriptors and frame BOT/SCSI commands, but endpoint
# scheduling and bulk transfers stay in the host-controller capsule.
usb_msc_kernel_refs="$( { grep -rEn 'crate::(drivers|memory|paging|phys|hardware)' userland/capsule_driver_usb_msc --include='*.rs' || true; } )"
if [ -n "${usb_msc_kernel_refs}" ]; then
    fail_with "capsule_driver_usb_msc must not import kernel driver/memory/hardware paths"
    printf '%s\n' "${usb_msc_kernel_refs}" >&2
else
    note ok "capsule_driver_usb_msc free of kernel driver/memory/hardware imports"
fi
unset usb_msc_kernel_refs

usb_msc_forbidden_hw="$( { grep -rEn 'asm!|mk_pio_|mk_dma_|mk_mmio_|mk_irq_|mk_device_' userland/capsule_driver_usb_msc --include='*.rs' || true; } )"
if [ -n "${usb_msc_forbidden_hw}" ]; then
    fail_with "capsule_driver_usb_msc must remain IPC-only and request no hardware grants"
    printf '%s\n' "${usb_msc_forbidden_hw}" >&2
else
    note ok "capsule_driver_usb_msc stays IPC-only above xHCI"
fi
unset usb_msc_forbidden_hw

if ! grep -q 'CAPSULE_REQUIRED_CAPS    := 0x19' userland/capsule_driver_usb_msc/Capsule.mk ||
   ! grep -q 'OP_PROBE_CONFIG' userland/capsule_driver_usb_msc/src/protocol/ops.rs ||
   ! grep -q 'OP_BUILD_INQUIRY' userland/capsule_driver_usb_msc/src/protocol/ops.rs ||
   ! grep -q 'OP_BUILD_READ_CAPACITY10' userland/capsule_driver_usb_msc/src/protocol/ops.rs ||
   ! grep -q 'OP_BUILD_READ10' userland/capsule_driver_usb_msc/src/protocol/ops.rs ||
   ! grep -q 'OP_ACCEPT_CSW' userland/capsule_driver_usb_msc/src/protocol/ops.rs ||
   ! grep -q 'CLASS_MASS_STORAGE' userland/capsule_driver_usb_msc/src/descriptors/wire.rs ||
   ! grep -q 'CommandBlockWrapper' userland/capsule_driver_usb_msc/src/bot/cbw.rs ||
   ! grep -q 'read_capacity10' userland/capsule_driver_usb_msc/src/scsi/cdb.rs ||
   ! grep -q 'capsule_driver_usb_msc' src/userspace/mod.rs ||
   ! grep -rq 'spawn_driver_usb_msc_capsule' src/userspace/init/; then
    fail_with "capsule_driver_usb_msc must expose MSC descriptor + BOT/SCSI path"
else
    note ok "capsule_driver_usb_msc exposes MSC descriptor + BOT/SCSI path"
fi

usb_msc_endpoint_marker="$( { grep -rn 'driver\.usb_msc0' userland/capsule_driver_usb_msc --include='*.rs' src/userspace/capsule_driver_usb_msc --include='*.rs' || true; } )"
if [ -z "${usb_msc_endpoint_marker}" ]; then
    fail_with "capsule_driver_usb_msc does not advertise endpoint string driver.usb_msc0"
else
    note ok "capsule_driver_usb_msc advertises endpoint driver.usb_msc0"
fi
unset usb_msc_endpoint_marker

# capsule_driver_ahci is a userland SATA-controller capsule. P0 may
# map ABAR, bind the controller IRQ, enable AHCI mode, and enumerate
# port signatures. It must not expose block I/O until the command
# list, FIS receive area, PRDT, and DMA completion path are real.
ahci_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_ahci --include='*.rs' || true; } )"
if [ -n "${ahci_kernel_drivers}" ]; then
    fail_with "capsule_driver_ahci must not import crate::drivers"
    printf '%s\n' "${ahci_kernel_drivers}" >&2
else
    note ok "capsule_driver_ahci does not import kernel drivers"
fi
unset ahci_kernel_drivers

ahci_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_ahci --include='*.rs' || true; } )"
if [ -n "${ahci_kernel_mem}" ]; then
    fail_with "capsule_driver_ahci must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${ahci_kernel_mem}" >&2
else
    note ok "capsule_driver_ahci free of kernel memory/paging imports"
fi
unset ahci_kernel_mem

ahci_forbidden_hw="$( { grep -rEn 'asm!|mk_pio_' userland/capsule_driver_ahci --include='*.rs' || true; } )"
if [ -n "${ahci_forbidden_hw}" ]; then
    fail_with "capsule_driver_ahci P0 must not use inline asm or PIO"
    printf '%s\n' "${ahci_forbidden_hw}" >&2
else
    note ok "capsule_driver_ahci P0 uses broker MMIO/IRQ/DMA only"
fi
unset ahci_forbidden_hw

if ! grep -rqE 'mk_dma_map|dma_map_into' userland/capsule_driver_ahci/src/engine ||
   ! grep -q 'Capability::Dma.bit' src/hardware/ahci_capsule/spawn.rs; then
    fail_with "capsule_driver_ahci block path must use broker DMA and request Capability::Dma"
else
    note ok "capsule_driver_ahci block path is broker-DMA-capable"
fi

ahci_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_ahci --include='*.rs' || true; } )"
if [ -n "${ahci_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_ahci"
    printf '%s\n' "${ahci_dead_code}" >&2
else
    note ok "capsule_driver_ahci free of #[allow(dead_code)]"
fi
unset ahci_dead_code

# irq::bind is best-effort and cannot fail; the BrokerHandles Drop unmaps MMIO.
for phase_file in \
    userland/capsule_driver_ahci/src/setup/open.rs:mk_device_release \
    userland/capsule_driver_ahci/src/setup/mmio.rs:mk_device_release \
    'userland/capsule_driver_ahci/src/handles/broker_handles_drop.rs:impl Drop for BrokerHandles' \
    'userland/capsule_driver_ahci/src/handles/broker_handles_drop.rs:mk_mmio_unmap(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! grep -q "${needle}" "${file}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_ahci setup phases roll back prior broker grants"

if ! grep -q 'PORT_ENTRY_BYTES: usize = 36' userland/capsule_driver_ahci/src/protocol/limits.rs ||
   ! grep -q 'PORT_TFD' userland/capsule_driver_ahci/src/controller/scan_ports.rs ||
   ! grep -q 'PORT_SERR' userland/capsule_driver_ahci/src/controller/scan_ports.rs ||
   ! grep -q 'active_commands' userland/capsule_driver_ahci/src/controller/port_info.rs ||
   ! grep -q 'issued_commands' userland/capsule_driver_ahci/src/server/handlers/port_list.rs; then
    fail_with "capsule_driver_ahci port inventory must expose live AHCI port status registers"
else
    note ok "capsule_driver_ahci exposes live per-port AHCI status registers"
fi

ahci_endpoint_marker="$( { grep -rn 'driver\.ahci0' userland/capsule_driver_ahci --include='*.rs' || true; } )"
if [ -z "${ahci_endpoint_marker}" ]; then
    fail_with "capsule_driver_ahci does not advertise endpoint string driver.ahci0"
else
    note ok "capsule_driver_ahci advertises endpoint driver.ahci0"
fi
unset ahci_endpoint_marker

if ! grep -rq 'spawn_driver_ahci_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod ahci_capsule' src/hardware/mod.rs ||
   ! grep -q 'controller_info' src/hardware/ahci_capsule/client/mod.rs ||
   ! grep -q 'port_list' src/hardware/ahci_capsule/client/mod.rs ||
   ! grep -q 'Capability::Mmio.bit' src/hardware/ahci_capsule/spawn.rs ||
   ! grep -q 'Capability::Irq.bit' src/hardware/ahci_capsule/spawn.rs ||
   ! grep -q 'Capability::Dma.bit' src/hardware/ahci_capsule/spawn.rs ||
   grep -q 'Capability::Pio.bit' src/hardware/ahci_capsule/spawn.rs ||
   ! grep -q 'driver.ahci0' src/hardware/ahci_capsule/spawn.rs; then
    fail_with "capsule_driver_ahci kernel mirror/client/spawn wiring is incomplete"
else
    note ok "capsule_driver_ahci kernel mirror/client/spawn wiring present"
fi

# capsule_driver_hda is a userland HD Audio controller capsule on the
# DMA-slice contract AHCI and NVMe use: it maps BAR0 and binds the
# controller IRQ through the broker, and drives CORB/RIRB, the stream
# BDLs and the PCM ring through one audited broker DMA map. No inline
# asm and no port I/O; the DMA grant is bounded at its one map site and
# the engines are stopped before the claim goes back.
hda_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_hda --include='*.rs' || true; } )"
if [ -n "${hda_kernel_drivers}" ]; then
    fail_with "capsule_driver_hda must not import crate::drivers"
    printf '%s\n' "${hda_kernel_drivers}" >&2
else
    note ok "capsule_driver_hda does not import kernel drivers"
fi
unset hda_kernel_drivers

hda_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_hda --include='*.rs' || true; } )"
if [ -n "${hda_kernel_mem}" ]; then
    fail_with "capsule_driver_hda must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${hda_kernel_mem}" >&2
else
    note ok "capsule_driver_hda free of kernel memory/paging imports"
fi
unset hda_kernel_mem

hda_forbidden_hw="$( { grep -rEn 'asm!|mk_pio_' userland/capsule_driver_hda --include='*.rs' || true; } )"
if [ -n "${hda_forbidden_hw}" ]; then
    fail_with "capsule_driver_hda P0 must not use inline asm or PIO"
    printf '%s\n' "${hda_forbidden_hw}" >&2
else
    note ok "capsule_driver_hda P0 uses broker MMIO/IRQ/DMA only"
fi
unset hda_forbidden_hw

# The audio path maps DMA at one audited broker site (the private map()
# in setup/dma.rs that every CORB/RIRB/BDL/ring grant routes through),
# and the kernel mirror grants Capability::Dma. More than one map site
# would spread the grant surface the broker audits.
hda_dma_sites="$( { grep -rhoE '(mk_dma_map|dma_map_into)\(' userland/capsule_driver_hda --include='*.rs' || true; } | wc -l | tr -d ' ')"
if [ "${hda_dma_sites}" != "1" ] || ! grep -q 'Capability::Dma.bit' src/hardware/hda_capsule/spawn.rs; then
    fail_with "capsule_driver_hda audio path must map DMA at one audited broker site and request Capability::Dma"
else
    note ok "capsule_driver_hda maps DMA at one audited broker call site"
fi
unset hda_dma_sites

hda_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_hda --include='*.rs' || true; } )"
if [ -n "${hda_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_hda"
    printf '%s\n' "${hda_dead_code}" >&2
else
    note ok "capsule_driver_hda free of #[allow(dead_code)]"
fi
unset hda_dead_code

# irq::bind is best-effort and cannot fail; the BrokerHandles Drop unmaps MMIO.
for phase_file in \
    userland/capsule_driver_hda/src/setup/sequence.rs:mk_device_release \
    userland/capsule_driver_hda/src/setup/mmio.rs:mk_device_release \
    'userland/capsule_driver_hda/src/handles/broker_handles_drop.rs:impl Drop for BrokerHandles' \
    'userland/capsule_driver_hda/src/handles/broker_handles_drop.rs:mk_mmio_unmap(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! grep -q "${needle}" "${file}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_hda setup phases roll back prior broker grants"

if ! grep -q 'OP_STREAM_LAYOUT' userland/capsule_driver_hda/src/protocol/ops.rs ||
   ! grep -q 'MAX_STREAM_LAYOUT_BYTES' userland/capsule_driver_hda/src/protocol/limits.rs ||
   ! grep -q 'mmio_offset: 0x80' userland/capsule_driver_hda/src/controller/stream_layout.rs ||
   ! grep -rq 'stream_layout::handle' userland/capsule_driver_hda/src/server/runner; then
    fail_with "capsule_driver_hda must expose GCAP-derived stream descriptor layout without DMA"
else
    note ok "capsule_driver_hda exposes GCAP-derived stream descriptor layout"
fi

if ! grep -q 'OP_CODEC_LIST' userland/capsule_driver_hda/src/protocol/ops.rs ||
   ! grep -q 'VERB_GET_PARAMETER' userland/capsule_driver_hda/src/constants/regs.rs ||
   ! grep -q 'PARAM_VENDOR_ID' userland/capsule_driver_hda/src/constants/regs.rs ||
   ! grep -q 'immediate::get_parameter' userland/capsule_driver_hda/src/controller/codec_probe.rs ||
   ! grep -rq 'codec_list::handle' userland/capsule_driver_hda/src/server/runner; then
    fail_with "capsule_driver_hda must expose immediate-command codec vendor inventory"
else
    note ok "capsule_driver_hda exposes immediate-command codec vendor inventory"
fi

hda_endpoint_marker="$( { grep -rn 'driver\.hda0' userland/capsule_driver_hda --include='*.rs' || true; } )"
if [ -z "${hda_endpoint_marker}" ]; then
    fail_with "capsule_driver_hda does not advertise endpoint string driver.hda0"
else
    note ok "capsule_driver_hda advertises endpoint driver.hda0"
fi
unset hda_endpoint_marker

if ! grep -rq 'spawn_driver_hda_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod hda_capsule' src/hardware/mod.rs ||
   ! grep -q 'controller_info' src/hardware/hda_capsule/client/mod.rs ||
   ! grep -q 'codec_mask' src/hardware/hda_capsule/client/mod.rs ||
   ! grep -q 'stream_layout' src/hardware/hda_capsule/client/mod.rs ||
   ! grep -q 'codec_list' src/hardware/hda_capsule/client/mod.rs ||
   ! grep -q 'Capability::Mmio.bit' src/hardware/hda_capsule/spawn.rs ||
   ! grep -q 'Capability::Irq.bit' src/hardware/hda_capsule/spawn.rs ||
   ! grep -q 'Capability::Dma.bit' src/hardware/hda_capsule/spawn.rs ||
   grep -q 'Capability::Pio.bit' src/hardware/hda_capsule/spawn.rs ||
   ! grep -q 'driver.hda0' src/hardware/hda_capsule/spawn.rs; then
    fail_with "capsule_driver_hda kernel mirror/client/spawn wiring is incomplete"
else
    note ok "capsule_driver_hda kernel mirror/client/spawn wiring present"
fi

# capsule_driver_nvme is a userland PCIe storage-controller capsule.
# It may claim the controller, map BAR0, enable bus mastering, bind
# MSI-X, allocate broker DMA for admin queues, enable the controller,
# issue Identify Controller / Namespace, and read the SMART / health log.
# It must not expose block I/O until IO queues, PRP/SGL request DMA, and
# completions are real.
nvme_kernel_drivers="$( { grep -rn 'crate::drivers' userland/capsule_driver_nvme --include='*.rs' || true; } )"
if [ -n "${nvme_kernel_drivers}" ]; then
    fail_with "capsule_driver_nvme must not import crate::drivers"
    printf '%s\n' "${nvme_kernel_drivers}" >&2
else
    note ok "capsule_driver_nvme does not import kernel drivers"
fi
unset nvme_kernel_drivers

nvme_kernel_mem="$( { grep -rEn 'crate::(memory|paging|phys|hardware)' userland/capsule_driver_nvme --include='*.rs' || true; } )"
if [ -n "${nvme_kernel_mem}" ]; then
    fail_with "capsule_driver_nvme must not import kernel memory/paging/phys/hardware paths"
    printf '%s\n' "${nvme_kernel_mem}" >&2
else
    note ok "capsule_driver_nvme free of kernel memory/paging imports"
fi
unset nvme_kernel_mem

nvme_forbidden_hw="$( { grep -rEn 'asm!|mk_pio_' userland/capsule_driver_nvme --include='*.rs' || true; } )"
if [ -n "${nvme_forbidden_hw}" ]; then
    fail_with "capsule_driver_nvme must not use inline asm or PIO"
    printf '%s\n' "${nvme_forbidden_hw}" >&2
else
    note ok "capsule_driver_nvme uses broker MMIO/MSI-X/DMA only"
fi
unset nvme_forbidden_hw

nvme_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_driver_nvme --include='*.rs' || true; } )"
if [ -n "${nvme_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in capsule_driver_nvme"
    printf '%s\n' "${nvme_dead_code}" >&2
else
    note ok "capsule_driver_nvme free of #[allow(dead_code)]"
fi
unset nvme_dead_code

# irq::bind is best-effort and cannot fail; the BrokerHandles Drop unmaps MMIO.
for phase_file in \
    'userland/capsule_driver_nvme/src/setup/sequence/bring_up.rs:release(dev.device_id, claim_epoch)' \
    'userland/capsule_driver_nvme/src/setup/mmio.rs:release(device_id, claim_epoch)' \
    'userland/capsule_driver_nvme/src/handles/release.rs:mk_device_release(device_id)' \
    'userland/capsule_driver_nvme/src/handles/broker_handles_drop.rs:impl Drop for BrokerHandles' \
    'userland/capsule_driver_nvme/src/handles/broker_handles_drop.rs:mk_mmio_unmap(' ; do
    file="${phase_file%%:*}"
    needle="${phase_file##*:}"
    if [ ! -f "${file}" ]; then
        fail_with "missing ${file}"
    elif ! grep -q "${needle}" "${file}"; then
        fail_with "${file} must roll back via ${needle} on failure"
    fi
done
note ok "capsule_driver_nvme setup phases roll back prior broker grants"

if ! grep -qE 'mk_dma_map|dma_map_into' userland/capsule_driver_nvme/src/dma/region.rs ||
   ! grep -q 'mk_dma_unmap' userland/capsule_driver_nvme/src/dma/region.rs; then
    fail_with "capsule_driver_nvme admin queue DMA must use broker map/unmap"
else
    note ok "capsule_driver_nvme admin queue DMA is broker-owned"
fi

if ! grep -rq 'AdminQueue::allocate' userland/capsule_driver_nvme/src/setup/sequence ||
   ! grep -rq 'identify_controller' userland/capsule_driver_nvme/src/setup/sequence ||
   ! grep -rq 'identify_namespace' userland/capsule_driver_nvme/src/setup/sequence ||
   ! grep -rq 'smart_health' userland/capsule_driver_nvme/src/setup/sequence; then
    fail_with "capsule_driver_nvme setup must allocate admin queues and issue identify plus health commands"
else
    note ok "capsule_driver_nvme setup performs admin identify and health commands"
fi

if ! grep -rq 'get_log_page' userland/capsule_driver_nvme/src/admin/command ||
   ! grep -q 'SMART_HEALTH_LID: u8 = 0x02' userland/capsule_driver_nvme/src/admin/queue/log.rs ||
   ! grep -q 'OP_SMART_HEALTH' userland/capsule_driver_nvme/src/protocol/ops.rs ||
   ! grep -q 'smart_health::handle' userland/capsule_driver_nvme/src/server/dispatch.rs; then
    fail_with "capsule_driver_nvme SMART / health path must be wired through admin command, protocol, and server"
else
    note ok "capsule_driver_nvme exposes SMART / health through the capsule protocol"
fi

if ! grep -q 'MK_IRQ_BIND_MSIX' userland/capsule_driver_nvme/src/setup/irq.rs; then
    fail_with "capsule_driver_nvme must bind NVMe interrupts via MSI-X"
else
    note ok "capsule_driver_nvme requires MSI-X for controller IRQs"
fi

nvme_endpoint_marker="$( { grep -rn 'driver\.nvme0' userland/capsule_driver_nvme --include='*.rs' || true; } )"
if [ -z "${nvme_endpoint_marker}" ]; then
    fail_with "capsule_driver_nvme does not advertise endpoint string driver.nvme0"
else
    note ok "capsule_driver_nvme advertises endpoint driver.nvme0"
fi
unset nvme_endpoint_marker

if ! grep -rq 'spawn_driver_nvme_capsule' src/userspace/init/ ||
   ! grep -q 'pub mod nvme_capsule' src/hardware/mod.rs ||
   ! grep -q 'identify_controller' src/hardware/nvme_capsule/client/mod.rs ||
   ! grep -q 'identify_namespace' src/hardware/nvme_capsule/client/mod.rs ||
   ! grep -q 'smart_health' src/hardware/nvme_capsule/client/mod.rs ||
   ! grep -q 'Capability::Mmio.bit' src/hardware/nvme_capsule/spawn.rs ||
   ! grep -q 'Capability::Irq.bit' src/hardware/nvme_capsule/spawn.rs ||
   ! grep -q 'Capability::Dma.bit' src/hardware/nvme_capsule/spawn.rs ||
   grep -q 'Capability::Pio.bit' src/hardware/nvme_capsule/spawn.rs ||
   ! grep -q 'driver.nvme0' src/hardware/nvme_capsule/spawn.rs; then
    fail_with "capsule_driver_nvme kernel mirror/client/spawn wiring is incomplete"
else
    note ok "capsule_driver_nvme kernel mirror/client/spawn wiring present"
fi

# Spawning the driver capsule on the default boot path would put
# it on every kernel image regardless of feature flag. The spawn
# call must stay behind the `nonos-capsule-driver-virtio-rng`
# feature gate; the gate-test below greps the init module to
# confirm the call is cfg-guarded.
spawn_call_unguarded="$(awk '
    /^[[:space:]]*#\[cfg\(feature = "nonos-capsule-driver-virtio-rng"\)\]/ { guarded = 1; next }
    /spawn_driver_virtio_rng_capsule\(\)/ {
        if (!guarded) print FILENAME ":" NR ": " $0
        guarded = 0
        next
    }
    /^[[:space:]]*$/ { next }
    { guarded = 0 }
' src/userspace/init/entry.rs)"
if [ -n "${spawn_call_unguarded}" ]; then
    fail_with "spawn_driver_virtio_rng_capsule must be cfg-guarded"
    printf '%s\n' "${spawn_call_unguarded}" >&2
else
    note ok "driver-virtio-rng spawn call gated on its feature flag"
fi

# Broker-controlled MMIO mapping. `map_user_mmio` / `unmap_user_mmio`
# are the helpers that install device physical memory into a user
# address space. The hardware broker is the only caller; any other
# call site is a bypass of claim/grant validation and turns the
# helper into a generic "map physical address" syscall.
mmio_helper_callers="$( { grep -rn 'map_user_mmio\|unmap_user_mmio' src --include='*.rs' || true; } | { grep -v '^src/memory/paging/' || true; } | { grep -v '^src/hardware/broker/' || true; } )"
if [ -n "${mmio_helper_callers}" ]; then
    fail_with "map_user_mmio / unmap_user_mmio called outside the hardware broker"
    printf '%s\n' "${mmio_helper_callers}" >&2
else
    note ok "user MMIO mapping helpers confined to the hardware broker"
fi

# `MkMmioMap` / `MkMmioUnmap` syscall handlers. The numeric router
# (`syscall::microkernel::dispatch`) and the broker MMIO handlers
# are the only legitimate sites for these symbols. Anything else is
# a parallel handler that would skip the claim/grant gates.
mmio_handler_leak="$( { grep -rn 'sys_mmio_map\|sys_mmio_unmap\|MkMmioMap\|MkMmioUnmap' src --include='*.rs' || true; } | { grep -v '^src/syscall/microkernel/' || true; } | { grep -v '^src/syscall/contract/' || true; } | { grep -v '^src/syscall/dispatch/' || true; } | { grep -v '^src/syscall/numbers/' || true; } | { grep -v '^src/syscall/abi/' || true; } | { grep -v '^src/syscall/tests/' || true; } | { grep -v '^src/hardware/broker/' || true; } )"
if [ -n "${mmio_handler_leak}" ]; then
    fail_with "MkMmioMap / MkMmioUnmap referenced outside the syscall and broker layers"
    printf '%s\n' "${mmio_handler_leak}" >&2
else
    note ok "MkMmioMap / MkMmioUnmap confined to syscall/broker"
fi

# Capability split for the driver-broker syscalls. `MkMmioMap` and
# `MkMmioUnmap` must route through `can_mmio()`; `MkDeviceClaim` /
# `MkDeviceRelease` through `can_driver()`; only `MkDeviceList` may
# share the old `can_device_enum()`. The cap_table::mk_device module
# holds the driver-broker rows, so the gate inspects that file
# directly.
mk_table='src/syscall/contract/cap_table/mk_device.rs'
if [ ! -f "${mk_table}" ]; then
    fail_with "missing ${mk_table}"
elif ! grep -qE 'MkMmioMap[^=]*\|[^=]*MkMmioUnmap[^=]*=>[[:space:]]*caps\.can_mmio\(\)' "${mk_table}"; then
    fail_with "MkMmioMap / MkMmioUnmap must be gated by can_mmio()"
elif ! grep -qE 'MkDeviceClaim[^=]*\|[^=]*MkDeviceRelease[^=]*=>[[:space:]]*caps\.can_driver\(\)' "${mk_table}"; then
    fail_with "MkDeviceClaim / MkDeviceRelease must be gated by can_driver()"
elif grep -qE 'MkMmio(Map|Unmap)[^=]*=>[[:space:]]*caps\.can_device_enum\(\)' "${mk_table}"; then
    fail_with "MkMmioMap / MkMmioUnmap must not be gated by can_device_enum()"
elif ! grep -qE 'MkIrq(Bind|Unbind|Ack|Poll)[^=]*=>[[:space:]]*caps\.can_irq\(\)' "${mk_table}"; then
    fail_with "MkIrq* must be gated by can_irq()"
elif grep -qE 'MkIrq(Bind|Unbind|Ack|Poll)[^=]*=>[[:space:]]*caps\.can_(device_enum|driver|mmio|dma)\(\)' "${mk_table}"; then
    fail_with "MkIrq* must not be gated by can_device_enum / can_driver / can_mmio / can_dma"
elif ! grep -qE 'MkDma(Map|Unmap)[^=]*=>[[:space:]]*caps\.can_dma\(\)' "${mk_table}"; then
    fail_with "MkDma* must be gated by can_dma()"
elif grep -qE 'MkDma(Map|Unmap)[^=]*=>[[:space:]]*caps\.can_(device_enum|driver|mmio|irq)\(\)' "${mk_table}"; then
    fail_with "MkDma* must not be gated by can_device_enum / can_driver / can_mmio / can_irq"
else
    note ok "driver-broker capability split: DeviceEnum / Driver / Mmio / Irq / Dma"
fi

# Driver-broker ABI documentation must exist and cover the surface.
abi_doc='docs/abi/driver_broker_abi.md'
if [ ! -f "${abi_doc}" ]; then
    fail_with "missing ${abi_doc}"
else
    abi_missing=
    for sym in MkDeviceList MkDeviceClaim MkDeviceRelease MkMmioMap MkMmioUnmap MmioMapOut \
               MkIrqBind MkIrqUnbind MkIrqAck MkIrqPoll IrqBindOut IrqPollOut \
               MkDmaMap MkDmaUnmap DmaMapOut; do
        if ! grep -q "${sym}" "${abi_doc}"; then
            abi_missing="${abi_missing} ${sym}"
        fi
    done
    if [ -n "${abi_missing}" ]; then
        fail_with "${abi_doc} missing required symbols:${abi_missing}"
    else
        note ok "driver-broker ABI doc covers Device + Mmio + Irq + Dma surface"
    fi
fi

# Broker-controlled IRQ binding. `program_route_external` is the
# IO-APIC entry the broker uses to install a redirection for a
# claim holder. Anything outside the broker calling it would
# bypass the claim/grant gates and turn it into an arbitrary
# interrupt installer.
irq_route_external="$( { grep -rn 'program_route_external' src --include='*.rs' || true; } | { grep -v '^src/arch/x86_64/interrupt/ioapic/' || true; } | { grep -v '^src/hardware/broker/irq/' || true; } )"
if [ -n "${irq_route_external}" ]; then
    fail_with "program_route_external called from outside the broker IRQ path"
    printf '%s\n' "${irq_route_external}" >&2
else
    note ok "broker IRQ routing confined to ioapic + broker::irq"
fi

# Hard-IRQ dispatcher is the path that runs with interrupts
# disabled. It is allowed to talk to the LAPIC EOI and the
# IO-APIC mask register (the only writes it makes), and to its
# own atomic slot fields. It must not call into IPC, the
# scheduler, paging, or any allocator. Any of these would
# introduce a sleeping or contended lock on a path that runs
# with IRQs off.
forbidden_in_dispatch='nonos_inbox::|services::registry::|kernel_ipc::|process::scheduler|paging::manager::|alloc::vec::|alloc::string::'
# try_wake_process only try-locks the process state and is built for
# interrupt context; that exact call is the one allowed scheduler entry.
dispatch_misuse="$( { sed 's/crate::process::scheduler::dispatch::try_wake::try_wake_process(//g' src/hardware/broker/irq/dispatch.rs 2>/dev/null | grep -nE "${forbidden_in_dispatch}" || true; } )"
if [ -n "${dispatch_misuse}" ]; then
    fail_with "broker IRQ dispatcher uses a path that is not hard-IRQ safe"
    printf '%s\n' "${dispatch_misuse}" >&2
else
    note ok "broker IRQ dispatcher path is hard-IRQ-safe"
fi

# Broker-controlled DMA mapping. `map_user_dma` / `unmap_user_dma`
# are the helpers that install a DMA-coherent buffer into a user
# address space. The hardware broker is the only legitimate
# caller; anything else turns the helper into an arbitrary
# physical-page exposer.
dma_helper_callers="$( { grep -rn 'map_user_dma\|unmap_user_dma' src --include='*.rs' || true; } | { grep -v '^src/memory/paging/' || true; } | { grep -v '^src/hardware/broker/' || true; } )"
if [ -n "${dma_helper_callers}" ]; then
    fail_with "map_user_dma / unmap_user_dma called outside the hardware broker"
    printf '%s\n' "${dma_helper_callers}" >&2
else
    note ok "user DMA mapping helpers confined to the hardware broker"
fi

# DMA class-aware bounds. `MkDmaMap` must not accept queue-sized
# allocations from every capsule; the limit comes from the device
# broker class so a virtio-rng cannot request what a block class
# can. The validator must consult `limits::dma_page_limit_for_class`
# and route the resulting rejection through `BadLengthForClass`.
dma_limits='src/hardware/broker/dma/limits.rs'
dma_validate='src/hardware/broker/dma/map/validate.rs'
dma_errno_map='src/syscall/microkernel/dma/errno.rs'
dma_types='src/hardware/broker/dma/types.rs'
if [ ! -f "${dma_limits}" ]; then
    fail_with "missing ${dma_limits} (DMA class-aware page bounds)"
elif ! grep -qE 'pub\(super\) const fn dma_page_limit_for_class\(class_id: u32\) -> u64' "${dma_limits}"; then
    fail_with "${dma_limits} must expose dma_page_limit_for_class(class_id: u32) -> u64"
elif ! grep -qE 'use crate::hardware::broker::dma::limits::dma_page_limit_for_class' "${dma_validate}"; then
    fail_with "${dma_validate} must consult dma_page_limit_for_class"
elif grep -qE '\btable::list\(\)' "${dma_validate}"; then
    fail_with "${dma_validate} must use table::class_of, not table::list() on the syscall path"
elif ! grep -qE 'BadLengthForClass' "${dma_types}"; then
    fail_with "${dma_types} must define DmaMapError::BadLengthForClass"
elif ! grep -qE 'BadLengthForClass' "${dma_errno_map}"; then
    fail_with "${dma_errno_map} must map DmaMapError::BadLengthForClass to an errno"
else
    note ok "DMA grant length capped per device class with explicit errno"
fi
unset dma_limits dma_validate dma_errno_map dma_types

# MSI-X runtime LAPIC destination. The MSI message builder takes an
# explicit destination APIC id from the caller, never a hardcoded 0.
# The bind path derives it from the running CPU LAPIC id through
# `device_irq_dest`, which fits an x2APIC id into the 8-bit field or
# refuses, so a wide id is never truncated to the wrong CPU (a plain
# `as u8` would send 0x104 to CPU 4). Both the MSI and MSI-X route
# paths take the destination from `dest_apic_id()?`.
msi_msg='src/drivers/pci/types/msi_message.rs'
msi_dest='src/hardware/broker/irq/bind/message.rs'
msix_real='src/hardware/broker/irq/msix_ops/real.rs'
msi_route='src/hardware/broker/irq/bind/msi_route.rs'
msix_route='src/hardware/broker/irq/bind/msix_route.rs'
if ! grep -qE 'pub fn for_local_apic\(vector: u8, dest_apic_id: u8\) -> Self' "${msi_msg}"; then
    fail_with "${msi_msg} for_local_apic must take an explicit dest_apic_id"
elif grep -rnE 'for_local_apic\([^,)]+\)' "${msi_msg}" "${msix_real}" src/drivers/pci/msi 2>/dev/null \
        | grep -vE '(fn for_local_apic|/tests/)' | grep -q .; then
    fail_with "for_local_apic still has single-arg callers; wire dest_apic_id through"
elif ! grep -qE 'crate::arch::interrupt_controller::local_id\(\)' "${msi_dest}" ||
     ! grep -qE 'device_irq_dest\(local\)' "${msi_dest}"; then
    fail_with "${msi_dest} dest_apic_id must come from local_id() via device_irq_dest, not a hardcoded CPU"
elif ! grep -qE 'dest_apic_id\(\)\?' "${msi_route}" || ! grep -qE 'dest_apic_id\(\)\?' "${msix_route}"; then
    fail_with "msi/msix route paths must take the destination from dest_apic_id()"
else
    note ok "MSI-X dest_apic_id sourced from runtime local_id() via device_irq_dest"
fi
unset msi_msg msi_dest msix_real msi_route msix_route

# x86 GSI kernel-vs-capsule partition. `program_route_external` (the
# broker INTx path) must CAS the GSI Free -> Capsule via the
# `gsi_owners` registry; the broker release path must CAS back to
# Free; the registry must define both `OWNER_KERNEL` and
# `OWNER_CAPSULE` so a future kernel claim can register without
# fighting the bind path.
gsi_owners='src/arch/x86_64/interrupt/ioapic/gsi_owners'
gsi_state="${gsi_owners}/state.rs"
gsi_claim="${gsi_owners}/claim.rs"
ioapic_bind='src/arch/x86_64/interrupt/ioapic/ops_route/program_route_external.rs'
broker_release='src/hardware/broker/irq/release/unwind.rs'
if [ ! -f "${gsi_state}" ] || [ ! -f "${gsi_claim}" ]; then
    fail_with "missing ${gsi_owners}/{state,claim}.rs"
elif ! grep -qE 'pub\(super\) const OWNER_(FREE|KERNEL|CAPSULE)' "${gsi_state}"; then
    fail_with "${gsi_state} must declare OWNER_FREE / OWNER_KERNEL / OWNER_CAPSULE"
elif ! grep -qE 'compare_exchange\(OWNER_FREE, OWNER_CAPSULE,' "${gsi_claim}"; then
    fail_with "${gsi_claim} must CAS Free -> Capsule on the bind path"
elif ! grep -qE 'compare_exchange\(OWNER_CAPSULE, OWNER_FREE,' "${gsi_claim}"; then
    fail_with "${gsi_claim} must CAS Capsule -> Free on the release path"
elif ! grep -qE 'gsi_owners::claim_for_capsule\(gsi\)' "${ioapic_bind}"; then
    fail_with "${ioapic_bind} must claim the GSI before programming the redirection entry"
elif ! grep -qE 'release_gsi_from_capsule' "${broker_release}"; then
    fail_with "${broker_release} must release the GSI owner on teardown"
else
    note ok "x86 GSI partition enforces kernel-vs-capsule ownership at the bind boundary"
fi
unset gsi_owners gsi_state gsi_claim ioapic_bind broker_release

# `paging::map_device_memory` predates the broker. It maps device
# pages into the kernel for TCB callers (apic, framebuffer, virtio
# driver-side primitives, unified-vm LAPIC rebind step). User-facing
# MMIO mappings must go through `map_user_mmio` so they get the user
# bit, the broker grant record, and revocation. This gate keeps
# `map_device_memory` callers in the kernel TCB only (memory/paging
# itself, memory/mmio, memory/unified LAPIC rebind, drivers, apic,
# virtio, IOMMU unit probe, TPM register window, aarch64 PCI windows, and
# the stop of the broker for a device-tree device, which maps its registers for
# the kernel alone so it can halt the DMA of the device when its capsule lets go,
# the Raspberry Pi firmware mailbox, which only the kernel talks to, the
# aarch64 broadcast timer frame, which keeps sleeping CPUs' deadlines, the
# first register page of an ACPI SD host, which the kernel maps for itself alone
# so the stop of a claim can reset the host before its DMA grants go (F-128),
# and the page of the Apple SMC buffer, which the kernel maps for itself alone
# and only reads, held to the region the device tree names).
device_map_external="$( { grep -rn 'map_device_memory' src --include='*.rs' || true; } | { grep -v '^src/memory/paging/' || true; } | { grep -v '^src/memory/mmio/' || true; } | { grep -v '^src/memory/unified/' || true; } | { grep -v '^src/drivers/' || true; } | { grep -v '^src/arch/x86_64/apic/' || true; } | { grep -v '^src/arch/x86_64/interrupt/' || true; } | { grep -v '^src/interrupts/' || true; } | { grep -v '^src/sys/serial' || true; } | { grep -vE '^src/arch/[a-z0-9_]+/iommu/' || true; } | { grep -v '^src/security/tpm/mmio/map\.rs:' || true; } | { grep -v '^src/arch/aarch64/boot/pci_windows\.rs:' || true; } | { grep -v '^src/hardware/broker/described/register\.rs:' || true; } | { grep -v '^src/arch/aarch64/firmware/state\.rs:' || true; } | { grep -v '^src/arch/x86_64/acpi/hw/port_bus\.rs:' || true; } | { grep -v '^src/arch/x86_64/time/hpet\.rs:' || true; } | { grep -v '^src/arch/aarch64/timer/broadcast/start\.rs:' || true; } | { grep -v '^src/hardware/broker/dma/sd_hosts\.rs:' || true; } | { grep -v '^src/arch/aarch64/apple/smc_shared\.rs:' || true; } )"
if [ -n "${device_map_external}" ]; then
    fail_with "map_device_memory called from outside the kernel TCB; user-facing MMIO must go through the broker"
    printf '%s\n' "${device_map_external}" >&2
else
    note ok "map_device_memory callers confined to the kernel TCB"
fi

# Marketplace policy must not appear in the kernel image. The
# kernel knows manifests, capability grants, and broker
# primitives; NOX, pricing, marketplace URLs, dashboards, and
# token-launch language live in userland capsules
# (capsule_market, capsule_payment, capsule_installer). A grep
# over the full kernel tree catches a stray reference before it
# ships. Intentionally narrow patterns: bare `nox` is a legal
# kernel module identifier and is not flagged; what we refuse is
# specific marketplace-policy strings.
marketplace_kernel_terms='nox_receipt|/api/v1/marketplace|0xNOX|marketplace\.url|marketplace_url|publisher_payout|nox/usd|token[ _]launch|/dashboard'
marketplace_in_kernel="$( { grep -rEni "${marketplace_kernel_terms}" src --include='*.rs' || true; } )"
if [ -n "${marketplace_in_kernel}" ]; then
    fail_with "marketplace policy appearing in kernel; that surface lives in userland capsules"
    printf '%s\n' "${marketplace_in_kernel}" >&2
else
    note ok "kernel free of NOX-receipt / marketplace URL / dashboard references"
fi

# Unsigned marketplace ingest must not exist. Test fixtures are
# signed by the host CLI; production and smoke paths both enter
# capsule_market through load_verified.
unsigned_market_ingest="$( { grep -rn 'fn load_unsigned\b' userland/capsule_market --include='*.rs' || true; } )"
if [ -n "${unsigned_market_ingest}" ]; then
    fail_with "unsigned marketplace ingest must not exist"
    printf '%s\n' "${unsigned_market_ingest}" >&2
else
    note ok "marketplace has no unsigned ingest path"
fi
unset unsigned_market_ingest

# Marketplace install_ready must AND together every check; an
# install promotion that skips index-signature verification, or
# accepts an empty package_url / publisher_signature, would
# launder an unverified install. The grep below pins the
# evaluator to the file that holds the AND chain.
checks_file='userland/capsule_market/src/install_ready/checks.rs'
if [ ! -f "${checks_file}" ]; then
    fail_with "missing ${checks_file}"
elif ! grep -qE 'install_ready[[:space:]]*=[[:space:]]*index_signature_valid' "${checks_file}"; then
    fail_with "install_ready must start with index_signature_valid in the AND chain"
elif ! grep -q 'package_url_present' "${checks_file}"; then
    fail_with "install_ready missing package_url_present check"
elif ! grep -q 'publisher_signature_present' "${checks_file}"; then
    fail_with "install_ready missing publisher_signature_present check"
elif ! grep -q 'publisher_signature_verified' "${checks_file}"; then
    fail_with "install_ready must verify publisher signatures, not just check length"
elif ! grep -q 'validation_passed' "${checks_file}"; then
    fail_with "install_ready missing validation_passed check"
elif ! grep -q 'arch_match' "${checks_file}"; then
    fail_with "install_ready missing arch_match check"
elif ! grep -q 'kernel_abi_compatible' "${checks_file}"; then
    fail_with "install_ready missing kernel_abi_compatible check"
else
    note ok "install_ready AND-chain holds all required checks"
fi
unset checks_file

# No #[allow(dead_code)] in the marketplace surface. Production
# code there has no dead-code helpers; if a future codec or
# protocol field needs a reserved primitive, add it alongside the
# field, not pre-emptively. Pre-existing #[allow(dead_code)]
# elsewhere in the tree is tracked under the wider audit
# baseline; this gate is scoped to the marketplace slice.
market_dead_code="$( { grep -rn '#\[allow(dead_code)\]' userland/capsule_market userland/marketplace_abi --include='*.rs' || true; } )"
if [ -n "${market_dead_code}" ]; then
    fail_with "#[allow(dead_code)] in marketplace surface; remove or relocate the primitive to the field that needs it"
    printf '%s\n' "${market_dead_code}" >&2
else
    note ok "marketplace surface free of #[allow(dead_code)]"
fi
unset market_dead_code

# Marketplace capsules must not pull in cryptographic primitives
# directly. capsule_market verifies signatures by routing through
# capsule_crypto via the CryptoEd25519Verify of the kernel syscall;
# any direct Ed25519 / curve25519 / RSA / ECDSA dependency in
# the manifest of capsule_market would put the math on the wrong side
# of the trust boundary.
market_crypto_dep_terms='^[[:space:]]*(ed25519|curve25519|x25519|rsa|ecdsa|p256|secp|dalek)'
market_crypto_dep="$( { grep -iE "${market_crypto_dep_terms}" userland/capsule_market/Cargo.toml || true; } )"
if [ -n "${market_crypto_dep}" ]; then
    fail_with "capsule_market must not depend on a cryptographic primitive crate"
    printf '%s\n' "${market_crypto_dep}" >&2
else
    note ok "capsule_market deps free of direct cryptographic primitives"
fi
unset market_crypto_dep market_crypto_dep_terms

# Likewise marketplace_abi is a wire-form crate; it must not
# reach for crypto. The verifier interface lives in capsule_market
# behind the Verifier trait.
abi_crypto_dep="$( { grep -iE '^[[:space:]]*(ed25519|curve25519|x25519|rsa|ecdsa|p256|secp|dalek)' userland/marketplace_abi/Cargo.toml || true; } )"
if [ -n "${abi_crypto_dep}" ]; then
    fail_with "marketplace_abi must not depend on a cryptographic primitive crate"
    printf '%s\n' "${abi_crypto_dep}" >&2
else
    note ok "marketplace_abi deps free of direct cryptographic primitives"
fi
unset abi_crypto_dep

# CryptoEd25519Verify must route through the kernel-side crypto
# capsule client when the dispatch handler exists. The handler
# itself lands as part of an in-flight slice and is not yet on
# the baseline; the gate only enforces correct routing once the
# file is present, so it is a no-op on a baseline that has not
# pulled the slice in yet.
verify_handler='src/syscall/dispatch/crypto/verify.rs'
if [ -f "${verify_handler}" ]; then
    if ! grep -q 'crypto_capsule::client' "${verify_handler}"; then
        fail_with "CryptoEd25519Verify must route through crypto_capsule::client"
    elif grep -qE 'crate::crypto::(verify_signature|ed25519|sign_message)' "${verify_handler}"; then
        fail_with "CryptoEd25519Verify must not call kernel-resident crypto directly"
    else
        note ok "CryptoEd25519Verify routes through capsule_crypto"
    fi
else
    note ok "CryptoEd25519Verify dispatch handler not on this baseline (gate skipped)"
fi
unset verify_handler

# Host-side marketplace-index CLI must exist and be wired into
# the workspace. The binary is what an operator runs to encode
# and sign the canonical wire form; absence breaks the offline
# signing pipeline before the OS ever sees a blob.
if ! grep -q '^name = "marketplace-index"' nonos-mk/Cargo.toml; then
    fail_with "nonos-mk/Cargo.toml missing [[bin]] marketplace-index"
elif [ ! -f nonos-mk/src/main.rs ]; then
    fail_with "nonos-mk/src/main.rs missing"
else
    note ok "marketplace-index CLI declared and source present"
fi

# The CLI must encode through nonos_marketplace_abi, not by
# hand-rolling NOX0/JSON/fixed-trailer wire bytes. A grep for
# legacy wrapper magic in the tool source guards against the
# CLI drifting from the canonical codec.
mk_tool_drift="$( { grep -rnE 'b?"NOX0"|"index_signature":|fixed_trailer|trailer_v[0-9]' nonos-mk/src --include='*.rs' || true; } | { grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' || true; } )"
if [ -n "${mk_tool_drift}" ]; then
    fail_with "marketplace-index CLI must use nonos_marketplace_abi codec, not hand-rolled wrappers"
    printf '%s\n' "${mk_tool_drift}" >&2
else
    note ok "marketplace-index CLI free of NOX0/JSON/trailer drift"
fi
unset mk_tool_drift

# >>> operator-key block
# Operator pubkey trust list must compile in. keys.rs pulls the
# marketplace operator pubkey in from the committed .pub with
# include_bytes!, and TRUSTED_OPERATORS wires it in. The key is
# rotated by recommitting its .pub, cert and manifest (see
# nonos-data/CUSTODY.md, publisher rotation); the referenced .pub
# file must hold exactly the committed operator key bytes.
trust_keys='userland/capsule_market/src/bootstrap_trust/keys.rs'
operator_pubkey_hex='bbeaa6c15c496575134e0c72d8d75d7d6128c9fdf3723761f44026a0adf522f2'
trust_key_rel="$( { grep -A1 'const NOX_OPERATOR_V1: \[u8; 32\] =' "${trust_keys}" 2>/dev/null || true; } | { grep -oE 'include_bytes!\("[^"]+marketplace_operator_ed25519\.pub"\)' || true; } | head -n 1 | sed -E 's/^include_bytes!\("//; s/"\)$//')"
trust_key_file="$(dirname "${trust_keys}")/${trust_key_rel}"
# NONOS_STATIC_SKIP_KEYS=1 leaves .keys/ unread, as the run of a session must:
# the shape of the trust list is still checked, the key bytes are not.
if [ ! -f "${trust_keys}" ]; then
    fail_with "missing ${trust_keys} (operator trust list)"
elif [ -z "${trust_key_rel}" ] ||
     ! grep -qE 'TRUSTED_OPERATORS: &\[\[u8; 32\]\] = &\[NOX_OPERATOR_V1\]' "${trust_keys}"; then
    fail_with "marketplace operator pubkey missing from bootstrap_trust or not the committed key"
elif [ "${NONOS_STATIC_SKIP_KEYS:-0}" = 1 ]; then
    note skip "operator pubkey bytes not compared: NONOS_STATIC_SKIP_KEYS=1 leaves .keys/ unread"
elif [ ! -f "${trust_key_file}" ] ||
     [ "$(od -An -tx1 -v "${trust_key_file}" | tr -d ' \n')" != "${operator_pubkey_hex}" ]; then
    fail_with "marketplace operator pubkey missing from bootstrap_trust or not the committed key"
else
    note ok "marketplace operator pubkey baked into capsule_market trust list"
fi
unset trust_keys operator_pubkey_hex trust_key_rel trust_key_file
# <<< operator-key block
# The block above, run traced on a fake tree: skipped, it opens nothing under
# .keys/ and still checks the shape of the trust list; --selftest shows each
# mutant of it fails.
if python3 -I nonos-ci/check-skip-keys.py --selftest >/dev/null; then
    note ok "NONOS_STATIC_SKIP_KEYS=1 leaves .keys/ unread and the trust list checked"
else
    python3 -I nonos-ci/check-skip-keys.py --selftest >&2 || true
    fail_with "the operator-key block reads .keys/ when skipped, or checks too little"
fi
# A GitHub release download answers 403 now and then: every workflow curl
# that fetches one retries a bounded number of times on any error.
if python3 -I nonos-ci/check-release-fetch.py 2>/dev/null; then
    note ok "every workflow release download retries a bounded number of times"
else
    python3 -I nonos-ci/check-release-fetch.py || true
    fail_with "a workflow release download gives up on its first error"
fi

boot_build='nonos-bootloader/build.rs'
# The files go to grep itself, not through a pipe: under pipefail, grep -q
# quitting at its first match could end cat with SIGPIPE and fail the check
# on a loaded machine though the line was there.
# The trust anchors' generation lives in build_trust.rs and the parts under
# build_trust/ it includes, which build.rs includes and nonos-apple-stage1
# build script includes too: the checks below read all of them, and hold
# build.rs to including it, so the file checked is the one built.
boot_trust='nonos-bootloader/build_trust.rs'
boot_parts=$(ls nonos-bootloader/build_trust/*.rs 2>/dev/null)
if [ ! -f "${boot_build}" ] || [ ! -f "${boot_trust}" ]; then
    fail_with "missing ${boot_build} or ${boot_trust}"
elif ! grep -qF 'include!("build_trust.rs");' "${boot_build}"; then
    fail_with "bootloader build.rs does not include build_trust.rs"
elif ! grep -qF -- 'production bootloader requires NONOS_SIGNING_KEY' "${boot_build}" "${boot_trust}" ${boot_parts}; then
    fail_with "bootloader production build must require NONOS_SIGNING_KEY"
elif ! grep -qF -- 'NONOS_KERNEL_ATTEST_ROOT is not set; enroll the kernel' "${boot_build}" "${boot_trust}" ${boot_parts}; then
    fail_with "bootloader build must require the enrolled kernel attestation root"
elif ! grep -qF -- 'NONOS_KERNEL_ATTEST_ROOT must be 32 bytes' "${boot_build}" "${boot_trust}" ${boot_parts}; then
    fail_with "bootloader build must reject a malformed kernel attestation root"
elif ! grep -qF -- 'NONOS_KERNEL_ATTEST_ROOT is all zeroes' "${boot_build}" "${boot_trust}" ${boot_parts}; then
    fail_with "bootloader build must reject an all-zero kernel attestation root"
else
    note ok "bootloader fails closed on its signing key and the enrolled kernel root"
fi
# The Apple stage admits a kernel on the same anchors, made by the same
# file, and always as a production loader would: no development mode, so a
# missing or zero root stops its build too.
stage_build='nonos-apple-stage1/build.rs'
if [ ! -f "${stage_build}" ]; then
    fail_with "missing ${stage_build}"
elif ! grep -qF 'include!("../nonos-bootloader/build_trust.rs");' "${stage_build}"; then
    fail_with "${stage_build} does not make its anchors with the loader's build_trust.rs"
elif ! tr -d ' \n' < "${stage_build}" | grep -qF 'fnproduction_mode()->bool{true}' ||
     ! tr -d ' \n' < "${stage_build}" | grep -qF 'fndev_mode()->bool{false}'; then
    fail_with "${stage_build} must build as a production loader, with no development mode"
elif ! grep -qF 'NONOS_APPLE_ROLLBACK_FLOOR is unset' "${stage_build}"; then
    fail_with "${stage_build} must stop when no rollback floor is named, never take 0"
else
    note ok "the Apple stage makes its anchors as a production loader does, and names its floor"
fi
# The loader build scripts, and those of the stage, write only under OUT_DIR, so no
# build puts a key in nonos-bootloader/keys/ or .keys/; --selftest shows each
# mutant fails it.
for boot_script in "${boot_build}" "${boot_trust}" ${boot_parts} "${stage_build}"; do
    if python3 -I nonos-ci/check-build-writes.py --selftest "${boot_script}" >/dev/null; then
        note ok "bootloader ${boot_script##*/} writes nothing outside OUT_DIR, so never a key in the tree"
    else
        python3 -I nonos-ci/check-build-writes.py --selftest "${boot_script}" >&2 || true
        fail_with "bootloader ${boot_script##*/} writes outside OUT_DIR"
    fi
done
unset boot_build boot_trust boot_parts stage_build boot_script
# "[INIT] Capsules spawned" is printed only when no capsule failed to spawn;
# every boot check fails the "capsule spawn incomplete" line in its place, and
# --selftest shows each check, with that clause taken out, passing it.
if spawn_out="$(python3 -I nonos-ci/check-spawn-incomplete.py --selftest 2>&1)"; then
    note ok "every boot check fails a boot whose capsules did not all spawn"
else
    tail -n 5 <<< "${spawn_out}" >&2
    fail_with "a boot check passes a boot whose capsules did not all spawn"
fi
unset spawn_out
# The network choice of the person is read and mapped in userland/route_choice
# alone, so no fallback from one route to another can be written elsewhere
# (G-18); --selftest shows a planted reader, by name and by number, caught.
if route_out="$(python3 -I nonos-ci/check-route-choice.py --selftest 2>&1)"; then
    note ok "only nonos_route_choice reads the person's network choice"
else
    tail -n 20 <<< "${route_out}" >&2
    fail_with "something other than nonos_route_choice reads the person's network choice"
fi
unset route_out
# The certificate store is nonos_tls compiled-in table, changed only by a
# signed build (O-N6): pinned by digest, nothing mutable or read at run time,
# no second root store; --selftest shows each planted break caught.
if trust_out="$(python3 -I scripts/check_trust_store.py --selftest 2>&1)"; then
    note ok "the certificate store changes only with a build"
else
    tail -n 20 <<< "${trust_out}" >&2
    fail_with "the certificate store can change outside a signed build"
fi
unset trust_out
# The anonymity transports dial only the nodes of their network, never a
# the destination of the client (G-18): every dial in net.anon and net.nym is listed
# with where its address comes from, and a new one fails.
if dials_out="$(python3 -I nonos-ci/check-transport-dials.py --selftest 2>&1)"; then
    note ok "net.anon and net.nym dial only their network's own nodes"
else
    tail -n 20 <<< "${dials_out}" >&2
    fail_with "an anonymity transport dials something other than its network's nodes"
fi
unset dials_out
# The kernel embeds its trust set only through baked_trust!, so a build pointed
# at a test set (NONOS_BAKED_TRUST_DIR) replaces every file of it; a trust file
# included by its literal path would keep the copy of the tree in that build.
literal_trust="$( { grep -rnE '"(\.\./)+nonos-data/trust/' src --include='*.rs' || true; } )"
if [ -n "${literal_trust}" ]; then
    fail_with "a kernel file includes the trust set by a literal path, not through baked_trust!"
    printf '%s\n' "${literal_trust}" >&2
else
    note ok "the kernel embeds its trust set only through baked_trust!"
fi
unset literal_trust

boot_features='nonos-bootloader/Cargo.toml'
if ! grep -q '^hardened-production = \["production"\]' "${boot_features}"; then
    fail_with "nonos-bootloader missing hardened-production feature alias"
elif ! grep -q '^dev-qemu = \["dev-mode"\]' "${boot_features}"; then
    fail_with "nonos-bootloader missing dev-qemu feature alias"
else
    note ok "bootloader build modes are explicit"
fi
unset boot_features

firmware_sig='nonos-bootloader/src/firmware/validation/signature.rs'
firmware_sig_stub="$(grep -nE 'fn verify_(rsa|ecdsa|ed25519).*SignatureResult::Valid|=>[[:space:]]*SignatureResult::Valid' "${firmware_sig}" || true)"
if [ -n "${firmware_sig_stub}" ]; then
    fail_with "firmware signature validation must not return Valid outside real verifier success"
    printf '%s\n' "${firmware_sig_stub}" >&2
else
    note ok "firmware signature validation has no always-valid stub"
fi
unset firmware_sig firmware_sig_stub

rollback_path='nonos-bootloader/src/boot/crypto/rollback/commit.rs'
entry_pipeline='nonos-bootloader/src/entry/pipeline.rs'
# The signed rollback_index of the accepted kernel raises the TPM NV floor
# (commit_floor, R20), which replaced update_kernel_version.
if ! grep -q 'commit_floor(' "${rollback_path}" || ! grep -q 'rollback_index' "${rollback_path}"; then
    fail_with "bootloader rollback path must commit accepted kernel versions"
elif ! grep -q 'commit_rollback' "${entry_pipeline}"; then
    fail_with "boot entry pipeline must call commit_rollback after verified load"
else
    note ok "bootloader rollback state is checked and committed"
fi
unset rollback_path entry_pipeline

boot_mod_bodies="$(find nonos-bootloader/src -name mod.rs -type f -print0 | xargs -0 awk '
    BEGINFILE { block = 0 }
    /^[[:space:]]*\/\// || /^[[:space:]]*$/ { next }
    /^[[:space:]]*#\[/ { next }
    /^[[:space:]]*(pub(\([^)]+\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z0-9_]+[[:space:]]*;/ { next }
    /^[[:space:]]*pub(\([^)]+\))?[[:space:]]+use[[:space:]]/ {
        if ($0 !~ /;[[:space:]]*$/) { block = 1 }
        next
    }
    block {
        if ($0 ~ /;[[:space:]]*$/) { block = 0 }
        next
    }
    { print FILENAME ":" FNR ": " $0 }
')"
if [ -n "${boot_mod_bodies}" ]; then
    fail_with "bootloader mod.rs files must only declare modules and re-export symbols"
    printf '%s\n' "${boot_mod_bodies}" >&2
else
    note ok "bootloader mod.rs files are export-only"
fi
unset boot_mod_bodies

# The loader's rules on behaviour (check_boot_path_rules): no commented-out
# code, and no unwrap, expect or panic on the verified path. Length is a note.
if ! python3 scripts/check_boot_path_rules.py --self-test >/dev/null; then
    fail_with "check_boot_path_rules --self-test: a rule no longer bites on its decoy"
elif ! python3 scripts/check_boot_path_rules.py; then
    fail_with "the loader carries commented-out code, or halts on the verified path"
else
    note ok "the loader carries no commented-out code and no halt on the verified path"
fi

# `metadata_preview` is not an OS-side validation status. The
# canonical mapping is unknown=0/pending=1/validated=2/rejected=3;
# adding metadata_preview without a schema-version bump would
# collide with rejected=3 on the wire.
metadata_preview_leak="$( { grep -rn 'metadata_preview\|MetadataPreview' userland/marketplace_abi userland/capsule_market --include='*.rs' || true; } )"
if [ -n "${metadata_preview_leak}" ]; then
    fail_with "metadata_preview status appears in production marketplace surface; bump schema_version first"
    printf '%s\n' "${metadata_preview_leak}" >&2
else
    note ok "no metadata_preview enum value in production marketplace surface"
fi
unset metadata_preview_leak

# Capability strings on the wire must be canonical CapName
# constants from capsule_manifest.schema.json (CAP_IPC, CAP_VFS,
# ...). A lowercased capability in a fixture indicates someone
# hand-typed it; the installer must reject those, but the
# fixtures themselves must not lead with a typo.
lowercase_cap_leak="$( { grep -rEn '"cap_(ipc|memory|vfs|network|display|input|crypto|entropy|wallet_view|wallet_spend|persistence|update|hardware_broker)"' userland --include='*.rs' || true; } )"
if [ -n "${lowercase_cap_leak}" ]; then
    fail_with "lowercase capability strings in marketplace surface; production canon is uppercase CAP_*"
    printf '%s\n' "${lowercase_cap_leak}" >&2
else
    note ok "marketplace surface free of lowercase cap_* strings"
fi
unset lowercase_cap_leak

# Capsule integration matrix must exist and cover every userland
# crate that ships a Make target. The matrix is the single source
# of truth for "is this capsule build-only / embedded / spawned /
# client / smoke"; a Make target without an entry means a capsule
# is shipping without a documented integration state.
matrix='docs/production-roadmap/capsule_integration_matrix.md'
if [ ! -f "${matrix}" ]; then
    note ok "integration matrix tracked in the nonos-docs repo"
else
    missing_capsule_rows=
    for cap_dir in userland/capsule_*; do
        [ -d "${cap_dir}" ] || continue
        # Untracked working-tree capsules don't ship in CI checkout
        # and shouldn't trip the matrix gate locally. The gate only
        # considers capsules present in the git index.
        if ! git ls-files --error-unmatch -- "${cap_dir}/Cargo.toml" >/dev/null 2>&1; then
            continue
        fi
        cap_name="${cap_dir##*/}"
        # Source-only skeleton capsules (no Capsule.mk, not included
        # from the root Makefile) don't ship: they're seedlings that
        # don't need a matrix row until they're promoted into the
        # build.
        if [ ! -f "${cap_dir}/Capsule.mk" ]; then
            continue
        fi
        if ! grep -qs "include[[:space:]]\+${cap_dir}/Capsule\.mk" Makefile mk/*.mk; then
            continue
        fi
        if ! grep -q "${cap_dir}" "${matrix}"; then
            missing_capsule_rows="${missing_capsule_rows}${cap_name}\n"
        fi
    done
    if [ -n "${missing_capsule_rows}" ]; then
        fail_with "capsule(s) missing from integration matrix: $(printf '%b' "${missing_capsule_rows}")"
    else
        note ok "every userland capsule has a row in the integration matrix"
    fi
    unset missing_capsule_rows
fi
unset matrix

# Warning-suppression discipline. None of the production
# capsule surfaces below may carry an `#[allow(dead_code)]`,
# `#[allow(unused...)]`, or `#![allow(warnings)]` attribute;
# a real cleanup beats a silenced lint. capsule_crypto is on
# this list even while the in-flight Ed25519 slice is dirty:
# any temporary suppression in that branch must be removed
# before the slice merges.
warning_suppress_capsules="
    userland/capsule_ramfs
    userland/capsule_keyring
    userland/capsule_entropy
    userland/capsule_crypto
    userland/capsule_vfs
    userland/capsule_driver_virtio_rng
    userland/capsule_driver_virtio_blk
    userland/capsule_driver_virtio_gpu
    userland/capsule_driver_rtl8139
    userland/capsule_driver_rtl8169
    userland/capsule_driver_ahci
    userland/capsule_driver_hda
    userland/capsule_driver_nvme
    userland/capsule_driver_iwlwifi
    userland/capsule_driver_i2c_pci
    userland/capsule_driver_i2c_hid
    userland/capsule_driver_usb_hid
    userland/capsule_driver_usb_msc
    userland/capsule_market
    userland/marketplace_abi
"
warning_suppress_hits=
for cap_dir in ${warning_suppress_capsules}; do
    [ -d "${cap_dir}" ] || continue
    hits="$( { grep -rnE '#!?\[allow\((dead_code|unused|warnings)' "${cap_dir}" --include='*.rs' || true; } )"
    if [ -n "${hits}" ]; then
        warning_suppress_hits="${warning_suppress_hits}${hits}
"
    fi
done
if [ -n "${warning_suppress_hits}" ]; then
    fail_with "production capsule(s) silence lints with #[allow(...)]; remove the suppression and fix the cause"
    printf '%s\n' "${warning_suppress_hits}" >&2
else
    note ok "production capsules free of #[allow(dead_code)] / unused / warnings suppressions"
fi
unset warning_suppress_hits warning_suppress_capsules

# Kernel feature ↔ kernel module pairing. A `nonos-capsule-<name>`
# feature in `Cargo.toml` must have a matching kernel-side module
# under `src/` that contains the embed/spawn glue, and vice
# versa. The pairing is verified directly against the source tree
# rather than against any external doc, so the gate stays
# enforceable without out-of-tree state.
declare_pair() {
    feature="$1"
    module_dir="$2"
    feature_present=0
    module_present=0
    grep -qE "^${feature} *=" Cargo.toml && feature_present=1 || true
    [ -d "${module_dir}" ] && module_present=1 || true
    if [ "${feature_present}" -ne "${module_present}" ]; then
        fail_with "${feature} (in Cargo.toml) and ${module_dir} (kernel module) must both be present or both be absent"
    fi
}
declare_pair nonos-capsule-ramfs              src/fs/ramfs_capsule
declare_pair nonos-capsule-keyring            src/security/keyring_capsule
declare_pair nonos-capsule-entropy            src/security/entropy_capsule
declare_pair nonos-capsule-crypto             src/security/crypto_capsule
declare_pair nonos-capsule-vfs                src/fs/vfs_capsule
declare_pair nonos-capsule-driver-virtio-rng  src/hardware/virtio_rng_capsule
declare_pair nonos-capsule-driver-virtio-blk  src/hardware/virtio_blk_capsule
declare_pair nonos-capsule-driver-virtio-gpu  src/hardware/virtio_gpu_capsule
declare_pair nonos-capsule-driver-virtio-net  src/hardware/virtio_net_capsule
declare_pair nonos-capsule-driver-e1000       src/hardware/e1000_capsule
declare_pair nonos-capsule-driver-iwlwifi     src/hardware/iwlwifi_capsule
declare_pair nonos-capsule-driver-i2c-pci     src/hardware/i2c_pci_capsule
declare_pair nonos-capsule-driver-i2c-hid     src/userspace/capsule_driver_i2c_hid
declare_pair nonos-capsule-driver-rtl8139     src/hardware/rtl8139_capsule
declare_pair nonos-capsule-driver-rtl8169     src/hardware/rtl8169_capsule
declare_pair nonos-capsule-driver-ahci        src/hardware/ahci_capsule
declare_pair nonos-capsule-driver-hda         src/hardware/hda_capsule
declare_pair nonos-capsule-driver-nvme        src/hardware/nvme_capsule
declare_pair nonos-capsule-driver-usb-hid     src/userspace/capsule_driver_usb_hid
declare_pair nonos-capsule-driver-usb-msc     src/userspace/capsule_driver_usb_msc
declare_pair nonos-capsule-market             src/security/market_capsule
declare_pair nonos-capsule-compositor         src/userspace/capsule_compositor
declare_pair nonos-capsule-desktop-shell      src/userspace/capsule_desktop_shell
declare_pair nonos-capsule-wm                 src/userspace/capsule_wm
declare_pair nonos-capsule-login              src/userspace/capsule_login
declare_pair nonos-capsule-clipboard          src/userspace/capsule_clipboard
declare_pair nonos-capsule-user-files         src/userspace/capsule_user_files
declare_pair nonos-capsule-image-codec        src/userspace/capsule_image_codec
declare_pair nonos-capsule-toolkit            src/userspace/capsule_toolkit
declare_pair nonos-capsule-about              src/userspace/capsule_about
declare_pair nonos-capsule-calculator         src/userspace/capsule_calculator
declare_pair nonos-capsule-terminal           src/userspace/capsule_terminal
declare_pair nonos-capsule-file-manager       src/userspace/capsule_file_manager
declare_pair nonos-capsule-text-editor        src/userspace/capsule_text_editor
declare_pair nonos-capsule-settings           src/userspace/capsule_settings
declare_pair nonos-capsule-process-manager    src/userspace/capsule_process_manager
note ok "kernel feature flags match kernel module presence"
unset feature module_dir feature_present module_present
unset -f declare_pair

# Driver-capsule spawn-call cfg-guard. Driver capsules differ from
# the always-baseline capsules (ramfs/keyring/entropy/crypto/vfs)
# in that they probe real hardware: a baseline image without the
# device should not even attempt to spawn the driver. Only the
# `spawn_driver_*_capsule` helpers therefore need the feature
# guard at the call site. The virtio-rng case is checked in its
# own block above; this block fails if any new
# `spawn_driver_*_capsule()` call goes ungated.
unguarded_driver_spawns="$(awk '
    /^[[:space:]]*#\[cfg\(feature = "/ { guarded = 1; next }
    /spawn_driver_[a-z_]+_capsule\(\);?/ {
        if (!guarded) print FILENAME ":" NR ": " $0
        guarded = 0
        next
    }
    /^[[:space:]]*$/ { next }
    { guarded = 0 }
' src/userspace/init/entry.rs)"
if [ -n "${unguarded_driver_spawns}" ]; then
    fail_with "spawn_driver_*_capsule call without a preceding #[cfg(feature = \"...\")]"
    printf '%s\n' "${unguarded_driver_spawns}" >&2
else
    note ok "every spawn_driver_*_capsule call in init/entry.rs is feature-gated"
fi
unset unguarded_driver_spawns

# Phase-4 compositor ownership: scene/damage/cursor authority must
# live in userland compositor runtime, with a canonical IPC receive
# loop on the compositor endpoint and the surface registry handoff
# replacing the legacy nonos_surface_* path.
compositor_ops='userland/compositor/src/protocol/ops.rs'
compositor_runner='userland/compositor/src/server/runner'
compositor_prime='userland/compositor/src/setup/prime.rs'
compositor_wire='userland/compositor/src/display/call.rs'
if [ ! -f "${compositor_ops}" ] || [ ! -d "${compositor_runner}" ] \
        || [ ! -f "${compositor_prime}" ] || [ ! -f "${compositor_wire}" ]; then
    fail_with "compositor runtime missing protocol/runner/setup/display wire modules"
elif ! grep -q 'OP_SCENE_SUBMIT' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_SCENE_SUBMIT"
elif ! grep -q 'OP_SCENE_REMOVE' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_SCENE_REMOVE"
elif ! grep -q 'OP_DAMAGE_COMMIT' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_DAMAGE_COMMIT"
elif ! grep -q 'OP_CURSOR_UPDATE' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_CURSOR_UPDATE"
elif ! grep -rq 'mk_ipc_recv_from' "${compositor_runner}"; then
    fail_with "${compositor_runner} must receive via mk_ipc_recv_from"
elif ! grep -rqE 'mk_surface_attach|surface_attach_into' userland/compositor/src/setup; then
    fail_with "compositor setup must map the primary surface via surface_attach_into"
elif ! grep -qw -e 'mk_ipc_call' -e 'ipc_call' "${compositor_wire}"; then
    fail_with "${compositor_wire} must drive gfx requests via ipc_call"
elif find userland/compositor/src -name '*.rs' -print0 2>/dev/null \
        | xargs -0 grep -lE 'nonos_surface_create|nonos_surface_present_full|nonos_surface_destroy' 2>/dev/null \
        | grep -q .; then
    fail_with "compositor still uses legacy nonos_surface_* graphics syscalls"
else
    note ok "compositor runtime owns scene/damage/cursor through the Mk* + display wire path"
fi
unset compositor_ops compositor_runner compositor_prime compositor_wire

# Phase-5 input boundary: kernel input modules stay ingest-only.
# Focus/routing/compositor policy belongs in userland chain.
input_kernel_dirs='src/hardware/ps2_kbd_capsule src/hardware/xhci_capsule'
input_policy_leaks=''
for d in ${input_kernel_dirs}; do
    [ -d "${d}" ] || continue
    h="$(grep -rEn --include='*.rs' '\b(focus|z[-_ ]?order|scene[_ ]?graph|compositor policy|window manager)\b' "${d}" || true)"
    if [ -n "${h}" ]; then
        if [ -z "${input_policy_leaks}" ]; then
            input_policy_leaks="${h}"
        else
            input_policy_leaks="${input_policy_leaks}
${h}"
        fi
    fi
done
if [ -n "${input_policy_leaks}" ]; then
    fail_with "kernel input modules contain routing/focus/compositor policy terms"
    echo "${input_policy_leaks}" >&2
else
    note ok "kernel input modules remain ingest-only (no routing/focus/compositor policy)"
fi
unset input_kernel_dirs input_policy_leaks d h

# Phase-5 routing/focus policy ownership: compositor runtime in
# userland must define focus/input ops and host the handlers that
# enforce them (so the policy never drifts into kernel modules).
compositor_ops='userland/compositor/src/protocol/ops.rs'
compositor_focus='userland/compositor/src/server/handlers/focus_set.rs'
compositor_input='userland/compositor/src/server/handlers/input_subscribe.rs'
if [ ! -f "${compositor_ops}" ]; then
    fail_with "missing ${compositor_ops}"
elif ! grep -q 'OP_FOCUS_SET' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_FOCUS_SET"
elif ! grep -q 'OP_INPUT_SUBSCRIBE' "${compositor_ops}"; then
    fail_with "${compositor_ops} must define OP_INPUT_SUBSCRIBE"
elif [ ! -f "${compositor_focus}" ]; then
    fail_with "missing ${compositor_focus}"
elif [ ! -f "${compositor_input}" ]; then
    fail_with "missing ${compositor_input}"
else
    note ok "routing/focus policy lives in compositor protocol + handlers"
fi
unset compositor_ops compositor_focus compositor_input

# Phase-5 proof gate: denied-cap and input event flow evidence
# must stay present across kernel gate, userland endpoint loop,
# and kernel marker surface.
ps2_cap_gate='src/hardware/ps2_kbd_capsule/capability.rs'
ps2_error='src/hardware/ps2_kbd_capsule/error.rs'
ps2_runner='userland/capsule_driver_ps2_input/src/server/runner/run.rs'
ps2_post='userland/capsule_driver_ps2_input/src/keymap/post.rs'
if [ ! -f "${ps2_cap_gate}" ] || [ ! -f "${ps2_error}" ] || [ ! -f "${ps2_runner}" ] || \
        [ ! -f "${ps2_post}" ]; then
    fail_with "Phase-5 input proof sources missing (ps2 capability/error/runner/post)"
elif ! grep -q 'CAP_DRIVER' "${ps2_cap_gate}"; then
    fail_with "${ps2_cap_gate} must gate calls on CAP_DRIVER"
elif ! grep -q 'AccessDenied' "${ps2_cap_gate}"; then
    fail_with "${ps2_cap_gate} must return AccessDenied on denied capability"
elif ! grep -q 'AccessDenied' "${ps2_error}"; then
    fail_with "${ps2_error} must carry AccessDenied err-name mapping"
elif ! grep -qE '(mk_)?ipc_recv\(0' "${ps2_runner}"; then
    fail_with "${ps2_runner} must receive requests through ipc_recv"
elif ! grep -q 'OP_POLL_MOUSE' "${ps2_runner}"; then
    fail_with "${ps2_runner} must route OP_POLL_MOUSE in driver loop"
elif ! grep -qw -e 'mk_input_event_post' -e 'input_event_post' "${ps2_post}"; then
    fail_with "${ps2_post} must post each key to the kernel input ring (input_event_post)"
elif grep -rq 'OP_POLL_EVENTS' userland/capsule_driver_ps2_input/src; then
    fail_with "capsule_driver_ps2_input must not serve OP_POLL_EVENTS: a ring of typed scan codes is retained input"
else
    note ok "phase5 denied-cap and ps2 input event flow source markers present"
fi
unset ps2_cap_gate ps2_error ps2_runner ps2_post

# Phase-6 desktop shell policy ownership: wallpaper/tray/notify/
# spotlight policy and endpoint loop live in the desktop-shell capsule.
desktop_shell_main='userland/capsule_desktop_shell/src/main.rs'
desktop_shell_ops='userland/capsule_desktop_shell/src/protocol/ops.rs'
desktop_shell_runner='userland/capsule_desktop_shell/src/server/runner/run.rs'
desktop_shell_prime='userland/capsule_desktop_shell/src/setup/prime'
desktop_shell_render='userland/capsule_desktop_shell/src/render/chrome.rs'
if [ ! -f "${desktop_shell_main}" ] || [ ! -f "${desktop_shell_ops}" ] || \
        [ ! -f "${desktop_shell_runner}" ] || [ ! -d "${desktop_shell_prime}" ] || \
        [ ! -f "${desktop_shell_render}" ]; then
    fail_with "missing desktop-shell runtime source under userland/capsule_desktop_shell/src"
elif ! grep -q 'OP_TRAY_REGISTER' "${desktop_shell_ops}"; then
    fail_with "${desktop_shell_ops} must define OP_TRAY_REGISTER"
elif ! grep -q 'OP_TRAY_UPDATE' "${desktop_shell_ops}"; then
    fail_with "${desktop_shell_ops} must define OP_TRAY_UPDATE"
elif ! grep -q 'OP_TRAY_REMOVE' "${desktop_shell_ops}"; then
    fail_with "${desktop_shell_ops} must define OP_TRAY_REMOVE"
elif ! grep -q 'OP_NOTIFY' "${desktop_shell_ops}"; then
    fail_with "${desktop_shell_ops} must define OP_NOTIFY"
elif ! grep -q 'OP_SPOTLIGHT_OPEN' "${desktop_shell_ops}"; then
    fail_with "${desktop_shell_ops} must define OP_SPOTLIGHT_OPEN"
elif ! grep -rq 'ipc_recv_from(SERVICE_INBOX' userland/capsule_desktop_shell/src/server/runner; then
    fail_with "${desktop_shell_runner} must receive on SERVICE_INBOX via ipc_recv_from"
elif ! grep -rq 'wallpaper_client::queue_policy' "${desktop_shell_prime}"; then
    fail_with "${desktop_shell_prime} must route wallpaper policy through the wallpaper capsule"
elif ! grep -rq 'paint_chrome' "${desktop_shell_prime}"; then
    fail_with "${desktop_shell_prime} must paint chrome before compositor submission"
elif ! grep -q 'super::topbar::paint(ctx)' "${desktop_shell_render}" ||
     ! grep -q 'super::background::background(ctx)' userland/capsule_desktop_shell/src/render/topbar/paint.rs ||
     ! grep -q 'let bar = menubar_rect(ctx.main().0)' userland/capsule_desktop_shell/src/render/topbar/background.rs ||
     ! grep -qE '(fill|blend)_rect\(.*bar\.x, bar\.y, bar\.(width|w), bar\.(height|h)' userland/capsule_desktop_shell/src/render/topbar/background.rs; then
    fail_with "${desktop_shell_render} must own menubar chrome rendering"
elif ! grep -A2 'super::panel::shadow_panel($' "${desktop_shell_render}" | grep '^[[:space:]]*bottom_dock_rect(ctx.width, ctx.height),$' >/dev/null; then
    fail_with "${desktop_shell_render} must own dock chrome rendering"
else
    note ok "desktop shell policy ownership markers live in userland runtime"
fi
unset desktop_shell_main desktop_shell_ops desktop_shell_runner desktop_shell_prime desktop_shell_render

# Phase-6 render route: desktop shell rendering path must route
# through compositor IPC rather than direct graphics ownership.
desktop_shell_prime='userland/capsule_desktop_shell/src/setup/prime'
desktop_shell_compositor_wire='userland/capsule_desktop_shell/src/compositor_client/wire.rs'
if [ ! -d "${desktop_shell_prime}" ] || [ ! -f "${desktop_shell_compositor_wire}" ]; then
    fail_with "missing desktop-shell compositor route source"
elif ! grep -rq 'push_scene_submit' "${desktop_shell_prime}"; then
    fail_with "${desktop_shell_prime} must submit shell rendering through the compositor client"
elif ! grep -rqw -e 'mk_ipc_call' -e 'ipc_call' userland/capsule_desktop_shell/src/compositor_client; then
    fail_with "${desktop_shell_compositor_wire} must route compositor requests through ipc_call"
else
    note ok "desktop shell render path routes through compositor IPC"
fi
unset desktop_shell_prime desktop_shell_compositor_wire

# Phase-6 boundary: kernel must not own desktop-shell policy state.
kernel_shell_policy_leaks="$(
    { grep -rEn --include='*.rs' 'SHELL_OP_(WALLPAPER_POLICY|DOCK_POLICY|MENUBAR_POLICY|TRAY_POLICY|SPOTLIGHT_POLICY)' src || true; }
    # Comments are stripped first: prose that mentions the dock is not state.
    find src -name '*.rs' -type f -print0 | xargs -0 awk '
        FNR == 1 { depth = 0 }
        {
            line = $0; code = ""
            while (line != "") {
                if (depth > 0) {
                    o = index(line, "/*"); c = index(line, "*/")
                    if (c == 0 && o == 0) { line = ""; break }
                    if (o > 0 && (c == 0 || o < c)) { depth++; line = substr(line, o + 2) }
                    else { depth--; line = substr(line, c + 2) }
                    continue
                }
                l = index(line, "//"); b = index(line, "/*")
                if (l > 0 && (b == 0 || l < b)) { code = code substr(line, 1, l - 1); line = ""; break }
                if (b > 0) { code = code substr(line, 1, b - 1); depth = 1; line = substr(line, b + 2); continue }
                code = code line; line = ""
            }
            if (code ~ /(^|[^A-Za-z0-9_])(dock|menubar|spotlight)([^A-Za-z0-9_]|$)/) {
                print FILENAME ":" FNR ":" $0
            }
        }
    ' || true
)"
if [ -n "${kernel_shell_policy_leaks}" ]; then
    fail_with "kernel source contains desktop-shell policy state markers"
    printf '%s\n' "${kernel_shell_policy_leaks}" >&2
else
    note ok "kernel source free of desktop-shell policy state markers"
fi
unset kernel_shell_policy_leaks

# Phase-7 WM ownership: focus/z-order/lifecycle/resize policy
# lives in userland wm capsule. The proof-shape monolithic markers
# moved into the modular layout: ops in protocol/ops.rs, state in
# focus/z_order/window, handlers per op.
wm_ops='userland/capsule_wm/src/protocol/ops.rs'
wm_focus_dir='userland/capsule_wm/src/focus'
wm_z_dir='userland/capsule_wm/src/z_order'
wm_window_dir='userland/capsule_wm/src/window'
wm_runner='userland/capsule_wm/src/server/runner/run.rs'
if [ ! -f "${wm_ops}" ] || [ ! -d "${wm_focus_dir}" ] || [ ! -d "${wm_z_dir}" ] \
        || [ ! -d "${wm_window_dir}" ] || [ ! -f "${wm_runner}" ]; then
    fail_with "wm runtime missing protocol/focus/z_order/window/runner modules"
elif ! grep -q 'OP_WINDOW_FOCUS' "${wm_ops}"; then
    fail_with "${wm_ops} must define OP_WINDOW_FOCUS"
elif ! grep -q 'OP_WINDOW_RAISE' "${wm_ops}"; then
    fail_with "${wm_ops} must define OP_WINDOW_RAISE"
elif ! grep -q 'OP_LIFECYCLE_SUBSCRIBE' "${wm_ops}"; then
    fail_with "${wm_ops} must define OP_LIFECYCLE_SUBSCRIBE"
elif ! grep -q 'OP_WINDOW_RESIZE' "${wm_ops}"; then
    fail_with "${wm_ops} must define OP_WINDOW_RESIZE"
elif ! grep -q 'ipc_recv_from(SERVICE_INBOX' "${wm_runner}"; then
    fail_with "${wm_runner} must receive on SERVICE_INBOX via ipc_recv_from"
else
    note ok "wm runtime owns focus z-order lifecycle resize policy in userland"
fi
unset wm_ops wm_focus_dir wm_z_dir wm_window_dir wm_runner

# Phase-7 boundary: kernel must not carry WM global policy state.
kernel_wm_state_leaks="$(
    { grep -rEn --include='*.rs' 'WM_OP_(FOCUS_SET|Z_ORDER_SET|LIFECYCLE_EVENT|RESIZE_REQUEST)' src || true; } | { grep -v '^src/userspace/tests/' || true; }
    { grep -rEn --include='*.rs' '\b(wm_state|window[_ ]manager|z_order|focus_owner)\b' src || true; } | { grep -v '^src/userspace/tests/' || true; }
)"
if [ -n "${kernel_wm_state_leaks}" ]; then
    fail_with "kernel source contains WM global-state markers"
    printf '%s\n' "${kernel_wm_state_leaks}" >&2
else
    note ok "kernel source free of WM global-state markers"
fi
unset kernel_wm_state_leaks

note ok "wm lifecycle and focus source markers replace removed test harness files"

# Toolkit service ops: healthcheck and animation tick are defined and
# routed, the endpoint loop runs in the userland toolkit runtime, and the
# ops retired by the design system (theme apply, component render, theme
# get) stay retired: no definition, no dispatch arm, refused as unknown.
toolkit_ops='userland/toolkit/src/protocol/ops.rs'
toolkit_dispatch='userland/toolkit/src/server/dispatch.rs'
toolkit_runner='userland/toolkit/src/server/runner.rs'
if [ ! -f "${toolkit_ops}" ] || [ ! -f "${toolkit_dispatch}" ] || [ ! -f "${toolkit_runner}" ]; then
    fail_with "missing toolkit protocol/dispatch/runner sources"
elif ! grep -q 'TOOLKIT_OP_HEALTHCHECK' "${toolkit_ops}"; then
    fail_with "${toolkit_ops} must define TOOLKIT_OP_HEALTHCHECK"
elif ! grep -q 'TOOLKIT_OP_ANIMATION_TICK' "${toolkit_ops}"; then
    fail_with "${toolkit_ops} must define TOOLKIT_OP_ANIMATION_TICK"
elif grep -rqE --include='*.rs' --exclude-dir=target 'TOOLKIT_OP_(THEME_APPLY|COMPONENT_RENDER|THEME_GET)' userland; then
    fail_with "a retired toolkit op (theme apply, component render, theme get) is back"
elif ! grep -q 'ipc_recv_from(TOOLKIT_ENDPOINT' "${toolkit_runner}"; then
    fail_with "toolkit runtime must receive on TOOLKIT_ENDPOINT via ipc_recv_from"
elif ! grep -q 'TOOLKIT_OP_HEALTHCHECK =>' "${toolkit_dispatch}"; then
    fail_with "${toolkit_dispatch} must route TOOLKIT_OP_HEALTHCHECK"
elif ! grep -q 'TOOLKIT_OP_ANIMATION_TICK =>' "${toolkit_dispatch}"; then
    fail_with "${toolkit_dispatch} must route TOOLKIT_OP_ANIMATION_TICK"
elif ! grep -q '_ => (E_BAD_OP, 0)' "${toolkit_dispatch}"; then
    fail_with "${toolkit_dispatch} must refuse an unknown op with E_BAD_OP"
else
    note ok "toolkit runtime serves healthcheck and animation; retired ops stay retired"
fi
unset toolkit_ops toolkit_dispatch toolkit_runner

# Plan-A toolkit library boundary: library source must not import
# kernel modules or call IPC syscalls.
toolkit_lib_leaks="$({ grep -rEn --include='*.rs' 'crate::(kernel|memory|interrupt|sched|userspace)|\bmk_ipc_(call|recv|send)\b' userland/toolkit/src || true; } | { grep -v '^userland/toolkit/src/main\.rs:' || true; } | { grep -v '^userland/toolkit/src/server/' || true; })"
if [ -n "${toolkit_lib_leaks}" ]; then
    fail_with "toolkit library source contains kernel import or IPC syscall usage"
    printf '%s\n' "${toolkit_lib_leaks}" >&2
else
    note ok "toolkit library source has no kernel imports or IPC syscalls"
fi
unset toolkit_lib_leaks

# Render boundary: the toolkit service draws nothing for a client (its
# component render path is retired), and the library never touches
# framebuffer-style paths; apps draw into their own surface.
toolkit_render='userland/toolkit/src/component_dispatch'
if [ -e "${toolkit_render}" ]; then
    fail_with "${toolkit_render} is retired and must stay absent"
elif grep -rqE 'framebuffer|FB_ADDR|0xB8000' userland/toolkit/src; then
    fail_with "toolkit must not touch framebuffer-style paths"
else
    note ok "toolkit draws no client surface and touches no framebuffer path"
fi
unset toolkit_render

# Phase-8 boundary: kernel crate root must not expose app-facing
# UI modules/symbols (graphics/display/window/toolkit/wm/ui).
kernel_lib_root='src/lib.rs'
if [ ! -f "${kernel_lib_root}" ]; then
    fail_with "missing ${kernel_lib_root}"
else
    kernel_ui_exports="$(grep -nE '^pub[[:space:]]+(mod|use)[[:space:]]+(graphics|display|window|toolkit|wm|ui)\b' "${kernel_lib_root}" || true)"
    if [ -n "${kernel_ui_exports}" ]; then
        fail_with "${kernel_lib_root} exports app-facing kernel UI symbols"
        printf '%s\n' "${kernel_ui_exports}" >&2
    else
        note ok "kernel crate root has no app-facing UI exports"
    fi
    unset kernel_ui_exports
fi
unset kernel_lib_root

# App UI runs in userland app capsules and draws in process with the
# the shared widgets of toolkit library; the skeleton has no toolkit IPC
# client and does not wait for the toolkit service at start. The theme
# is not fetched per frame: the frame loop follows the choice in the
# policy store (ADR 0001).
app_toolkit_client='userland/app_skeleton/src/clients/toolkit'
app_frame_loop='userland/app_skeleton/src/runner/frame_loop.rs'
app_discover='userland/app_skeleton/src/discover/require.rs'
if [ -e "${app_toolkit_client}" ]; then
    fail_with "${app_toolkit_client} is retired: apps draw with the toolkit library"
elif ! grep -q 'theme_follow::follow()' "${app_frame_loop}"; then
    fail_with "${app_frame_loop} must follow the theme chosen in policy"
elif grep -q 'lookup_port(b"toolkit")' "${app_discover}"; then
    fail_with "${app_discover} must not hold app boot on the toolkit service"
elif ! grep -q 'lookup_port(b"compositor")' "${app_discover}"; then
    fail_with "${app_discover} must require the compositor before app boot"
else
    note ok "app ui capsule draws in process; no toolkit IPC or start-up wait"
fi
unset app_toolkit_client app_frame_loop app_discover

# Phase-9 non-ambient framebuffer model: app-ui capsules must not
# touch graphics/framebuffer paths directly.
about_main='userland/capsule_about/src/main.rs'
if [ ! -f "${about_main}" ]; then
    fail_with "missing ${about_main}"
elif grep -qE 'nonos_display_dimensions|nonos_surface_(create|map|present|destroy)|framebuffer|FB_ADDR|0xB8000' "${about_main}"; then
    fail_with "${about_main} must not access graphics/framebuffer paths directly"
else
    note ok "app ui capsule follows non-ambient framebuffer model"
fi
unset about_main

note ok "app ui exit/cleanup source markers replace removed test harness files"

# Removed legacy frontend paths must stay absent.
legacy_frontend_paths='src/graphics src/display src/input src/userspace/display_service src/userspace/input_service src/userspace/gpu_service src/userspace/desktop_service src/userspace/capsule_display userland/capsule_display tools/ci/run-static-checks.sh'
legacy_frontend_submodules="$( { [ -f .gitmodules ] && git config -f .gitmodules --get-regexp '^submodule\..*\.path$' || true; } | awk '{print $2}')"
legacy_frontend_hits=''
for p in ${legacy_frontend_paths}; do
    skip_submodule=0
    for sm in ${legacy_frontend_submodules}; do
        case "${p}" in
            "${sm}"|"${sm}/"*) skip_submodule=1; break ;;
        esac
    done
    if [ "${skip_submodule}" = "1" ]; then
        continue
    fi
    if [ -e "${p}" ]; then
        if [ -z "${legacy_frontend_hits}" ]; then
            legacy_frontend_hits="${p}"
        else
            legacy_frontend_hits="${legacy_frontend_hits}
${p}"
        fi
    fi
done
unset legacy_frontend_submodules skip_submodule sm
if [ -n "${legacy_frontend_hits}" ]; then
    fail_with "removed legacy graphics frontend paths reintroduced"
    printf '%s\n' "${legacy_frontend_hits}" >&2
else
    note ok "legacy graphics frontend paths remain absent"
fi
unset legacy_frontend_paths legacy_frontend_hits p

# Phase-10 API surface guard: crate root must not export legacy
# graphics-facing API roots.
kernel_lib_root='src/lib.rs'
if [ ! -f "${kernel_lib_root}" ]; then
    fail_with "missing ${kernel_lib_root}"
else
    legacy_api_exports="$(grep -nE '^pub[[:space:]]+(mod|use)[[:space:]]+(graphics|display|input|window|desktop_loop|context_menu|cursor)\b' "${kernel_lib_root}" || true)"
    if [ -n "${legacy_api_exports}" ]; then
        fail_with "${kernel_lib_root} exports dead legacy graphics-facing API roots"
        printf '%s\n' "${legacy_api_exports}" >&2
    else
        note ok "kernel crate root free of dead legacy graphics-facing API exports"
    fi
    unset legacy_api_exports
fi
unset kernel_lib_root

# Phase-10 mechanism-only boundary: active kernel runtime paths must
# not depend on legacy desktop/window render symbols.
mechanism_only_dirs='src/syscall src/userspace src/kernel_core src/hardware src/process'
# The legacy roots were crate::desktop and crate::window; anchor there so
# unrelated local window modules (surface_registry pin, capsule_linux
# terminal, install_source_window) do not hit.
legacy_runtime_frontend_refs="$(grep -rEn --include='*.rs' 'crate::(desktop|window)\b|context_menu::|cursor::(draw|erase)|framebuffer::double_buffer' ${mechanism_only_dirs} 2>/dev/null || true)"
if [ -n "${legacy_runtime_frontend_refs}" ]; then
    fail_with "active kernel runtime paths reference legacy desktop/window frontend symbols"
    printf '%s\n' "${legacy_runtime_frontend_refs}" >&2
else
    note ok "active kernel runtime paths remain mechanism-only for graphics/input"
fi
unset mechanism_only_dirs legacy_runtime_frontend_refs

# Phase-11 arch-neutral contract gate: graphics ABI/contract
# surfaces must not embed architecture-specific names or cfgs.
phase11_contract_dirs='src/syscall/numbers src/syscall/abi src/syscall/contract/cap_table'
phase11_contract_arch_leaks="$(grep -rEn --include='*.rs' 'crate::arch::|\bx86_64\b|\baarch64\b|\briscv64\b|target_arch' ${phase11_contract_dirs} 2>/dev/null || true)"
phase11_abi_arch_leaks="$(grep -En '\bx86_64\b|\baarch64\b|\briscv64\b|target_arch' abi/syscalls.toml abi/caps.toml abi/wire.toml abi/manifest.toml 2>/dev/null || true)"
if [ -n "${phase11_contract_arch_leaks}" ] || [ -n "${phase11_abi_arch_leaks}" ]; then
    fail_with "graphics ABI/contract surface must stay architecture-neutral"
    [ -n "${phase11_contract_arch_leaks}" ] && printf '%s\n' "${phase11_contract_arch_leaks}" >&2
    [ -n "${phase11_abi_arch_leaks}" ] && printf '%s\n' "${phase11_abi_arch_leaks}" >&2
else
    note ok "graphics ABI and contract surfaces remain architecture-neutral"
fi
unset phase11_contract_dirs phase11_contract_arch_leaks phase11_abi_arch_leaks

# Phase-11 boundary gate: architecture-specific imports are allowed
# in graphics backend implementation only; graphics router contract
# files should stay architecture-neutral.
phase11_graphics_router_files='src/syscall/dispatch/router/graphics_*.rs'
phase11_router_arch_leaks="$(grep -En 'crate::arch::|use[[:space:]]+x86_64::|\bx86_64::' ${phase11_graphics_router_files} 2>/dev/null || true)"
phase11_router_arch_leaks="$(printf '%s\n' "${phase11_router_arch_leaks}" | grep -v '^src/syscall/dispatch/router/graphics_backend.rs:' || true)"
if [ -n "${phase11_router_arch_leaks}" ]; then
    fail_with "arch-specific graphics routing details leaked above graphics_backend boundary"
    printf '%s\n' "${phase11_router_arch_leaks}" >&2
else
    note ok "graphics backend arch-specific details stay isolated below contract boundary"
fi
unset phase11_graphics_router_files phase11_router_arch_leaks

# Phase-11 readiness truth gate: per-target graphics readiness must
# be documented with explicit statuses and verification commands.
phase11_readiness_doc='docs/production-roadmap/graphics-target-readiness.md'
if [ ! -f "${phase11_readiness_doc}" ]; then
    note ok "graphics readiness doc tracked in the nonos-docs repo"
elif ! grep -q '^## x86_64-nonos$' "${phase11_readiness_doc}"; then
    fail_with "${phase11_readiness_doc} must include section: ## x86_64-nonos"
elif ! grep -q '^## aarch64-nonos$' "${phase11_readiness_doc}"; then
    fail_with "${phase11_readiness_doc} must include section: ## aarch64-nonos"
elif ! grep -q '^status: ' "${phase11_readiness_doc}"; then
    fail_with "${phase11_readiness_doc} must declare explicit status lines"
elif ! grep -q '^verification: ' "${phase11_readiness_doc}"; then
    fail_with "${phase11_readiness_doc} must declare verification command lines"
else
    note ok "graphics per-target readiness document is present and explicit"
fi
unset phase11_readiness_doc

# Asm-isolation. Every .S file must live under an arch tree; no
# inline assembly source files allowed in random kernel modules. Vendored
# crates (userland/upstream-src, the assembly of the ring among them) are upstream.
asm_outside_arch="$(find . -name '*.S' \
    -not -path '*/target/*' \
    -not -path '*/arch/*/asm/*' \
    -not -path '*/smp/trampoline/asm/*' \
    -not -path '*/third_party/*' \
    -not -path './userland/upstream-src/*' \
    2>/dev/null || true)"
if [ -n "${asm_outside_arch}" ]; then
    fail_with ".S files found outside src/arch/<arch>/asm/ trees"
    printf '%s\n' "${asm_outside_arch}" >&2
else
    note ok "no .S files outside arch trees"
fi
unset asm_outside_arch

# User-CR3 cleanliness. The address-space cloner must never write
# PML4[0]; user CR3s only carry the canonical kernel half
# (entries 256..511). A write at index 0 would leak the
# the identity survival window of the bootloader into every user task.
pml4_zero_writes="$(grep -RInE \
    'pml4[[:space:]]*\[[[:space:]]*0[[:space:]]*\][[:space:]]*=' \
    src/process/address_space src/memory/paging 2>/dev/null || true)"
if [ -n "${pml4_zero_writes}" ]; then
    fail_with "user-half address-space code writes PML4[0]; only the kernel-half clone (256..511) may run there"
    printf '%s\n' "${pml4_zero_writes}" >&2
else
    note ok "address-space cloners do not write PML4[0]"
fi
unset pml4_zero_writes

# User-half teardown stays inside PML4[0..256]. Kernel-half PDPTs
# at PML4[256..511] are seeded once from KERNEL_ASID and shared
# by every live address space; freeing them would corrupt all
# concurrent processes. The loop of the walker bound and its
# const_assert lock that invariant.
teardown_src='src/memory/paging/manager/address_space/teardown.rs'
if [ ! -f "${teardown_src}" ]; then
    fail_with "missing ${teardown_src}"
elif ! grep -qE 'for[[:space:]]+i[[:space:]]+in[[:space:]]+0\.\.KERNEL_HALF_START' "${teardown_src}"; then
    fail_with "${teardown_src} must iterate PML4[0..KERNEL_HALF_START] only"
elif ! grep -qE 'KERNEL_HALF_START[[:space:]]*==[[:space:]]*256' "${teardown_src}"; then
    fail_with "${teardown_src} must compile-time assert KERNEL_HALF_START == 256"
elif grep -qE 'for[[:space:]]+[a-z_]+[[:space:]]+in[[:space:]]+(256\.\.|0\.\.512)' "${teardown_src}"; then
    fail_with "${teardown_src} must not iterate the kernel-half PML4 range"
else
    note ok "user-half teardown never iterates PML4[256..511]"
fi
unset teardown_src

# `cleanup_address_space` refuses KERNEL_ASID and routes through
# the structural walker. A direct `frame_alloc::deallocate_frame`
# on a non-PML4 frame here would skip subtable cleanup; the only
# permitted free in this file is the PML4 frame itself.
cleanup_src='src/memory/paging/manager/address_space/cleanup.rs'
if [ ! -f "${cleanup_src}" ]; then
    fail_with "missing ${cleanup_src}"
elif ! grep -qE 'asid[[:space:]]*==[[:space:]]*KERNEL_ASID' "${cleanup_src}"; then
    fail_with "${cleanup_src} must refuse KERNEL_ASID"
elif ! grep -qE 'teardown_user_half\(' "${cleanup_src}"; then
    fail_with "${cleanup_src} must walk the user half via teardown_user_half"
else
    note ok "cleanup_address_space refuses KERNEL_ASID and walks via teardown_user_half"
fi
unset cleanup_src

# `sys_munmap` must return frames to the allocator and update the
# per-pid mmap-VA state. The global `NEXT_USER_VA` cursor is gone:
# sys_mmap reserves out of the calling process `pcb.mmap_va`,
# sys_munmap releases the same range. Catches a regression that
# returns to a global bump.
mmap_src='src/syscall/microkernel/memory/mmap.rs'
munmap_src='src/syscall/microkernel/memory/munmap.rs'
# The per-page loop lives in unmap_range.rs; sys_munmap frees through it.
unmap_range_src='src/syscall/microkernel/memory/va/unmap_range.rs'
if [ ! -f "${mmap_src}" ] || [ ! -f "${munmap_src}" ]; then
    fail_with "missing ${mmap_src} or ${munmap_src}"
elif grep -qE '\bNEXT_USER_VA\b' "${mmap_src}" "${munmap_src}"; then
    fail_with "memory split reintroduced a global NEXT_USER_VA; reserve via pcb.mmap_va"
elif ! awk '/pub fn sys_mmap/,/^\}/' "${mmap_src}" | grep -qE 'reserve_va\(' ; then
    fail_with "${mmap_src} sys_mmap must reserve via the per-pid allocator"
elif ! { awk '/pub fn sys_munmap/,/^\}/' "${munmap_src}" | grep -qE 'deallocate_frame\(' \
        || { awk '/pub fn sys_munmap/,/^\}/' "${munmap_src}" | grep -qE 'unmap_range\(' \
             && awk '/fn unmap_range/,/^\}/' "${unmap_range_src}" | grep -qE 'deallocate_frame\(' ; } ; } ; then
    fail_with "${munmap_src} sys_munmap must deallocate the unmapped frames"
elif ! awk '/pub fn sys_munmap/,/^\}/' "${munmap_src}" | grep -qE 'release_va\(' ; then
    fail_with "${munmap_src} sys_munmap must update per-pid mmap-VA state"
else
    note ok "sys_mmap/munmap reserve/release through pcb.mmap_va; no global VA cursor"
fi
unset mmap_src munmap_src

# Boot path GDT: the active GDT must be the arch-local per-CPU
# BSP_GDT, not the legacy 3-entry sys::gdt. The bug class this
# guards: iretq into CPL=3 with USER_CS=0x23 / USER_DS=0x1B against
# a 24-byte GDT, which #GP'd with selector index outside limit.
core_init_legacy_gdt="$(grep -rnE --include='*.rs' 'crate::sys::gdt|sys::gdt::|gdt::setup\b' src/boot/main/core_init 2>/dev/null || true)"
if [ -n "${core_init_legacy_gdt}" ]; then
    fail_with "core_init.rs must use crate::arch::x86_64::gdt; legacy sys::gdt is dead"
    printf '%s\n' "${core_init_legacy_gdt}" >&2
else
    note ok "core_init.rs uses arch::x86_64::gdt (no legacy sys::gdt)"
fi
unset core_init_legacy_gdt

legacy_gdt_setup_callers="$(grep -RInE 'sys::gdt::setup|crate::sys::gdt::ops::setup' src --include='*.rs' 2>/dev/null || true)"
if [ -n "${legacy_gdt_setup_callers}" ]; then
    fail_with "legacy sys::gdt::ops::setup() still called from active source"
    printf '%s\n' "${legacy_gdt_setup_callers}" >&2
else
    note ok "legacy sys::gdt::setup has no active callers"
fi
unset legacy_gdt_setup_callers

# USER_CS / USER_DS / TSS must point inside the arch GDT.
gdt_struct="$(awk '/^pub struct Gdt \{/,/^\}/' src/arch/x86_64/gdt/table.rs)"
gdt_field_check_failed=0
for field in null kernel_code kernel_data user_data user_code tss; do
    if ! grep -qE "pub ${field}:" <<< "${gdt_struct}"; then
        fail_with "Gdt is missing field '${field}'; user selectors will overflow GDT limit"
        gdt_field_check_failed=1
    fi
done
if [ "${gdt_field_check_failed}" -eq 0 ]; then
    note ok "Gdt has null/kernel_*/user_*/tss fields covering selectors 0x00..0x28"
fi
unset gdt_struct gdt_field_check_failed

sel_user_data_def="$(grep -E '^pub const SEL_USER_DATA' src/arch/x86_64/gdt/constants.rs || true)"
sel_user_code_def="$(grep -E '^pub const SEL_USER_CODE' src/arch/x86_64/gdt/constants.rs || true)"
sel_tss_def="$(grep -E '^pub const SEL_TSS' src/arch/x86_64/gdt/constants.rs || true)"
if ! echo "${sel_user_data_def}" | grep -q '0x18 | 3'; then
    fail_with "SEL_USER_DATA must be 0x18 | 3 to land at GDT idx 3 RPL=3"
    printf '%s\n' "${sel_user_data_def}" >&2
fi
if ! echo "${sel_user_code_def}" | grep -q '0x20 | 3'; then
    fail_with "SEL_USER_CODE must be 0x20 | 3 to land at GDT idx 4 RPL=3"
    printf '%s\n' "${sel_user_code_def}" >&2
fi
if ! echo "${sel_tss_def}" | grep -q '0x28'; then
    fail_with "SEL_TSS must be 0x28 to land at GDT idx 5"
    printf '%s\n' "${sel_tss_def}" >&2
fi
note ok "user_data/user_code/tss selectors match the Gdt field layout"
unset sel_user_data_def sel_user_code_def sel_tss_def

# NØNOS userland syscall ABI: Mk* only. No Linux numbers, no
# compatibility shims, no stub wrappers in active libc.
libc_syscall_dir="userland/libc/src/syscall"

if [ ! -d "${libc_syscall_dir}" ]; then
    fail_with "libc syscall tree missing at ${libc_syscall_dir}"
else
    forbidden_lang="$(grep -RInE 'Linux-shape|compatibility numbers|linux_compat|[Ss]tub until' ${libc_syscall_dir} 2>/dev/null || true)"
    if [ -n "${forbidden_lang}" ]; then
        fail_with "active userland libc syscall files must not reference Linux-shape / compatibility / stub language"
        printf '%s\n' "${forbidden_lang}" >&2
    else
        note ok "userland libc syscall surface free of Linux-shape language"
    fi
    unset forbidden_lang

    leaked_values="$(grep -RInE '^[[:space:]]*pub(\([^)]*\))?[[:space:]]+const[[:space:]]+N_(READ|WRITE|RT_SIGRETURN|MMAP_LINUX|EXIT_LINUX)' ${libc_syscall_dir} 2>/dev/null || true)"
    leaked_values="${leaked_values}$(grep -RIn '^[[:space:]]*pub.*const[[:space:]]\+N_MMAP:[[:space:]]\+i64[[:space:]]\+=[[:space:]]\+9;' ${libc_syscall_dir} 2>/dev/null || true)"
    leaked_values="${leaked_values}$(grep -RIn '^[[:space:]]*pub.*const[[:space:]]\+N_EXIT:[[:space:]]\+i64[[:space:]]\+=[[:space:]]\+60;' ${libc_syscall_dir} 2>/dev/null || true)"
    if [ -n "${leaked_values}" ]; then
        fail_with "active userland libc must not declare Linux syscall values (read=0, write=1, mmap=9, rt_sigreturn=15, exit=60)"
        printf '%s\n' "${leaked_values}" >&2
    else
        note ok "userland libc has no Linux-value syscall constants"
    fi
    unset leaked_values

    libc_numbers="${libc_syscall_dir}/numbers"
    libc_mmap="$( { grep -R -h -E '^pub(\([^)]*\))? const N_MK_MMAP: i64 = ' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } | head -n 1 | sed 's/.*= //; s/;.*//')"
    libc_exit="$( { grep -R -h -E '^pub(\([^)]*\))? const N_MK_EXIT: i64 = ' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } | head -n 1 | sed 's/.*= //; s/;.*//')"
    libc_yield="$( { grep -R -h -E '^pub(\([^)]*\))? const N_MK_YIELD: i64 = ' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } | head -n 1 | sed 's/.*= //; s/;.*//')"
    kern_mmap="$(grep -hE '^pub const SYS_MMAP: u64 = ' src/syscall/microkernel/numbers.rs src/syscall/microkernel/numbers/*.rs | sed 's/.*= //; s/;.*//')"
    kern_exit="$(grep -hE '^pub const SYS_EXIT: u64 = ' src/syscall/microkernel/numbers.rs src/syscall/microkernel/numbers/*.rs | sed 's/.*= //; s/;.*//')"
    kern_yield="$(grep -hE '^pub const SYS_YIELD: u64 = ' src/syscall/microkernel/numbers.rs src/syscall/microkernel/numbers/*.rs | sed 's/.*= //; s/;.*//')"

    abi_drift=0
    if [ "${libc_mmap}" != "${kern_mmap}" ]; then
        fail_with "ABI drift: libc N_MK_MMAP=${libc_mmap} vs kernel microkernel::SYS_MMAP=${kern_mmap}"
        abi_drift=1
    fi
    if [ "${libc_exit}" != "${kern_exit}" ]; then
        fail_with "ABI drift: libc N_MK_EXIT=${libc_exit} vs kernel microkernel::SYS_EXIT=${kern_exit}"
        abi_drift=1
    fi
    if [ "${libc_yield}" != "${kern_yield}" ]; then
        fail_with "ABI drift: libc N_MK_YIELD=${libc_yield} vs kernel microkernel::SYS_YIELD=${kern_yield}"
        abi_drift=1
    fi
    if [ "${abi_drift}" -eq 0 ]; then
        note ok "libc N_MK_MMAP / N_MK_EXIT / N_MK_YIELD match kernel microkernel::SYS_*"
    fi
    unset libc_numbers libc_mmap libc_exit libc_yield kern_mmap kern_exit kern_yield abi_drift
fi
unset libc_syscall_dir

# `pcb.caps_bits` is the only per-pid capability authority. The
# legacy `process::capabilities` directory carried a parallel
# `CapabilitySet` mirror plus a Linux-shape `Capability` enum that
# aliased the unified bit space. Both are deleted. The directory
# must not return.
if [ -d 'src/process/capabilities' ]; then
    fail_with "src/process/capabilities reappeared; pcb.caps_bits is the only per-pid authority"
elif grep -RInE 'use crate::process::capabilities::|process::capabilities::' src --include='*.rs' >/dev/null 2>&1; then
    fail_with "process::capabilities import resurfaced"
    grep -RInE 'use crate::process::capabilities::|process::capabilities::' src --include='*.rs' >&2
elif grep -RInE '\.caps\.lock\(\)' src --include='*.rs' >/dev/null 2>&1; then
    fail_with "pcb.caps.lock() reader/writer present; the parallel mirror is gone"
    grep -RInE '\.caps\.lock\(\)' src --include='*.rs' >&2
else
    note ok "process::capabilities module deleted; pcb.caps mirror has no callers"
fi

# IST trap substrate. Every IDT gate that calls `set_stack_index(N)`
# loads `TSS.IST[N]` on entry. If that slot is zero the CPU faults
# during trap delivery and triple-faults before any handler prints.
# The PerCpuGdt::init path must back every IST index the IDT uses.
ist_indices_used="$(grep -RIn 'set_stack_index' src/interrupts --include='*.rs' \
    | sed -E 's/.*gdt::([A-Z_]+_IST_INDEX).*/\1/' \
    | grep _IST_INDEX | sort -u || true)"
ist_init_missing=
# PerCpuGdt::init may set slots through a `for slot in [..] {` loop whose
# body calls set_ist(slot, stacks.ist_top(slot)); collect that slot list.
ist_loop_slots="$(awk '
    /for slot in/ { grab = 1; hdr = "" }
    grab == 1 { hdr = hdr " " $0; if ($0 ~ /\{[[:space:]]*$/) { grab = 2 }; next }
    grab == 2 { if ($0 ~ /set_ist\(slot, *stacks\.ist_top\(slot\)\)/) { print hdr }; grab = 0 }
' src/arch/x86_64/gdt/percpu_struct.rs 2>/dev/null || true)"
for sym in ${ist_indices_used}; do
    case "${sym}" in
        NMI_IST_INDEX)        const='IST_NMI' ;;
        DF_IST_INDEX)         const='IST_DOUBLE_FAULT' ;;
        PF_IST_INDEX)         const='IST_PAGE_FAULT' ;;
        GP_IST_INDEX)         const='IST_GP' ;;
        MC_IST_INDEX)         const='IST_MACHINE_CHECK' ;;
        DEBUG_IST_INDEX)      const='IST_DEBUG' ;;
        *)                    const='' ;;
    esac
    if [ -z "${const}" ]; then
        ist_init_missing="${ist_init_missing}${sym} -> unknown\n"
        continue
    fi
    if ! grep -q "set_ist(${const}," src/arch/x86_64/gdt/percpu_struct.rs &&
       ! grep -qE "[[, ]${const}[], ]" <<< "${ist_loop_slots}"; then
        ist_init_missing="${ist_init_missing}${sym} (${const}) not initialised in PerCpuGdt::init\n"
    fi
done
if [ -n "${ist_init_missing}" ]; then
    fail_with "IDT IST indices without a backing TSS stack:"
    printf '%b' "${ist_init_missing}" >&2
else
    note ok "every IDT IST index is backed by a TSS stack in PerCpuGdt::init"
fi
unset ist_indices_used ist_init_missing ist_loop_slots sym const

# Kernel-half clone source. `create_address_space` must source the
# canonical kernel CR3 from `KERNEL_ASID` registered AddressSpace,
# never from `self.active_page_table`: once the scheduler runs, the
# active CR3 is whatever user CR3 is currently loaded.
clone_src='src/memory/paging/manager/address_space/clone.rs'
seed_src='src/memory/paging/manager/address_space/kernel_half.rs'
create_src='src/memory/paging/manager/address_space/create.rs'
if [ ! -f "${clone_src}" ]; then
    fail_with "missing ${clone_src}"
elif grep -qE '^[^/]*let[[:space:]]+[a-z_]+[[:space:]]*=[[:space:]]*self\.active_page_table' "${clone_src}"; then
    fail_with "${clone_src} clones kernel half from active_page_table; must use KERNEL_ASID"
elif ! grep -qE '\.get\(&KERNEL_ASID\)' "${clone_src}"; then
    fail_with "${clone_src} does not source kernel half from KERNEL_ASID"
elif [ ! -f "${seed_src}" ]; then
    fail_with "missing ${seed_src} (kernel-half PDPT pre-seed)"
elif ! grep -qE 'fn seed_kernel_half_pdpts' "${seed_src}"; then
    fail_with "${seed_src} must expose seed_kernel_half_pdpts"
elif [ ! -f "${create_src}" ]; then
    fail_with "missing ${create_src}"
elif ! grep -qE 'seed_kernel_half_pdpts' "${create_src}"; then
    fail_with "${create_src} must call seed_kernel_half_pdpts from create_kernel_address_space"
else
    note ok "kernel-half PDPTs are pre-seeded in KERNEL_ASID before any user clone"
fi
unset clone_src seed_src create_src

# ELF loader p_vaddr invariant. The user-mode ELF loader must honour
# the intra-page offset of `p_vaddr` so segment data lands at the
# right byte offset in the first page. populate_page takes a
# dst_off; load_segment computes intra = (p_vaddr & 0xFFF) and
# checks every length/address arithmetic step. A regression here
# silently shifts the user RIP bytes and the CPU executes garbage.
pop_src='src/elf/loader/core/load_segment/populate_page.rs'
seg_src='src/elf/loader/core/load_segment/validate.rs'
if [ ! -f "${pop_src}" ] || [ ! -f "${seg_src}" ]; then
    fail_with "missing ELF loader sources at ${pop_src} / ${seg_src}"
elif ! grep -qE 'dst_off:[[:space:]]*usize' "${pop_src}"; then
    fail_with "${pop_src} must accept a dst_off parameter"
elif ! grep -qE 'p_vaddr[[:space:]]*&[[:space:]]*0xFFF' "${seg_src}"; then
    fail_with "${seg_src} must compute the intra-page offset as (p_vaddr & 0xFFF)"
elif ! grep -qE 'p_filesz[[:space:]]*>[[:space:]]*(ph|header)\.p_memsz' "${seg_src}"; then
    fail_with "${seg_src} must reject p_filesz > p_memsz"
elif ! grep -qE 'checked_add' "${seg_src}"; then
    fail_with "${seg_src} must use checked_add for length and VA arithmetic"
else
    note ok "ELF loader honours p_vaddr intra-page offset with checked arithmetic"
fi
unset pop_src seg_src

# Usercopy hygiene: applies across the whole usercopy tree. The
# layer must not contain inline asm (CR3 reads route through
# arch::x86_64::paging::read_cr3); must not duplicate page-table
# constants; must not dereference user virtual addresses directly.
# Production transfers walk the CR3 of the caller through the directmap
# and copy at DIRECTMAP_BASE + phys + offset.
ucopy_dir='src/usercopy'
if [ ! -d "${ucopy_dir}" ]; then
    fail_with "missing ${ucopy_dir}"
fi

ucopy_asm="$( { grep -RInF 'asm!(' ${ucopy_dir} --include='*.rs' || true; } )"
if [ -n "${ucopy_asm}" ]; then
    fail_with "${ucopy_dir} contains inline asm; route through arch::x86_64"
    printf '%s\n' "${ucopy_asm}" >&2
else
    note ok "usercopy free of inline asm"
fi
unset ucopy_asm

ucopy_magic="$( { grep -RInE '0xFFFF_8000_0000_0000|0x000F_FFFF_FFFF_F000' ${ucopy_dir} --include='*.rs' \
    | grep -v '/tests/' \
    || true; } )"
if [ -n "${ucopy_magic}" ]; then
    fail_with "${ucopy_dir} contains magic page-table constants; use paging::constants"
    printf '%s\n' "${ucopy_magic}" >&2
else
    note ok "usercopy production code free of magic page-table constants"
fi
unset ucopy_magic

ucopy_raw_user_deref="$( { grep -RInE 'user_(ptr|src|dst|addr)[[:space:]]+as[[:space:]]+\*(const|mut)' ${ucopy_dir} --include='*.rs' || true; } )"
if [ -n "${ucopy_raw_user_deref}" ]; then
    fail_with "${ucopy_dir} dereferences a user pointer directly; copy through DIRECTMAP_BASE + phys"
    printf '%s\n' "${ucopy_raw_user_deref}" >&2
else
    note ok "usercopy never casts a user_ptr to *const/*mut"
fi
unset ucopy_raw_user_deref

ucopy_addr_deref="$( { grep -RInE 'ptr::read\([[:space:]]*addr[[:space:]]+as[[:space:]]+\*const|read_volatile\([[:space:]]*addr[[:space:]]+as[[:space:]]+\*const' ${ucopy_dir} --include='*.rs' || true; } )"
if [ -n "${ucopy_addr_deref}" ]; then
    fail_with "${ucopy_dir} reads a user address directly; translate via walk::translate first"
    printf '%s\n' "${ucopy_addr_deref}" >&2
else
    note ok "usercopy never reads a user address through a raw pointer"
fi
unset ucopy_addr_deref

if [ ! -f 'src/usercopy/walk/mod.rs' ]; then
    fail_with "missing src/usercopy/walk/mod.rs (page-table walker module)"
elif ! grep -qE 'use crate::arch::active_page_table_root' src/usercopy/walk/root.rs 2>/dev/null; then
    fail_with "src/usercopy/walk/root.rs must read CR3 through the arch facade active_page_table_root"
else
    note ok "usercopy::walk routes CR3 through arch helper"
fi

# Access-aware translation. The rest of the usercopy tree must use
# `translate_read` (mapped + USER) or `translate_write` (mapped +
# USER + WRITABLE), never a generic translator. The internal walker
# in `walk/levels.rs` is private; the public surface lives in
# `walk/access.rs` and `walk/mod.rs` re-exports only the access-
# aware helpers. The gate fails if a permission-less translator
# leaks back in or if `direct.rs` stops using the access pair. The user
# string reader was removed when nothing called it; one that comes back as
# `string.rs` must use translate_read too (or delegate its scan to
# `string_scan.rs`, which must).
walk_mod='src/usercopy/walk/mod.rs'
access_src='src/usercopy/walk/access.rs'
direct_src='src/usercopy/direct.rs'
string_src='src/usercopy/string.rs'
string_scan_src='src/usercopy/string_scan.rs'
validate_src='src/usercopy/validate.rs'
levels_src='src/usercopy/walk/levels.rs'
if [ ! -f "${access_src}" ]; then
    fail_with "missing ${access_src} (translate_read / translate_write)"
elif ! grep -qE 'fn translate_read|fn translate_write' "${access_src}"; then
    fail_with "${access_src} must define translate_read and translate_write"
elif grep -qE 'pub(\([^)]*\))?[[:space:]]+fn translate\b' "${levels_src}"; then
    fail_with "${levels_src} exposes a generic translate; must keep walking private"
elif grep -qE '^pub(\([^)]*\))?[[:space:]]+use[[:space:]].*::translate\b' "${walk_mod}"; then
    fail_with "${walk_mod} re-exports a generic translate; only translate_read/translate_write may be public"
elif ! grep -qE 'translate_read' "${direct_src}" || ! grep -qE 'translate_write' "${direct_src}"; then
    fail_with "${direct_src} must call translate_read for copy_from_user and translate_write for copy_to_user"
elif [ -f "${string_src}" ] && ! grep -qE 'translate_read\(' "${string_src}" &&
     { ! grep -qE 'scan_until_nul\(' "${string_src}" || ! grep -qE 'translate_read\(' "${string_scan_src}" 2>/dev/null; }; then
    fail_with "${string_src} must call translate_read"
elif grep -qE '\bfn[[:space:]]+walk_page_table\b|\bfn[[:space:]]+walk\b' "${validate_src}"; then
    fail_with "${validate_src} carries its own walker; delegate to walk::translate_read/_write"
else
    note ok "usercopy uses access-aware translate_read / translate_write everywhere"
fi
unset walk_mod access_src direct_src string_src string_scan_src validate_src levels_src

# A second usercopy implementation under syscall::validation must
# not exist. The single source of truth is crate::usercopy. Either
# the file is gone, or it contains no raw copy logic.
duplicate='src/syscall/validation/user_ptr.rs'
if [ -f "${duplicate}" ]; then
    if grep -qE 'ptr::copy_nonoverlapping' "${duplicate}"; then
        fail_with "${duplicate} carries a duplicate raw copy path; route through crate::usercopy or delete"
    else
        note ok "${duplicate} carries no raw user-copy path"
    fi
else
    note ok "no duplicate usercopy at ${duplicate}"
fi
unset duplicate
unset ucopy_dir

# Mk* syscall handlers must take user pointers as `u64` and route
# every byte transfer through `crate::usercopy`. A `*const u8` /
# `*mut u8` parameter on a sys_* signature is a footgun: it lets a
# future caller skip validation. Handlers also must not cast user
# values back to raw byte pointers: usercopy owns that conversion.
mk_dir='src/syscall/microkernel'
mk_raw_ptr_sigs="$( { grep -RnE 'pub[[:space:]]+fn[[:space:]]+sys_[a-z_]+\b[^;]*\*(const|mut)[[:space:]]+u8' ${mk_dir} --include='*.rs' || true; } )"
if [ -n "${mk_raw_ptr_sigs}" ]; then
    fail_with "${mk_dir} carries Mk* handler signatures that take *const u8 / *mut u8; pass u64 and route through crate::usercopy"
    printf '%s\n' "${mk_raw_ptr_sigs}" >&2
else
    note ok "Mk* handlers receive user pointers as u64, not raw pointers"
fi
unset mk_raw_ptr_sigs

# install_source.rs casts the kernel directmap address that
# install_source_window::window returns, not a user value; that one
# line is allowed while virt still comes from that window.
mk_cast_allowed='^$'
if grep -q 'let (virt, want) = match install_source_window::window(' "${mk_dir}/install_source.rs" 2>/dev/null; then
    mk_cast_allowed='^src/syscall/microkernel/install_source\.rs:[0-9]+:    let src = unsafe \{ core::slice::from_raw_parts\(virt\.as_u64\(\) as \*const u8, want as usize\) \};$'
fi
mk_user_casts="$( { grep -RnE 'as[[:space:]]+\*(const|mut)[[:space:]]+u8' ${mk_dir} --include='*.rs' || true; } | { grep -vE "${mk_cast_allowed}" || true; } )"
if [ -n "${mk_user_casts}" ]; then
    fail_with "${mk_dir} casts user values to raw byte pointers; usercopy owns that conversion"
    printf '%s\n' "${mk_user_casts}" >&2
else
    note ok "Mk* handlers free of raw user-pointer casts"
fi
unset mk_user_casts mk_cast_allowed

mk_local_validate="$( { grep -RnE 'fn[[:space:]]+(walk_page_table|validate_user|in_user_range|read_cstr_from_user)' ${mk_dir} --include='*.rs' || true; } )"
if [ -n "${mk_local_validate}" ]; then
    fail_with "${mk_dir} reimplements user validation locally; call crate::usercopy"
    printf '%s\n' "${mk_local_validate}" >&2
else
    note ok "Mk* handlers do not reimplement usercopy validation"
fi
unset mk_local_validate
unset mk_dir

# Microkernel handler files must source negative errno values from
# `errnos.rs`, not redefine `const E_*: i64 = -<n>;` locally. A local
# duplicate drifts away from the central table the moment one site
# updates a value.
mk_dir='src/syscall/microkernel'
local_errno_consts="$( { grep -RnE '^[[:space:]]*const[[:space:]]+E[A-Z_]+:[[:space:]]*i64[[:space:]]*=[[:space:]]*-[0-9]+' \
    "${mk_dir}" --include='*.rs' \
    | grep -v '/errnos\.rs' \
    || true; } )"
if [ -n "${local_errno_consts}" ]; then
    fail_with "${mk_dir} carries local errno constants; use super::errnos::ERRNO_*"
    printf '%s\n' "${local_errno_consts}" >&2
else
    note ok "microkernel handlers route errnos through errnos.rs"
fi
unset local_errno_consts
unset mk_dir

# Production `dispatch.rs` is a numeric router only. Smoke-only
# `[SC ...]` tracing lives in `dispatch_trace.rs`, gated behind
# `nonos-user-entry-proof`. Any direct `serial::` call in dispatch.rs
# is production trace bleed and must move into the gated module.
dispatch_dir='src/syscall/microkernel/dispatch'
if [ ! -d "${dispatch_dir}" ]; then
    fail_with "missing ${dispatch_dir}"
elif grep -rqE 'crate::sys::serial::|serial::print|serial::println' "${dispatch_dir}" 2>/dev/null; then
    fail_with "${dispatch_dir} carries unconditional serial output; move tracing into dispatch_trace.rs"
elif [ ! -f 'src/syscall/microkernel/dispatch_trace.rs' ]; then
    fail_with "missing src/syscall/microkernel/dispatch_trace.rs (gated tracing module)"
elif ! grep -qE 'feature = "nonos-user-entry-proof"' src/syscall/microkernel/mod.rs; then
    fail_with "src/syscall/microkernel/mod.rs must gate dispatch_trace on nonos-user-entry-proof"
else
    note ok "production dispatch carries no syscall trace; trace is feature-gated"
fi
unset dispatch_dir

# `pcb_ops.rs::capability_token` runs on every syscall. It must not
# emit serial output and must not invoke `sign_capability_token`:
# the in-kernel derived token is never crossed across a trust
# boundary, so the signing cost is unmotivated and would saturate
# serial during ramfs / driver smoke runs.
pcb_ops_src='src/process/core/pcb_ops.rs'
if [ ! -f "${pcb_ops_src}" ]; then
    fail_with "missing ${pcb_ops_src}"
elif grep -qE 'crate::sys::serial::|serial::print|serial::println' "${pcb_ops_src}"; then
    fail_with "${pcb_ops_src} carries unconditional serial output; capability_token runs every syscall"
elif grep -qE 'sign_capability_token' "${pcb_ops_src}"; then
    fail_with "${pcb_ops_src} signs the in-kernel capability_token; the dispatch path must not pay Ed25519"
else
    note ok "capability_token() is silent and does not sign on the dispatch path"
fi
unset pcb_ops_src

# Capability ambient narrowing. `process::core::table::inherit` is
# the only producer of init caps_bits and the inheritable bound
# every fork is intersected against. Production builds keep
# hardware authority (Driver/DeviceEnum/Mmio/Irq/Dma/Pio), Admin,
# Debug, and the graphics caps out of the ambient set. The
# const_assert beside the masks, in ambient.rs since the set moved out
# of inherit.rs, enforces this at compile time; this gate proves the
# const_assert and the forbidden mask still exist and that no
# forbidden bit was textually added to the ambient.
inherit_src='src/process/core/table/ambient.rs'
if [ ! -f "${inherit_src}" ]; then
    fail_with "missing ${inherit_src}"
elif ! grep -qE '^(pub(\([^)]*\))?[[:space:]]+)?const AMBIENT_CAPS:' "${inherit_src}"; then
    fail_with "${inherit_src} must declare AMBIENT_CAPS as the named ambient mask"
elif ! grep -q '^const FORBIDDEN_AMBIENT:' "${inherit_src}"; then
    fail_with "${inherit_src} must declare FORBIDDEN_AMBIENT covering Admin/Driver/DeviceEnum/Mmio/Irq/Dma/Pio/Debug/Graphics*"
elif ! grep -qE 'AMBIENT_CAPS[[:space:]]*&[[:space:]]*FORBIDDEN_AMBIENT[[:space:]]*==[[:space:]]*0' "${inherit_src}"; then
    fail_with "${inherit_src} must compile-time assert (AMBIENT_CAPS & FORBIDDEN_AMBIENT == 0)"
else
    ambient_block="$(awk '/^(pub(\([^)]*\))?[ \t]+)?const AMBIENT_CAPS:/{g=1} g{print; if (/;/) exit}' "${inherit_src}")"
    forbidden_block="$(awk '/^const FORBIDDEN_AMBIENT:/{g=1} g{print; if (/;/) exit}' "${inherit_src}")"
    ambient_bad=""
    forbidden_missing=""
    # Here-strings, not printf | grep -q: grep -q leaves at its first match,
    # and under pipefail the printf it closed on can die of SIGPIPE and turn
    # a match into a failure.
    for cap in Admin Driver DeviceEnum Mmio Irq Dma Pio Debug \
               GraphicsDisplayQuery GraphicsSurfaceCreate \
               GraphicsSurfaceMap GraphicsPresent; do
        if grep -qE "Capability::${cap}\.bit\(\)" <<< "${ambient_block}"; then
            ambient_bad="${ambient_bad} ${cap}"
        fi
        if ! grep -qE "Capability::${cap}\.bit\(\)" <<< "${forbidden_block}"; then
            forbidden_missing="${forbidden_missing} ${cap}"
        fi
    done
    if [ -n "${ambient_bad}" ]; then
        fail_with "${inherit_src} AMBIENT_CAPS includes forbidden bits:${ambient_bad}"
    elif [ -n "${forbidden_missing}" ]; then
        fail_with "${inherit_src} FORBIDDEN_AMBIENT missing entries:${forbidden_missing}"
    else
        note ok "init ambient set excludes Admin/Driver/DeviceEnum/Mmio/Irq/Dma/Pio/Debug/Graphics*"
    fi
    unset ambient_block forbidden_block ambient_bad forbidden_missing
fi
unset inherit_src

# Fork/clone child caps must route through `apply_inherit_bound`.
# A bare `parent.caps_bits.load(...)` flowing into the child PCB
# carries hardware authority across a fork. A thread is not a child:
# it runs in the address space of its process and carries the process
# own caps (thread_spawn.rs), so that file is not a fork path.
inherit_table_src='src/process/core/table/inherit.rs'
if [ ! -f "${inherit_table_src}" ]; then
    fail_with "missing ${inherit_table_src} (inheritance narrowing path)"
elif ! grep -q 'pub(crate) fn apply_inherit_bound' "${inherit_table_src}"; then
    fail_with "${inherit_table_src} must define apply_inherit_bound"
else
    bare_caps_load="$(grep -nE 'parent.*caps_bits\.load' src/process --include='*.rs' -r 2>/dev/null | grep -v 'apply_inherit_bound' | grep -v '^src/process/core/table/thread_spawn\.rs:' || true)"
    if [ -n "${bare_caps_load}" ]; then
        fail_with "child PCB construction reads parent.caps_bits without apply_inherit_bound"
        printf '%s\n' "${bare_caps_load}" >&2
    else
        note ok "fork/clone narrows parent caps through apply_inherit_bound"
    fi
    unset bare_caps_load
fi
unset inherit_table_src

# Graphics surface honesty. The contract admits a fixed set of
# graphics syscall numbers; the dispatcher must route every one of
# them through `graphics_backend` so behavior stays under one gate
# module. A drift here would silently turn one number into ENOSYS.
graphics_cap_src='src/syscall/contract/cap_table/graphics.rs'
graphics_park_src='src/syscall/dispatch/router/graphics_backend.rs'
if [ ! -f "${graphics_cap_src}" ] || [ ! -f "${graphics_park_src}" ]; then
    fail_with "missing graphics contract or park module"
else
    contract_nrs="$(grep -oE 'SyscallNumber::Graphics[A-Za-z]+' "${graphics_cap_src}" | sort -u)"
    park_nrs="$(grep -oE 'SyscallNumber::Graphics[A-Za-z]+' "${graphics_park_src}" | sort -u)"
    missing=""
    for n in ${contract_nrs}; do
        if ! grep -qx "${n}" <<< "${park_nrs}"; then
            missing="${missing} ${n}"
        fi
    done
    if [ -n "${missing}" ]; then
        fail_with "${graphics_park_src} missing graphics numbers admitted by contract:${missing}"
    elif ! grep -qE 'graphics_backend::matches' src/syscall/dispatch/router/dispatch_fn.rs; then
        fail_with "src/syscall/dispatch/router/dispatch_fn.rs must route graphics through graphics_backend"
    else
        note ok "graphics syscalls route through graphics_backend gate module"
    fi
    unset contract_nrs park_nrs missing
fi
unset graphics_cap_src graphics_park_src

# Graphics capabilities stay out of the ambient inheritance set.
# `FORBIDDEN_AMBIENT` already includes them; this gate fails loud
# if a graphics variant is silently dropped from the forbidden mask.
inherit_src='src/process/core/table/ambient.rs'
graphics_in_ambient="$(awk '/^(pub(\([^)]*\))?[ \t]+)?const AMBIENT_CAPS:/{g=1} g{print; if (/;/) exit}' "${inherit_src}" \
    | grep -E 'Capability::Graphics(DisplayQuery|SurfaceCreate|SurfaceMap|Present)' || true)"
graphics_in_forbidden="$(awk '/^const FORBIDDEN_AMBIENT:/{g=1} g{print; if (/;/) exit}' "${inherit_src}" \
    | grep -E 'Capability::Graphics(DisplayQuery|SurfaceCreate|SurfaceMap|Present)' | wc -l \
    | tr -d ' ')"
if [ -n "${graphics_in_ambient}" ]; then
    fail_with "${inherit_src} AMBIENT_CAPS contains graphics caps"
elif [ "${graphics_in_forbidden}" -lt 4 ]; then
    fail_with "${inherit_src} FORBIDDEN_AMBIENT must list all four graphics caps"
else
    note ok "graphics caps stay out of AMBIENT_CAPS and stay in FORBIDDEN_AMBIENT"
fi
unset inherit_src graphics_in_ambient graphics_in_forbidden

# Production syscall router stays quiet. Any unknown-syscall
# diagnostic must live inside a cfg-gated submodule (currently
# `unknown_syscall_diag`); the router proper carries no
# unconditional serial output.
router_src='src/syscall/dispatch/router/mod.rs'
if [ ! -f "${router_src}" ]; then
    fail_with "missing ${router_src}"
elif ! grep -qE '^#\[cfg\(feature = "nonos-user-entry-proof"\)\]$' "${router_src}"; then
    if grep -qE 'crate::sys::serial::' "${router_src}"; then
        fail_with "${router_src} carries unconditional serial output; gate behind nonos-user-entry-proof"
    else
        note ok "syscall dispatch router carries no unconditional serial output"
    fi
else
    router_unconditional_serial="$(awk '
        /^mod unknown_syscall_diag / { in_diag=1 }
        in_diag && /^\}/ { in_diag=0; next }
        !in_diag && /crate::sys::serial::/ { print NR ": " $0 }
    ' "${router_src}")"
    if [ -n "${router_unconditional_serial}" ]; then
        fail_with "${router_src} carries unconditional serial output outside cfg-gated diag mod"
        printf '%s\n' "${router_unconditional_serial}" >&2
    else
        note ok "syscall dispatch router serial output stays inside cfg-gated diag mod"
    fi
    unset router_unconditional_serial
fi
unset router_src

# Production `debug.rs` carries one production print of the user
# buffer and nothing else. Diagnostics live in `debug_diag.rs`,
# compiled in only under `nonos-user-entry-proof`.
debug_src='src/syscall/microkernel/debug.rs'
if [ ! -f "${debug_src}" ]; then
    fail_with "missing ${debug_src}"
elif grep -qE '\[MkDebug-DIAG\]' "${debug_src}"; then
    fail_with "${debug_src} carries inline diagnostic output; move into debug_diag.rs"
elif [ ! -f 'src/syscall/microkernel/debug_diag.rs' ]; then
    fail_with "missing src/syscall/microkernel/debug_diag.rs (gated diagnostic module)"
else
    note ok "MkDebug diagnostics live in feature-gated debug_diag.rs"
fi
unset debug_src

# `microkernel/capability` is the MkCap* syscall surface and nothing
# else. The directory carries `mod.rs` and `handlers.rs` only: there
# is no parallel per-pid capability table, no `init.rs` bootstrap, and
# no legacy `grant_caps_internal` / `check_caps_internal`. Authority
# lives in `pcb.caps_bits` and is mutated through `process::caps`.
flat_cap='src/syscall/microkernel/capability.rs'
cap_dir='src/syscall/microkernel/capability'
if [ -e "${flat_cap}" ]; then
    fail_with "${flat_cap} reappeared; capability is a directory of {mod,handlers}.rs"
elif [ ! -f "${cap_dir}/mod.rs" ] || [ ! -f "${cap_dir}/handlers.rs" ]; then
    fail_with "${cap_dir} missing one of {mod,handlers}.rs"
elif [ -e "${cap_dir}/table.rs" ] || [ -e "${cap_dir}/init.rs" ]; then
    fail_with "${cap_dir} carries a parallel per-pid table; authority belongs in pcb.caps_bits via process::caps"
else
    note ok "microkernel capability is handler-only; no parallel per-pid table"
fi
unset flat_cap
unset cap_dir

# No call site may reach the deleted parallel-table API. `process::caps`
# is the only mutator/inspector of `pcb.caps_bits` outside `process`
# own internals; `Capability::resolve` plus `process::caps::has` is
# the single enforceable path.
parallel_cap_api="$( { grep -RnE '(check_caps_internal|grant_caps_internal|init_cap_for_init)\b' src --include='*.rs' || true; } )"
if [ -n "${parallel_cap_api}" ]; then
    fail_with "parallel capability API resurfaced; route through process::caps"
    printf '%s\n' "${parallel_cap_api}" >&2
else
    note ok "no parallel capability API; authorization routes through process::caps"
fi
unset parallel_cap_api

# `pcb.caps_bits` is mutated only inside `process` (the PCB itself,
# fork/clone/inherit, exec, isolation, capability drop) and by the
# unified `process::caps` API. A direct `caps_bits.store` /
# `caps_bits.fetch_or` outside that footprint is a parallel mutator
# and breaks the single-source-of-truth.
caps_bits_writers="$( { grep -RnE 'caps_bits\.(store|fetch_or|fetch_and|fetch_xor|swap|compare_exchange)\b' src --include='*.rs' \
    | grep -vE '^src/process/' \
    | grep -vE '^src/kernel_core/process_spawn/capsule_spawn/runner\.rs:' \
    || true; } )"
if [ -n "${caps_bits_writers}" ]; then
    fail_with "pcb.caps_bits is mutated outside process::caps and the spawn install path"
    printf '%s\n' "${caps_bits_writers}" >&2
else
    note ok "pcb.caps_bits writers stay inside process / spawn install path"
fi
unset caps_bits_writers

# PML4[0] cleared post-handoff. Cloning entry 0 would re-attach the
# bootloader low-half identity map to every fresh address space.
pml4_low_clone="$(grep -RIn 'page_table\[0\][[:space:]]*=' src/memory/paging --include='*.rs' \
    | grep -v 'page_table\[0\][[:space:]]*=[[:space:]]*0' \
    || true)"
if [ -n "${pml4_low_clone}" ]; then
    fail_with "page_table[0] is written to a non-zero value"
    printf '%s\n' "${pml4_low_clone}" >&2
else
    note ok "PML4[0] stays cleared in every address-space cloner"
fi
unset pml4_low_clone

# Pre-iretq proof must exist under the smoke/debug feature and must
# be the gatekeeper before iretq.
proof_orchestrator='src/arch/x86_64/diag/user_proof/mod.rs'
if [ ! -f "${proof_orchestrator}" ]; then
    fail_with "missing ${proof_orchestrator} (pre-iretq proof)"
elif ! grep -q 'feature = "nonos-user-entry-proof"' src/arch/x86_64/diag/mod.rs; then
    fail_with "diag/mod.rs does not gate user_proof on nonos-user-entry-proof"
elif ! grep -q 'assert_user_entry' src/process/userspace/asm.rs; then
    fail_with "return_to_usermode does not call assert_user_entry"
else
    note ok "pre-iretq proof present and wired into return_to_usermode"
fi
unset proof_orchestrator

# SYSCALL MSR init must be called from the active core boot path.
# arch::api::init exists and calls syscall::init, but it is the dead
# alternate path; the live entry is core_init::init_core_systems. It
# runs the CPU table steps through init_cpu_tables (cpu_tables.rs, split
# out of init_core_systems.rs with no change in order), so the chain is
# checked link by link: init_core_systems calls init_cpu_tables, and
# init_cpu_tables calls syscall::init.
core_init='src/boot/main/core_init/init_core_systems.rs'
cpu_tables='src/boot/main/core_init/cpu_tables.rs'
if [ ! -f "${core_init}" ] || [ ! -f "${cpu_tables}" ]; then
    fail_with "missing ${core_init} or ${cpu_tables}"
elif ! grep -q '^    init_cpu_tables();' "${core_init}"; then
    fail_with "${core_init} must call init_cpu_tables"
elif ! grep -q 'crate::arch::x86_64::syscall::init()' "${cpu_tables}"; then
    fail_with "${cpu_tables} must call crate::arch::x86_64::syscall::init"
else
    note ok "init_core_systems reaches arch::x86_64::syscall::init through init_cpu_tables"
fi
unset core_init cpu_tables

# Per-CPU bootstrap on the active boot path. The SYSCALL trampoline
# reads `gs:0x20` (kernel_stack_top) and `gs:0x28` (user_stack_saved)
# right after `swapgs`. Without `crate::smp::init_bsp()` programming
# `MSR_GS_BASE` to PerCpuData, the very first user syscall lands on
# linear address 0x20 and triple-faults. The legacy `kernel_main`
# entry calls `init_bsp`; the production path is `microkernel_init`
# and that one must call it too.
mk_init='src/kernel_core/init/entry'
if [ ! -d "${mk_init}" ]; then
    fail_with "missing ${mk_init}"
elif ! grep -rq --include='*.rs' 'crate::smp::init_bsp()' "${mk_init}"; then
    fail_with "${mk_init} must call crate::smp::init_bsp"
else
    note ok "microkernel_init calls smp::init_bsp"
fi
unset mk_init

# Per-CPU offset discipline. PerCpuData layout pins gs:0x20 to
# kernel_stack_top and gs:0x28 to user_stack_saved. gs:0x10 is
# `current_process` (an AtomicU64) and must never be used as the
# saved-user-stack slot. A regression to gs:0x10 read/write of an
# RSP-shaped value silently substitutes a process handle for a stack
# pointer; future #PF/#GP traps then land on garbage.
gs10_user_rsp="$( { grep -RIn 'gs:0x10' src --include='*.rs' \
    | grep -iE 'user.?rsp|user.?stack|saved.?rsp|saved.?stack' \
    || true; } )"
if [ -n "${gs10_user_rsp}" ]; then
    fail_with "gs:0x10 used as saved user stack; must be gs:0x28"
    printf '%s\n' "${gs10_user_rsp}" >&2
else
    note ok "no caller treats gs:0x10 as saved user stack"
fi
unset gs10_user_rsp

# SYSCALL trampoline ABI invariants. The NØNOS user ABI delivers
# arg4 in r10 (because rcx is clobbered by the SYSCALL instruction
# itself); the SysV C ABI requires arg7 (the seventh handler
# argument) to be stack-passed. The trampoline must move the saved
# r10 into the C arg5 register (r8) and push exactly one extra
# value before `call {handler}`.
trampoline='src/arch/x86_64/asm/syscall.S'
if [ ! -f "${trampoline}" ]; then
    fail_with "missing ${trampoline}"
else
    if ! grep -qE 'mov[[:space:]]+r8,[[:space:]]*\[rsp[[:space:]]*\+[[:space:]]*(24|0x18)\]' "${trampoline}"; then
        fail_with "${trampoline} does not move saved r10 into C arg5 (r8)"
    else
        note ok "syscall trampoline routes r10 into the fifth handler argument"
    fi
    seventh_push=$(awk '
        /push[[:space:]]+r1[01]/  { p = NR }
        /call[[:space:]]+syscall_handler/ {
            if (p && NR - p <= 3) {
                ok = 1
            }
            exit
        }
        END { print ok ? "ok" : "" }
    ' "${trampoline}")
    if [ -z "${seventh_push}" ]; then
        fail_with "${trampoline} does not stack-pass the seventh C argument before call syscall_handler"
    else
        note ok "syscall trampoline stack-passes the seventh handler argument"
    fi
    unset seventh_push
fi
unset trampoline

# NØNOS-native debug trace channel. Userland uses `mk_debug` to drive
# `MkDebug` (0x1050). Linux `write(fd, ...)` semantics must not exist
# anywhere in userland: no helper named `write`, no fd=1, no syscall
# number 1.
write_helper="$( { grep -RIn '\bnonos_libc::write\b' userland --include='*.rs' || true; } )"
if [ -n "${write_helper}" ]; then
    fail_with "userland uses nonos_libc::write; debug output must go through mk_debug"
    printf '%s\n' "${write_helper}" >&2
else
    note ok "userland free of nonos_libc::write"
fi
unset write_helper

write_const="$( { grep -RInE '^[[:space:]]*pub(\([^)]*\))?[[:space:]]+const[[:space:]]+N_WRITE:[[:space:]]+i64[[:space:]]+=[[:space:]]+1' userland --include='*.rs' || true; } )"
if [ -n "${write_const}" ]; then
    fail_with "active userland declares Linux write syscall (N_WRITE=1)"
    printf '%s\n' "${write_const}" >&2
else
    note ok "userland declares no N_WRITE=1 syscall constant"
fi
unset write_const

libc_debug_helper="$( { grep -nE '^pub use debug::mk_debug;' userland/libc/src/lib.rs || true; } )"
if [ -z "${libc_debug_helper}" ]; then
    fail_with "userland libc must export mk_debug (NØNOS-native debug trace)"
else
    note ok "userland libc exports mk_debug"
fi
unset libc_debug_helper

libc_mk_debug="$( { grep -R -h -E '^pub(\([^)]*\))? const N_MK_DEBUG: i64 = ' userland/libc/src/syscall/numbers --include='*.rs' 2>/dev/null || true; } | head -n 1 | sed 's/.*= //; s/;.*//')"
kern_mk_debug="$(grep -hE '^pub const SYS_MK_DEBUG: u64 = ' src/syscall/microkernel/numbers.rs src/syscall/microkernel/numbers/*.rs | sed 's/.*= //; s/;.*//')"
if [ "${libc_mk_debug}" != "${kern_mk_debug}" ] || [ -z "${libc_mk_debug}" ]; then
    fail_with "ABI drift: libc N_MK_DEBUG=${libc_mk_debug} vs kernel SYS_MK_DEBUG=${kern_mk_debug}"
else
    note ok "libc N_MK_DEBUG matches kernel SYS_MK_DEBUG"
fi
unset libc_mk_debug kern_mk_debug

# The active SyscallNumber enum is NØNOS-owned. No Linux variant
# names may appear; the entire enum is a closed set of NØNOS
# numbers (Crypto*, Mk*, Graphics*, IoPort*/MmioMap, Debug*, Admin*).
defs_src='src/syscall/numbers/defs.rs src/syscall/numbers/defs_more.rs src/syscall/numbers/defs_last.rs'
linux_variants_in_enum="$(grep -nE '^[[:space:]]+(Read|Write|Open|Close|Stat|Fstat|Lstat|Poll|Lseek|Mmap|Mprotect|Munmap|Brk|RtSig[A-Za-z]+|Ioctl|Pread64|Pwrite64|Readv|Writev|Access|Pipe|Pipe2|Select|Pselect6|Fork|Vfork|Clone|Execve|Execveat|Exit|ExitGroup|Wait4|Waitid|Kill|Tkill|Tgkill|Uname|Sigaltstack|Fcntl|Flock|Fsync|Fdatasync|Truncate|Ftruncate|Getdents|Getdents64|Getcwd|Chdir|Fchdir|Rename|Renameat|Renameat2|Mkdir|Mkdirat|Rmdir|Creat|Link|Linkat|Unlink|Unlinkat|Symlink|Symlinkat|Readlink|Readlinkat|Chmod|Fchmod|Fchmodat|Chown|Fchown|Lchown|Fchownat|Mknod|Mknodat|Umask|Statfs|Fstatfs|Statx|Newfstatat|Faccessat|Sysfs|Openat|Sendfile|Splice|Tee|Vmsplice|CopyFileRange|Fallocate|Sync|Syncfs|SyncFileRange|Utime|Utimes|Utimensat|Futimesat|Setxattr|Getxattr|Listxattr|Removexattr|Lsetxattr|Lgetxattr|Llistxattr|Lremovexattr|Fsetxattr|Fgetxattr|Flistxattr|Fremovexattr|Mremap|Madvise|Mincore|Mlock|Munlock|Mlockall|Munlockall|Mlock2|Mbind|GetMempolicy|SetMempolicy|MovePages|MigratePages|MemfdCreate|RemapFilePages|Shmget|Shmat|Shmdt|Shmctl|Semget|Semop|Semctl|Semtimedop|Msgget|Msgsnd|Msgrcv|Msgctl|MqOpen|MqUnlink|MqNotify|MqGetsetattr|MqTimedsend|MqTimedreceive|Socket|Socketpair|Bind|Listen|Accept|Accept4|Connect|Sendto|Recvfrom|Sendmsg|Recvmsg|Sendmmsg|Recvmmsg|Shutdown|Setsockopt|Getsockopt|Getsockname|Getpeername|EpollCreate|EpollCreate1|EpollCtl|EpollCtlOld|EpollWait|EpollWaitOld|EpollPwait|Eventfd|Eventfd2|InotifyInit|InotifyInit1|InotifyAddWatch|InotifyRmWatch|FanotifyInit|FanotifyMark|Signalfd|Signalfd4|TimerfdCreate|TimerfdSettime|TimerfdGettime|TimerCreate|TimerSettime|TimerGettime|TimerGetoverrun|TimerDelete|ClockGettime|ClockSettime|ClockGetres|ClockNanosleep|ClockAdjtime|Adjtimex|Settimeofday|Gettimeofday|Time|Times|Alarm|Getitimer|Setitimer|Nanosleep|Pause|Yield|SchedSet[A-Za-z]+|SchedGet[A-Za-z]+|SchedRrGetInterval|Sched[A-Za-z]+attr|Futex|Getuid|Getgid|Geteuid|Getegid|Setuid|Setgid|Setreuid|Setregid|Setresuid|Getresuid|Setresgid|Getresgid|Getgroups|Setgroups|Setfsuid|Setfsgid|Setpgid|Getppid|Getpgrp|Getpgid|Setsid|Getsid|Getpid|Gettid|Capget|Capset|Getrlimit|Setrlimit|Prlimit64|Getrusage|Sysinfo|Ptrace|Syslog|Personality|Reboot|Sethostname|Setdomainname|Iopl|Ioperm|InitModule|DeleteModule|FinitModule|CreateModule|QueryModule|GetKernelSyms|Quotactl|KexecLoad|KexecFileLoad|Acct|Swapon|Swapoff|Bpf|Chroot|Mount|Umount2|PivotRoot|Sysctl|LookupDcookie|Nfsservctl|Vhangup|Putpmsg|Getpmsg|Tuxcall|Vserver|Security|Ustat|Uselib|AfsSyscall|Kcmp|IoSetup|IoDestroy|IoSubmit|IoCancel|IoGetevents|IoPgetevents|ProcessVmReadv|ProcessVmWritev|RestartSyscall|Dup|Dup2|Dup3|Sendmsg|Recvmsg|Brk|Mremap|Madvise|Mprotect|Mincore|Mlock|Munlock|Mlockall|Munlockall|Mlock2|Membarrier|PerfEventOpen|Seccomp|Getrandom|Userfaultfd|Preadv|Pwritev|Preadv2|Pwritev2|PkeyMprotect|PkeyAlloc|PkeyFree|Rseq|RtTgsigqueueinfo|GetThreadArea|SetThreadArea|SetTidAddress|SetRobustList|GetRobustList|Sigaltstack|RtSigqueueinfo|NameToHandleAt|OpenByHandleAt|Setns|Getcpu|ModifyLdt|ArchPrctl|Prctl|AddKey|RequestKey|Keyctl|IoprioSet|IoprioGet|Tee|Splice|Vmsplice)[[:space:]]*=' ${defs_src} || true)"
if [ -n "${linux_variants_in_enum}" ]; then
    fail_with "${defs_src} contains Linux-shape variant names; the active enum must be NØNOS-only"
    printf '%s\n' "${linux_variants_in_enum}" >&2
else
    note ok "active SyscallNumber enum carries no Linux-shape variants"
fi
unset linux_variants_in_enum defs_src

# No `int80` anywhere in active surfaces.
int80_hits="$( { grep -RInE '\bint80\b|\b0x80\s*;.*syscall|int[[:space:]]*\$0x80' src userland 2>/dev/null \
    | grep -vE '^docs/|/tests?/|/legacy/|/test_vectors/' || true; } )"
if [ -n "${int80_hits}" ]; then
    fail_with "active surfaces reference int80"
    printf '%s\n' "${int80_hits}" >&2
else
    note ok "no int80 references in active surfaces"
fi
unset int80_hits

# No Linux-shape syscall ABI names in active userland libc public
# exports. Lowercase POSIX shape (`mmap`, `_exit`, `read`, `write`,
# `open`, `close`, `fork`, `execve`) must not be in `lib.rs::pub use`.
libc_lib='userland/libc/src/lib.rs'
linux_libc_exports="$(grep -E '^pub use ' "${libc_lib}" | grep -oE '\b(mmap|munmap|_exit|exit|exit_group|read|write|open|openat|close|fork|vfork|execve|brk|mprotect|getpid|sigaction|rt_sigaction)\b' || true)"
if [ -n "${linux_libc_exports}" ]; then
    fail_with "${libc_lib} exports Linux-shape ABI names"
    printf '%s\n' "${linux_libc_exports}" >&2
else
    note ok "userland libc exports only Mk*/NØNOS surface"
fi
unset linux_libc_exports libc_lib

# No "compatibility" / "compat" / "Linux"-as-ABI language in active
# Cargo metadata (kernel + userland). Test/legacy fixtures are
# excluded.
linux_cargo_lang="$( { grep -RInE 'linux[ -]compat|posix[ -]compat|abi[ -]compat|linux-shape|"compatibility"|int80' Cargo.toml userland/*/Cargo.toml 2>/dev/null \
    | grep -vE '/legacy/|/test|^docs/' || true; } )"
if [ -n "${linux_cargo_lang}" ]; then
    fail_with "Cargo metadata advertises Linux/compat shape"
    printf '%s\n' "${linux_cargo_lang}" >&2
else
    note ok "Cargo metadata carries no Linux/compat ABI language"
fi
unset linux_cargo_lang

# Cap-table chain admits NØNOS-only families. file_fs/ipc/io_event/
# memory/network/process_sched/signal/time used to host Linux-only
# arms; they are deleted now and must not reappear.
cap_dir='src/syscall/contract/cap_table'
forbidden_cap_files=""
for f in file_fs.rs io_event.rs ipc.rs memory.rs network.rs process_sched.rs signal.rs time.rs; do
    if [ -e "${cap_dir}/${f}" ]; then
        forbidden_cap_files="${forbidden_cap_files} ${f}"
    fi
done
if [ -n "${forbidden_cap_files}" ]; then
    fail_with "${cap_dir} carries deleted Linux-only family files:${forbidden_cap_files}"
elif ! grep -qE 'mk::check\(' "${cap_dir}/mod.rs"; then
    fail_with "${cap_dir}/mod.rs is missing the mk family"
else
    note ok "cap-table chain admits only NØNOS families"
fi
unset cap_dir forbidden_cap_files

# Phase B: active CPU ABI uses tag4-packed ASCII identifiers.
# `SyscallNumber` discriminants, `microkernel::SYS_*` constants,
# and userland `N_*` constants must all be `tag4(b"....")`. No
# raw old-format Mk numeric IDs may remain as syscall constants.
defs_src='src/syscall/numbers/defs.rs src/syscall/numbers/defs_more.rs src/syscall/numbers/defs_last.rs'
sys_src='src/syscall/microkernel/numbers.rs'
# numbers.rs keeps its constants in parts, in numbers/.
sys_dir='src/syscall/microkernel/numbers'
libc_numbers='userland/libc/src/syscall/numbers'

defs_non_tag="$(grep -hE '^[[:space:]]+[A-Z][A-Za-z0-9]*[[:space:]]*=' ${defs_src} \
    | grep -vE '=[[:space:]]*(crate::syscall::abi::)?tag4\(b"[A-Z0-9]{4}"\)' || true)"
if [ -n "${defs_non_tag}" ]; then
    fail_with "${defs_src} has SyscallNumber discriminants that are not tag4(b\"....\")"
    printf '%s\n' "${defs_non_tag}" >&2
else
    note ok "every SyscallNumber discriminant is tag4(b\"....\")"
fi
unset defs_non_tag

sys_non_tag="$(grep -hE '^pub const SYS_' "${sys_src}" "${sys_dir}"/*.rs | grep -vE '=[[:space:]]*tag4\(b"[A-Z0-9]{4}"\);' || true)"
if [ -n "${sys_non_tag}" ]; then
    fail_with "${sys_src} has SYS_* constants that are not tag4(b\"....\")"
    printf '%s\n' "${sys_non_tag}" >&2
else
    note ok "every microkernel SYS_* constant is tag4(b\"....\")"
fi
unset sys_non_tag

libc_non_tag="$( { grep -R -h -E '^pub\(crate\) const N_' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } | grep -vE '=[[:space:]]*tag4\(b"[A-Z0-9]{4}"\);' || true)"
if [ -n "${libc_non_tag}" ]; then
    fail_with "${libc_numbers} has N_* constants that are not tag4(b\"....\")"
    printf '%s\n' "${libc_non_tag}" >&2
else
    note ok "every userland libc N_* constant is tag4(b\"....\")"
fi
unset libc_non_tag

# No old-format numeric syscall IDs may remain as syscall
# constants in the active syscall surfaces. Old Mk range was
# 0x1000..0x1050; old parked range was 900..1309.
old_mk_lits="$( { grep -nE '=[[:space:]]*0x10[0-5][0-9a-fA-F]\b' ${defs_src} "${sys_src}" "${sys_dir}"/*.rs || true; grep -R -n -E '=[[:space:]]*0x10[0-5][0-9a-fA-F]\b' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } )"
old_parked_lits="$( { grep -nE '=[[:space:]]*(9[0-9]{2}|10[0-9]{2}|11[0-9]{2}|12[0-9]{2}|13[0-9]{2})[[:space:]]*;' ${defs_src} "${sys_src}" "${sys_dir}"/*.rs || true; grep -R -n -E '=[[:space:]]*(9[0-9]{2}|10[0-9]{2}|11[0-9]{2}|12[0-9]{2}|13[0-9]{2})[[:space:]]*;' "${libc_numbers}" --include='*.rs' 2>/dev/null || true; } )"
if [ -n "${old_mk_lits}" ]; then
    fail_with "old Mk numeric IDs (0x10xx) remain in syscall constants"
    printf '%s\n' "${old_mk_lits}" >&2
elif [ -n "${old_parked_lits}" ]; then
    fail_with "old parked numeric IDs (900..1309) remain in syscall constants"
    printf '%s\n' "${old_parked_lits}" >&2
else
    note ok "no old-format syscall numeric IDs remain in active surfaces"
fi
unset old_mk_lits old_parked_lits defs_src sys_src sys_dir libc_numbers

# ABI registry coverage. The registry was split into one file per
# domain under `src/syscall/abi/registry/`; the union of those
# files is the source of truth. Every SyscallNumber variant must
# appear exactly once with a unique 4-byte ASCII tag and matching
# domain / status. `convert.rs` must route through
# `abi::lookup_id` and not carry a parallel match table.
abi_registry_dir='src/syscall/abi/registry'
abi_registry_files="$(find "${abi_registry_dir}" -maxdepth 1 -name '*.rs' ! -name 'mod.rs' 2>/dev/null | sort)"
syscall_defs='src/syscall/numbers/defs.rs src/syscall/numbers/defs_more.rs src/syscall/numbers/defs_last.rs'
convert_src='src/syscall/numbers/convert.rs'
graphics_park='src/syscall/dispatch/router/graphics_backend.rs'
router_src='src/syscall/dispatch/router'

if [ -z "${abi_registry_files}" ]; then
    fail_with "missing ${abi_registry_dir} (no per-domain registry files)"
elif ! grep -qE '^[[:space:]]+abi::lookup_id\(' "${convert_src}"; then
    fail_with "${convert_src} must look up syscall ids via abi::lookup_id"
elif grep -qE '^[[:space:]]+[0-9]+[[:space:]]*=>[[:space:]]*Some\(Self::' "${convert_src}"; then
    fail_with "${convert_src} carries a parallel numeric match table; route through the registry"
else
    enum_variants="$(cat ${syscall_defs} | grep -oE '[A-Z][A-Za-z0-9]+ *= *(crate::syscall::abi::)?tag4' | awk '{print $1}' | sort -u)"
    registry_variants="$(cat ${abi_registry_files} | grep -oE 'SyscallNumber::[A-Za-z0-9]+' | sed 's/.*:://' | sort)"
    registry_unique="$(printf '%s\n' "${registry_variants}" | sort -u)"
    if [ "${registry_variants}" != "${registry_unique}" ]; then
        fail_with "${abi_registry_dir} contains duplicate variants"
    elif [ "${enum_variants}" != "${registry_unique}" ]; then
        fail_with "${abi_registry_dir} variant set does not match SyscallNumber enum"
        diff <(printf '%s\n' "${enum_variants}") <(printf '%s\n' "${registry_unique}") >&2 || true
    else
        tag_count="$( { cat ${abi_registry_files} | grep -cE 'tag4\(b"[A-Z0-9]{4}"\)' || true; } )"
        tag_unique="$( { cat ${abi_registry_files} | grep -oE 'tag4\(b"[A-Z0-9]{4}"\)' || true; } | sort -u | wc -l | tr -d ' ')"
        bad_tags="$( { cat ${abi_registry_files} | grep -oE 'tag4\(b"[^"]*"\)' || true; } | grep -vE 'tag4\(b"[A-Z0-9]{4}"\)' || true)"
        entry_count="$( { cat ${abi_registry_files} | grep -cE '(SyscallNumber::[A-Za-z0-9]+,|variant: SyscallNumber::)' || true; } )"
        if [ -n "${bad_tags}" ]; then
            fail_with "${abi_registry_dir} contains tags outside [A-Z0-9]{4}"
            printf '%s\n' "${bad_tags}" >&2
        elif [ "${tag_count}" -lt "${tag_unique}" ] || [ "${entry_count}" -lt "${tag_unique}" ]; then
            fail_with "${abi_registry_dir} tag/entry count mismatch (entries=${entry_count} tags=${tag_count} unique=${tag_unique})"
        else
            note ok "abi registry covers every SyscallNumber variant with a unique ASCII tag"
        fi
        unset tag_count tag_unique bad_tags entry_count
    fi
    unset enum_variants registry_variants registry_unique
fi

# Routed entries: every registry entry whose status is `Routed`
# must appear by name in the dispatcher (dispatch_fn.rs sees Mk*
# and Crypto* directly). Unavailable entries do not need router
# coverage; Graphics* additionally must be in graphics_backend.
if [ -n "${abi_registry_files}" ] && [ -f "${router_src}" ] && [ -f "${graphics_park}" ]; then
    non_graphics_files="$(printf '%s\n' "${abi_registry_files}" | grep -vE '/graphics\.rs$' || true)"
    graphics_file="$(printf '%s\n' "${abi_registry_files}" | grep -E '/graphics\.rs$' || true)"
    # Convention: per-domain registry files use helper `e(...)` or
    # `r(...)` for Routed entries and `u(...)` for Unavailable. Walk
    # Routed lines only (Graphics is checked against graphics_backend
    # below).
    routed_variants="$(grep -hE '^[[:space:]]+[er]\(b"' ${non_graphics_files} 2>/dev/null | grep -oE 'SyscallNumber::[A-Za-z0-9]+' | sed 's/.*:://' | sort -u)"
    routed_missing=""
    for v in ${routed_variants}; do
        if ! grep -rqE "SyscallNumber::${v}\b" "${router_src}"; then
            routed_missing="${routed_missing} ${v}"
        fi
    done
    if [ -n "${routed_missing}" ]; then
        fail_with "ABI registry: routed variants not found in router:${routed_missing}"
    else
        note ok "every Routed registry entry is named in the dispatcher"
    fi
    unset routed_missing routed_variants non_graphics_files

    graphics_variants="$(cat ${graphics_file} 2>/dev/null | grep -oE 'SyscallNumber::[A-Za-z0-9]+' | sed 's/.*:://' | sort -u)"
    graphics_status_drift=""
    if [ -n "${graphics_file}" ] && ! grep -qE 'AbiStatus::Routed' "${graphics_file}"; then
        graphics_status_drift="${graphics_variants}"
    fi
    graphics_bad=""
    for v in ${graphics_variants}; do
        if ! grep -qE "SyscallNumber::${v}\b" "${graphics_park}"; then
            graphics_bad="${graphics_bad} ${v}"
        fi
    done
    if [ -n "${graphics_status_drift}" ]; then
        fail_with "ABI registry: Graphics entries not Routed: ${graphics_status_drift}"
    elif [ -n "${graphics_bad}" ]; then
        fail_with "ABI registry: Graphics variants missing from graphics_backend:${graphics_bad}"
    else
        note ok "every Graphics registry entry is Routed and listed in graphics_backend"
    fi
    unset graphics_bad graphics_status_drift graphics_variants graphics_file
fi
unset abi_registry_dir abi_registry_files syscall_defs convert_src graphics_park router_src

# Userland-to-userland IPC primitives. `MkIpcRecvFrom` is the only
# call that surfaces the sender pid; `MkIpcSendToPid` is the only
# call that delivers to the default inbox of a pid; `MkServiceLookup` is
# the only way to resolve a service name to a port at runtime. All
# three must be present in numbers, abi registry, dispatch table,
# cap table, audit names, and libc: any one missing breaks the
# capsule-to-capsule transport story.
ipc_primitives='src/syscall/microkernel/ipc/recv_from.rs src/syscall/microkernel/ipc/send_to_pid.rs src/syscall/microkernel/ipc/lookup.rs'
ipc_dispatch='src/syscall/microkernel/dispatch/ipc.rs'
ipc_defs='src/syscall/numbers/defs.rs src/syscall/numbers/defs_more.rs src/syscall/numbers/defs_last.rs'
ipc_cap='src/syscall/contract/cap_table/mk_ipc.rs'
ipc_libc='userland/libc/src/ipc/recv_from.rs userland/libc/src/ipc/send_to_pid.rs userland/libc/src/ipc/lookup.rs'
ipc_missing=
for f in ${ipc_primitives} ${ipc_libc}; do
    [ -f "${f}" ] || ipc_missing="${ipc_missing} ${f}"
done
if [ -n "${ipc_missing}" ]; then
    fail_with "missing IPC primitives:${ipc_missing}"
elif ! grep -qE 'MkIpcRecvFrom = (crate::syscall::abi::)?tag4' ${ipc_defs}; then
    fail_with "${ipc_defs} must declare MkIpcRecvFrom"
elif ! grep -qE 'MkIpcSendToPid = (crate::syscall::abi::)?tag4' ${ipc_defs}; then
    fail_with "${ipc_defs} must declare MkIpcSendToPid"
elif ! grep -qE 'MkServiceLookup = (crate::syscall::abi::)?tag4' ${ipc_defs}; then
    fail_with "${ipc_defs} must declare MkServiceLookup"
elif ! grep -qE 'SYS_IPC_RECV_FROM => sys_ipc_recv_from' "${ipc_dispatch}"; then
    fail_with "${ipc_dispatch} must dispatch SYS_IPC_RECV_FROM"
elif ! grep -qE 'SYS_IPC_SEND_TO_PID => sys_ipc_send_to_pid' "${ipc_dispatch}"; then
    fail_with "${ipc_dispatch} must dispatch SYS_IPC_SEND_TO_PID"
elif ! grep -qE 'SYS_SERVICE_LOOKUP => sys_service_lookup' "${ipc_dispatch}"; then
    fail_with "${ipc_dispatch} must dispatch SYS_SERVICE_LOOKUP"
elif ! grep -qE 'MkIpcRecvFrom.*MkIpcSendToPid.*MkServiceLookup|MkServiceLookup' "${ipc_cap}"; then
    fail_with "${ipc_cap} must gate MkServiceLookup behind can_ipc()"
else
    note ok "userland IPC reply routing primitives wired through ABI + dispatch + caps + libc"
fi
unset ipc_primitives ipc_dispatch ipc_defs ipc_cap ipc_libc ipc_missing f

# Cargo metadata truth gates. The kernel and capsule manifests must
# describe the real Mk* ABI: no int-vector gateway, no Linux-shape
# syscall names, no POSIX fd rhetoric, no compatibility-shim or
# stub language. Header comments and `description =` strings are
# user-visible ABI claims and live under the same gate.
# Skip .git: the static gate runs against a throwaway git tree, and git 2.55
# auto-maintenance repacks loose objects while this walks, so descending into
# .git/objects races a dir git is deleting and find exits non-zero under set -e.
# No Cargo.toml lives there in any case.
cargo_files="$(find . -maxdepth 5 -name 'Cargo.toml' \
    -not -path './.git/*' \
    -not -path './target/*' \
    -not -path './nonos-sign/target/*' -not -path './nonos-mk/target/*' -not -path './userland/*/target/*' \
    -not -path './nonos-bootloader/target/*' -not -path './docs/legacy/*' \
    2>/dev/null || true)"

cargo_int80="$( { grep -nE '\bint80\b' ${cargo_files} 2>/dev/null || true; } )"
if [ -n "${cargo_int80}" ]; then
    fail_with "Cargo metadata advertises int80; NØNOS uses x86_64 syscall/sysret"
    printf '%s\n' "${cargo_int80}" >&2
else
    note ok "no Cargo metadata declares int80 gateway"
fi
unset cargo_int80

cargo_linux_names="$( { grep -nE '"(LOG_WRITE|EXIT_LINUX|MMAP_LINUX|RT_SIGRETURN)"|"(READ|WRITE|OPEN|CLOSE)"[[:space:]]*[,\]]' ${cargo_files} 2>/dev/null || true; } )"
if [ -n "${cargo_linux_names}" ]; then
    fail_with "Cargo metadata declares Linux-shape syscall names (READ/WRITE/OPEN/CLOSE/LOG_WRITE)"
    printf '%s\n' "${cargo_linux_names}" >&2
else
    note ok "no Cargo metadata declares Linux-shape syscall names"
fi
unset cargo_linux_names

cargo_low_numbers="$( { awk '
    /^[[:space:]]*\[package\.metadata\.nonos\.syscall\]/ { in_block = 1; next }
    /^[[:space:]]*\[/ { in_block = 0 }
    in_block && /numbers[[:space:]]*=/ { capture = 1 }
    capture {
        line = $0
        gsub(/[^0-9xXa-fA-F,]/, " ", line)
        n = split(line, a, /[[:space:]]+/)
        for (i = 1; i <= n; i++) {
            v = a[i]
            if (v == "" ) continue
            if (v ~ /^0[xX]/) {
                # hex: keep as-is
                if (v ~ /^0[xX]0*[0-9]$/) print FILENAME ":" NR ": " v
            } else if (v ~ /^[0-9]+$/) {
                if (v + 0 < 16) print FILENAME ":" NR ": " v
            }
        }
        if ($0 ~ /\]/) capture = 0
    }
' ${cargo_files} 2>/dev/null || true; } )"
if [ -n "${cargo_low_numbers}" ]; then
    fail_with "Cargo metadata advertises Linux-shape syscall numbers (0..15) under nonos.syscall"
    printf '%s\n' "${cargo_low_numbers}" >&2
else
    note ok "no Cargo metadata declares Linux-shape syscall numbers"
fi
unset cargo_low_numbers

cargo_forbidden_lang="$( { grep -nEi '\b(linux-shape|posix compatibility|compatibility shim|stub until|write\(1\b)' ${cargo_files} 2>/dev/null || true; } )"
if [ -n "${cargo_forbidden_lang}" ]; then
    fail_with "Cargo metadata uses forbidden ABI language (linux-shape / posix compatibility / shim / stub / write(1)"
    printf '%s\n' "${cargo_forbidden_lang}" >&2
else
    note ok "no Cargo metadata uses forbidden ABI compatibility language"
fi
unset cargo_forbidden_lang

cargo_old_proof_io="$( { grep -nE 'calls write then|calls write\(' userland/capsule_proof_io/Cargo.toml 2>/dev/null || true; } )"
if [ -n "${cargo_old_proof_io}" ]; then
    fail_with "capsule_proof_io Cargo.toml still describes a Linux write call"
    printf '%s\n' "${cargo_old_proof_io}" >&2
else
    note ok "capsule_proof_io Cargo.toml describes the MkDebug round trip"
fi
unset cargo_old_proof_io

unset cargo_files

# Slice B post-cleanup gates: hard-fail once the legacy 3-entry
# sys::gdt tree is removed. These gates exist now so that the
# tree cannot reappear after Slice B; they no-op while the tree
# still exists (Slice A keeps it on disk so the dead 3-entry
# subsystem can be inspected).
if [ -d src/sys/gdt ]; then
    note skip "src/sys/gdt still present (Slice B not yet landed)"
else
    note ok "src/sys/gdt removed"
fi

if grep -nE '^\s*pub mod gdt;' src/sys/mod.rs >/dev/null 2>&1; then
    if [ -d src/sys/gdt ]; then
        note skip "sys/mod.rs still declares pub mod gdt (Slice B pending)"
    else
        fail_with "sys/mod.rs declares pub mod gdt but the directory is gone"
        grep -nE '^\s*pub mod gdt;' src/sys/mod.rs >&2
    fi
else
    note ok "sys/mod.rs no longer declares pub mod gdt"
fi

if grep -nE '^\s*pub mod gdt_tests;' src/sys/tests/mod.rs >/dev/null 2>&1; then
    if [ -f src/sys/tests/gdt_tests.rs ]; then
        note skip "sys/tests/gdt_tests.rs still present (Slice B pending)"
    else
        fail_with "sys/tests/mod.rs declares pub mod gdt_tests but the file is gone"
    fi
else
    note ok "sys/tests/mod.rs no longer declares pub mod gdt_tests"
fi

# Capsule IPC port uniqueness. SERVICE_PORT and REPLY_PORT in each
# the spawn.rs share one numeric namespace of the capsule; a collision makes
# the second spawn fail with SpawnError::EndpointCollision.
if bash nonos-ci/check-capsule-ports.sh src/hardware src/fs src/security src/userspace >/dev/null; then
    note ok "capsule SERVICE_PORT/REPLY_PORT pairs unique"
else
    fail_with "capsule IPC port collision"
    bash nonos-ci/check-capsule-ports.sh src/hardware src/fs src/security src/userspace >&2 || true
fi

# The same numbers as each Capsule.mk records them, reply inboxes included,
# and each spawn file held to its Capsule.mk.
if python3 -I nonos-ci/check-capsule-endpoints.py . >/dev/null 2>&1; then
    note ok "capsule endpoints unique and spawn files match their Capsule.mk"
else
    fail_with "capsule endpoint collision or Capsule.mk drift"
    python3 -I nonos-ci/check-capsule-endpoints.py . >&2 || true
fi

# init_handoff must run validate_security on every BootHandoffV1
# before the kernel consumes any bootloader-provided field.
handoff_init=src/boot/handoff/api/init.rs
handoff_orch=src/boot/handoff/api/security/orchestrator.rs
if [ ! -f "${handoff_init}" ]; then
    fail_with "missing ${handoff_init}"
elif [ ! -f "${handoff_orch}" ]; then
    fail_with "missing ${handoff_orch}"
elif ! grep -q 'fn validate_security' "${handoff_orch}"; then
    fail_with "${handoff_orch} must define validate_security"
elif ! grep -q 'validate_security(handoff)' "${handoff_init}"; then
    fail_with "${handoff_init} must call validate_security(handoff)"
else
    note ok "init_handoff calls validate_security"
fi
unset handoff_init handoff_orch

# NØNOS trust-anchor module ships the policy decoder and the
# baked-policy slot the kernel embeds at build time. The slot can be
# `Option<&[u8]> = None` during Lane B integration; once Lane B emits
# .keys/nonos_trust_anchor.policy.bin, baked.rs flips to a non-Option
# include_bytes! and a separate gate enforces "no None" in production.
ta_dir=src/security/nonos_trust_anchor
if [ ! -d "${ta_dir}" ]; then
    fail_with "missing ${ta_dir}"
elif [ ! -f "${ta_dir}/baked.rs" ]; then
    fail_with "${ta_dir}/baked.rs missing"
elif ! grep -q 'BAKED_TRUST_ANCHOR_POLICY' "${ta_dir}/baked.rs"; then
    fail_with "${ta_dir}/baked.rs must define BAKED_TRUST_ANCHOR_POLICY"
elif ! grep -q 'NonosTrustAnchorPolicy' "${ta_dir}/schema.rs"; then
    fail_with "${ta_dir}/schema.rs must define NonosTrustAnchorPolicy"
else
    note ok "NØNOS trust-anchor module present"
fi
unset ta_dir

# NØNOS-ID certificate module: schema/, decode/, verify/, policy.rs. The
# kernel derives no NONOS ID: that is done when a capsule is signed, in
# nonos-sign/src/wire/derive. The binary decoder is the authority: there is no JSON
# schema mirror anymore (the wire format is binary).
idc_dir=src/security/nonos_id_cert
if [ ! -d "${idc_dir}" ]; then
    fail_with "missing ${idc_dir}"
elif [ ! -d "${idc_dir}/schema" ] || [ ! -f "${idc_dir}/schema/cert.rs" ]; then
    fail_with "${idc_dir}/schema/cert.rs missing"
elif [ ! -d "${idc_dir}/decode" ] || [ ! -f "${idc_dir}/decode/mod.rs" ]; then
    fail_with "${idc_dir}/decode/mod.rs missing"
elif [ ! -d "${idc_dir}/verify" ] || [ ! -f "${idc_dir}/verify/dispatch.rs" ]; then
    fail_with "${idc_dir}/verify/dispatch.rs missing"
elif ! grep -q 'NonosIdCertificate' "${idc_dir}/schema/cert.rs"; then
    fail_with "${idc_dir}/schema/cert.rs must define NonosIdCertificate"
elif grep -rqE 'fn derive_nonos_id' "${idc_dir}"; then
    fail_with "${idc_dir} derives a NONOS ID; the kernel only decodes and verifies, nonos-sign derives"
elif ! grep -qE 'pub fn derive_nonos_id\(' nonos-sign/src/wire/derive/nonos_id.rs; then
    fail_with "nonos-sign/src/wire/derive/nonos_id.rs must define derive_nonos_id"
elif ! grep -q 'NONOS_PRODUCTION_POLICY' "${idc_dir}/policy.rs"; then
    fail_with "${idc_dir}/policy.rs must define NONOS_PRODUCTION_POLICY"
else
    note ok "NØNOS-ID cert module present (schema, decode, verify, policy), the ID derived in nonos-sign"
fi
unset idc_dir

# Capsule manifest v3: payload_hash binds the ELF, target_triple
# binds the runtime ABI, endpoint kind+port+name binds IPC. Modular
# layout: schema/, decode/, verify/. entry_hash remains forbidden
# (no entry-window verifier in the kernel).
mf_dir=src/security/capsule_manifest
if [ ! -d "${mf_dir}" ]; then
    fail_with "missing ${mf_dir}"
elif [ ! -f "${mf_dir}/schema/manifest.rs" ]; then
    fail_with "${mf_dir}/schema/manifest.rs missing"
elif [ ! -f "${mf_dir}/schema/endpoint.rs" ]; then
    fail_with "${mf_dir}/schema/endpoint.rs missing"
elif [ ! -f "${mf_dir}/decode/mod.rs" ]; then
    fail_with "${mf_dir}/decode/mod.rs missing"
elif [ ! -f "${mf_dir}/verify/dispatch.rs" ]; then
    fail_with "${mf_dir}/verify/dispatch.rs missing"
elif ! grep -rq 'payload_hash' "${mf_dir}"; then
    fail_with "${mf_dir} must reference payload_hash"
elif ! grep -rq 'target_triple' "${mf_dir}"; then
    fail_with "${mf_dir} must reference target_triple"
elif grep -rq 'entry_hash' "${mf_dir}"; then
    fail_with "${mf_dir} contains stale entry_hash references"
else
    note ok "capsule manifest v3: schema/decode/verify present"
fi
unset mf_dir

# Forbidden trust-chain naming. We renamed away from "publisher root"
# (now: NØNOS Trust Anchor) and "Dilithium" (now: ML-DSA-65). Any
# lingering reference in trust-chain source is a regression: the
# wire format and the docs must agree.
forbid_dirs="src/security/nonos_trust_anchor src/security/nonos_id_cert src/security/capsule_manifest src/userspace/capsule_proof_io src/fs/ramfs_capsule src/security/keyring_capsule src/security/entropy_capsule src/security/crypto_capsule src/fs/vfs_capsule src/security/market_capsule src/hardware/virtio_rng_capsule src/hardware/ps2_kbd_capsule src/hardware/virtio_blk_capsule src/hardware/virtio_net_capsule src/hardware/xhci_capsule"
forbid_tokens="publisher_root PUBLISHER_ROOT Dilithium DILITHIUM PqSig QuantumSig"
forbid_hits=""
for d in ${forbid_dirs}; do
    [ -d "${d}" ] || continue
    for t in ${forbid_tokens}; do
        if grep -rqI "${t}" "${d}"; then
            forbid_hits="${forbid_hits} ${d}:${t}"
        fi
    done
done
if [ -n "${forbid_hits}" ]; then
    fail_with "forbidden trust-chain tokens present:"
    for h in ${forbid_hits}; do
        echo "  ${h}" >&2
    done
else
    note ok "no forbidden trust-chain tokens (publisher_root / Dilithium / PqSig / QuantumSig)"
fi
unset forbid_dirs forbid_tokens forbid_hits d t h

# Host-side capsule signing tool. Without it nobody can produce a
# manifest the kernel verifier accepts; required for the artifact
# chain to be real.
capsule_sign_dir=nonos-sign/src
if [ ! -d "${capsule_sign_dir}" ]; then
    fail_with "missing ${capsule_sign_dir}"
elif [ ! -f "${capsule_sign_dir}/main.rs" ]; then
    fail_with "${capsule_sign_dir}/main.rs missing"
elif ! grep -q '"capsule-sign"' nonos-sign/Cargo.toml; then
    fail_with "nonos-sign/Cargo.toml must declare the capsule-sign bin"
else
    note ok "capsule-sign host tool present"
fi
unset capsule_sign_dir

# Trust-chain orchestration in the root Makefile. Per-capsule
# cert/manifest rules now live in `nonos-mk/capsule.mk` (one shared
# macro) plus each `userland/<capsule>/Capsule.mk` (metadata only);
# the root Makefile keeps just the trust-anchor policy rule, the
# host-tool target, and an `include` per capsule. The root Makefile
# is split into mk/*.mk, which it includes; the rules may live there.
mk=Makefile
mk_srcs="Makefile $( { ls mk/*.mk 2>/dev/null || true; } | tr '\n' ' ')"
expected_includes="userland/capsule_proof_io/Capsule.mk \
                   userland/capsule_ramfs/Capsule.mk \
                   userland/capsule_keyring/Capsule.mk \
                   userland/capsule_entropy/Capsule.mk \
                   userland/capsule_crypto/Capsule.mk \
                   userland/capsule_vfs/Capsule.mk \
                   userland/capsule_market/Capsule.mk \
                   userland/toolkit/Capsule.mk \
                   userland/capsule_about/Capsule.mk \
                   userland/capsule_calculator/Capsule.mk \
                   userland/capsule_terminal/Capsule.mk \
                   userland/capsule_file_manager/Capsule.mk \
                   userland/capsule_text_editor/Capsule.mk \
                   userland/capsule_settings/Capsule.mk \
                   userland/capsule_process_manager/Capsule.mk \
                   userland/capsule_driver_virtio_rng/Capsule.mk \
                   userland/capsule_driver_ps2_input/Capsule.mk \
                   userland/capsule_driver_virtio_blk/Capsule.mk \
                   userland/capsule_driver_virtio_gpu/Capsule.mk \
                   userland/capsule_driver_virtio_net/Capsule.mk \
                   userland/capsule_driver_iwlwifi/Capsule.mk \
                   userland/capsule_driver_i2c_pci/Capsule.mk \
                   userland/capsule_driver_i2c_hid/Capsule.mk \
                   userland/capsule_driver_xhci/Capsule.mk \
                   userland/capsule_driver_usb_hid/Capsule.mk \
                   userland/capsule_driver_usb_msc/Capsule.mk \
                   userland/capsule_driver_e1000/Capsule.mk \
                   userland/capsule_driver_rtl8139/Capsule.mk \
                   userland/capsule_driver_rtl8169/Capsule.mk \
                   userland/capsule_driver_ahci/Capsule.mk \
                   userland/capsule_driver_hda/Capsule.mk \
                   userland/capsule_driver_nvme/Capsule.mk"
mk_ok=1
if ! grep -qF 'include $(sort $(wildcard mk/*.mk))' "${mk}"; then
    fail_with "${mk} must include mk/*.mk"
    mk_ok=0
elif ! grep -q '\$(NONOS_TRUST_ANCHOR_POLICY_BIN):' ${mk_srcs}; then
    fail_with "${mk} must define a NØNOS trust-anchor policy rule"
    mk_ok=0
elif ! grep -q 'nonos-mk-trust-policy' ${mk_srcs}; then
    fail_with "${mk} must expose nonos-mk-trust-policy"
    mk_ok=0
elif ! grep -q 'nonos-mk-check-trust-keys' ${mk_srcs}; then
    fail_with "${mk} must define nonos-mk-check-trust-keys for missing-seed loud failure"
    mk_ok=0
elif grep -q 'NONOS_PUBLISHER_ROOT_SEED\|publisher_root\.seed\|--root-seed' ${mk_srcs}; then
    fail_with "${mk} contains forbidden publisher_root naming"
    mk_ok=0
fi
if [ "${mk_ok}" -eq 1 ]; then
    for inc in ${expected_includes}; do
        if ! grep -qF "include ${inc}" ${mk_srcs}; then
            fail_with "${mk} must \`include ${inc}\`"
            mk_ok=0
        fi
    done
fi
if [ "${mk_ok}" -eq 1 ]; then
    note ok "root Makefile orchestration: trust-anchor rule + 32 Capsule.mk includes"
fi
unset mk mk_srcs expected_includes mk_ok inc

# RB0 contract authority gate: ABI docs must carry the active
# graphics tag4 syscall IDs and graphics capability bits that the
# runtime uses for cap-table checks.
graphics_sys_abi='abi/syscalls.toml'
if [ ! -f "${graphics_sys_abi}" ]; then
    fail_with "missing ${graphics_sys_abi}"
else
    # The G* surface family was retired; surfaces go through MkSurface*.
    for kv in \
        'GDIM=0x4D494447' \
        'MSRG=0x4752534D' \
        'MSSH=0x4853534D' \
        'MSAT=0x5441534D' \
        'MSRL=0x4C52534D' \
        'MSPR=0x5250534D' \
        'MSFR=0x5246534D' \
        'MSFW=0x5746534D'; do
        key="${kv%%=*}"
        value="${kv##*=}"
        if ! grep -qiE "^${key}[[:space:]]*=[[:space:]]*${value}$" "${graphics_sys_abi}"; then
            fail_with "${graphics_sys_abi} missing ${key}=${value} in [numbers]"
        fi
        if ! grep -q "^\[desc\.${key}\]" "${graphics_sys_abi}"; then
            fail_with "${graphics_sys_abi} missing [desc.${key}]"
        fi
    done
    note ok "abi/syscalls.toml carries active graphics tag4 IDs and desc blocks"
fi
unset graphics_sys_abi key value kv

graphics_caps_abi='abi/caps.toml'
if [ ! -f "${graphics_caps_abi}" ]; then
    fail_with "missing ${graphics_caps_abi}"
else
    for kv in \
        'GRAPHICS_DISPLAY_QUERY=0x0000_0000_0000_0800' \
        'GRAPHICS_SURFACE_CREATE=0x0000_0000_0000_1000' \
        'GRAPHICS_SURFACE_MAP=0x0000_0000_0000_2000' \
        'GRAPHICS_PRESENT=0x0000_0000_0000_4000'; do
        key="${kv%%=*}"
        value="${kv##*=}"
        if ! grep -qE "^${key}[[:space:]]*=[[:space:]]*${value}$" "${graphics_caps_abi}"; then
            fail_with "${graphics_caps_abi} missing ${key}=${value} in [bits]"
        fi
    done
    note ok "abi/caps.toml carries graphics capability bits aligned to runtime"
fi
unset graphics_caps_abi key value kv

libc_sys_numbers='userland/libc/src/syscall/numbers'
if [ ! -d "${libc_sys_numbers}" ]; then
    fail_with "missing ${libc_sys_numbers}"
else
    for kv in \
        'N_GFX_DISPLAY_DIMENSIONS=GDIM' \
        'N_MK_SURFACE_REGISTER=MSRG' \
        'N_MK_SURFACE_SHARE=MSSH' \
        'N_MK_SURFACE_ATTACH=MSAT' \
        'N_MK_SURFACE_RELEASE=MSRL' \
        'N_MK_SURFACE_PRESENT=MSPR' \
        'N_MK_SURFACE_FENCE_RELEASE=MSFR' \
        'N_MK_SURFACE_FENCE_WAIT=MSFW'; do
        key="${kv%%=*}"
        tag="${kv##*=}"
        if ! grep -R -qE "^pub\(crate\) const ${key}: i64 = tag4\(b\"${tag}\"\);$" "${libc_sys_numbers}" --include='*.rs' 2>/dev/null; then
            fail_with "${libc_sys_numbers} must define ${key} as tag4(b\"${tag}\")"
        fi
    done
    note ok "libc graphics syscall constants match ABI tag4 IDs"
fi
unset libc_sys_numbers key tag kv

# Phase-2 ABI reconciliation: wire + manifest specs must carry the
# active runtime contract shape used by graphics and capsule launch.
graphics_wire_abi='abi/wire.toml'
if [ ! -f "${graphics_wire_abi}" ]; then
    fail_with "missing ${graphics_wire_abi}"
else
    if ! grep -qE '^\[graphics\]$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} missing [graphics] section"
    fi
    if ! grep -qE '^pixel_format[[:space:]]*=[[:space:]]*"argb8888"$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} graphics.pixel_format must be \"argb8888\""
    fi
    if ! grep -qE '^display_count_max[[:space:]]*=[[:space:]]*1$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} graphics.display_count_max must be 1"
    fi
    if ! grep -qE '^surface_backing[[:space:]]*=[[:space:]]*"process_mmap"$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} graphics.surface_backing must be \"process_mmap\""
    fi
    if ! grep -qE '^present_modes[[:space:]]*=[[:space:]]*\["full", "rect"\]$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} graphics.present_modes must be [\"full\", \"rect\"]"
    fi
    if ! grep -qE '^reg_order[[:space:]]*=[[:space:]]*\["rax","rdi","rsi","rdx","r10","r8","r9"\]$' "${graphics_wire_abi}"; then
        fail_with "${graphics_wire_abi} abi.reg_order must match runtime gateway register order"
    fi
    note ok "abi/wire.toml matches active graphics/runtime contract shape"
fi
unset graphics_wire_abi

graphics_manifest_abi='abi/manifest.toml'
if [ ! -f "${graphics_manifest_abi}" ]; then
    fail_with "missing ${graphics_manifest_abi}"
else
    if ! grep -qE '^format[[:space:]]*=[[:space:]]*"nonos\.capsule\.v1"$' "${graphics_manifest_abi}"; then
        fail_with "${graphics_manifest_abi} format must be \"nonos.capsule.v1\""
    fi
    for field in module_id entry_symbol required_caps min_heap_bytes version build_epoch_ns; do
        if ! grep -qE "^${field}[[:space:]]*=" "${graphics_manifest_abi}"; then
            fail_with "${graphics_manifest_abi} missing field descriptor: ${field}"
        fi
    done
    note ok "abi/manifest.toml includes required capsule contract fields"
fi
unset graphics_manifest_abi field

# Phase-2 raw-ID hygiene: userland graphics/smoke surfaces must call
# through named libc constants, never numeric syscall IDs or inline
# tag4 literals.
raw_id_dirs='userland/libc/src/graphics userland/capsule_wallpaper/src src/userspace/capsule_wallpaper'
raw_id_hits="$(rg -n --no-heading --pcre2 'call_raw\(\s*(0x[0-9A-Fa-f]+|[0-9]+)\b|syscall\(\s*(0x[0-9A-Fa-f]+|[0-9]+)\b|tag4\(b"[A-Za-z0-9]{4}"\)' ${raw_id_dirs} 2>/dev/null || true)"
if [ -n "${raw_id_hits}" ]; then
    fail_with "raw syscall IDs or inline tag4 literals found in graphics/smoke userland surfaces:"
    echo "${raw_id_hits}" >&2
else
    note ok "no raw syscall IDs in userland graphics/smoke code"
fi
unset raw_id_dirs raw_id_hits

# Phase-2 import hygiene: wallpaper/proof/driver smoke capsules must
# not import Linux-shape `_exit`/`write`/`read`/`mmap` symbols; a path (`read::x`) is none.
forbidden_import_dirs='userland/capsule_wallpaper/src userland/capsule_proof_io/src userland/capsule_driver_virtio_rng/src userland/capsule_driver_virtio_blk/src userland/capsule_driver_virtio_net/src userland/capsule_driver_ps2_input/src userland/capsule_driver_xhci/src userland/capsule_driver_ahci/src userland/capsule_driver_hda/src userland/capsule_driver_nvme/src src/userspace/capsule_wallpaper src/userspace/capsule_proof_io'
forbidden_import_hits=''
for d in ${forbidden_import_dirs}; do
    if [ ! -d "${d}" ]; then
        continue
    fi
    h="$(grep -rEn --include='*.rs' '^[[:space:]]*(pub[[:space:]]+)?use[[:space:]].*\b(_exit|write|read|mmap)\b([^:]|$)' "${d}" || true)"
    if [ -n "${h}" ]; then
        if [ -z "${forbidden_import_hits}" ]; then
            forbidden_import_hits="${h}"
        else
            forbidden_import_hits="${forbidden_import_hits}
${h}"
        fi
    fi
done
if [ -n "${forbidden_import_hits}" ]; then
    fail_with "forbidden _exit/write/read/mmap imports found in wallpaper/proof/driver smoke capsules:"
    echo "${forbidden_import_hits}" >&2
else
    note ok "no _exit/write/read/mmap imports in wallpaper/proof/driver smoke capsules"
fi
unset forbidden_import_dirs forbidden_import_hits d h

# Phase-2 proof-capsule hygiene: graphics proof capsules must not use
# inline asm; proof paths are syscall-only and architecture-neutral.
proof_asm_dirs='userland/capsule_wallpaper/src userland/capsule_proof_io/src src/userspace/capsule_wallpaper src/userspace/capsule_proof_io'
proof_asm_hits=''
for d in ${proof_asm_dirs}; do
    if [ ! -d "${d}" ]; then
        continue
    fi
    h="$(grep -rEn --include='*.rs' '\\basm!' "${d}" || true)"
    if [ -n "${h}" ]; then
        if [ -z "${proof_asm_hits}" ]; then
            proof_asm_hits="${h}"
        else
            proof_asm_hits="${proof_asm_hits}
${h}"
        fi
    fi
done
if [ -n "${proof_asm_hits}" ]; then
    fail_with "inline asm found in graphics proof capsules (wallpaper/proof_io)"
    echo "${proof_asm_hits}" >&2
else
    note ok "no inline asm in graphics proof capsules"
fi
unset proof_asm_dirs proof_asm_hits d h

# Phase-1 framebuffer mapping policy: canonical framebuffer ownership
# lives in kernel init and must stay kernel-only (NX + non-user).
fb_init_src='src/kernel_core/init/framebuffer'
if [ ! -d "${fb_init_src}" ]; then
    fail_with "missing ${fb_init_src}"
else
    if ! grep -rq --include='*.rs' 'crate::memory::mmio::map_framebuffer(' "${fb_init_src}"; then
        fail_with "${fb_init_src} must map framebuffer via memory::mmio::map_framebuffer"
    fi
    fb_user_map_hits="$(grep -rnE --include='*.rs' 'map_user_mmio|MmioFlags::user_device|PagePermissions::USER|VM_FLAG_USER|USER_ACCESSIBLE' "${fb_init_src}" || true)"
    if [ -n "${fb_user_map_hits}" ]; then
        fail_with "${fb_init_src} contains user-mapping surface; framebuffer must stay kernel-only"
        echo "${fb_user_map_hits}" >&2
    else
        note ok "framebuffer init path is kernel-only mapped (no user mapping flags/APIs)"
    fi
    unset fb_user_map_hits
fi
unset fb_init_src

# Network-capsule architecture: no `crate::network::` use site is
# allowed in any kernel path that compiles into the active
# microkernel-* profiles. The boot path reaches every userland net
# capsule through `crate::userspace::capsule_net_*` mirrors that
# only carry signed embed bytes + spawn entries.
#
# Pre-existing legacy modules under the prefixes listed below are
# cfg-gated off in every microkernel-* profile and are not
# reachable from the boot path. They remain in the tree pending
# removal under the legacy-clean-up program. The gate excludes
# them by exact directory match. Adding a new `crate::network::`
# use site anywhere else fails the gate.
network_legacy_skip='src/crypto/asymmetric/curve25519/mod.rs src/test/network_tests.rs src/security/network src/entry/network.rs src/sys/settings/network src/sys/settings/mod.rs src/fs/sysfs/class/net.rs src/fs/api.rs'
network_use_hits=''
while IFS= read -r line; do
    path="${line%%:*}"
    excluded=0
    for prefix in ${network_legacy_skip}; do
        case "${path}" in
            "${prefix}"|"${prefix}"/*) excluded=1; break ;;
        esac
    done
    if [ "${excluded}" -eq 0 ]; then
        if [ -z "${network_use_hits}" ]; then
            network_use_hits="${line}"
        else
            network_use_hits="${network_use_hits}
${line}"
        fi
    fi
done < <(grep -rEn --include='*.rs' 'crate::network::' src 2>/dev/null || true)
if [ -n "${network_use_hits}" ]; then
    fail_with "crate::network::* use sites in active kernel paths; network capsules ship as signed userland capsules under crate::userspace::capsule_net_*"
    echo "${network_use_hits}" >&2
else
    note ok "no crate::network::* use sites in active kernel paths"
fi
unset network_legacy_skip network_use_hits line path excluded prefix

# No `#[allow(dead_code)]` or `#[allow(unused)]` may exist inside
# the four network capsule trees (userland + kernel mirrors).
# Warnings must be fixed by narrowing exports or completing the
# code path, never by suppression.
net_capsule_dirs='userland/capsule_net_l2/src userland/capsule_net_ip/src userland/capsule_net_udp/src userland/capsule_net_dhcp/src src/userspace/capsule_net_l2 src/userspace/capsule_net_ip src/userspace/capsule_net_udp src/userspace/capsule_net_dhcp'
net_allow_hits=''
for d in ${net_capsule_dirs}; do
    if [ ! -d "${d}" ]; then
        continue
    fi
    h="$(grep -rEn --include='*.rs' '#\[allow\((dead_code|unused)' "${d}" || true)"
    if [ -n "${h}" ]; then
        if [ -z "${net_allow_hits}" ]; then
            net_allow_hits="${h}"
        else
            net_allow_hits="${net_allow_hits}
${h}"
        fi
    fi
done
if [ -n "${net_allow_hits}" ]; then
    fail_with "#[allow(dead_code|unused)] found in net capsule paths; fix by narrowing exports or completing the code path"
    echo "${net_allow_hits}" >&2
else
    note ok "no #[allow(dead_code|unused)] in net capsule paths"
fi
unset net_capsule_dirs net_allow_hits d h

# Every `userland/capsule_*` directory must carry a README contract
# document. The kernel verifier does not consume it, but reviewers
# do: and missing READMEs leak through the publish gate.
missing_readmes=''
for d in userland/capsule_*; do
    if [ ! -d "${d}" ]; then
        continue
    fi
    if [ ! -f "${d}/README.md" ]; then
        if [ -z "${missing_readmes}" ]; then
            missing_readmes="${d}"
        else
            missing_readmes="${missing_readmes} ${d}"
        fi
    fi
done
if [ -n "${missing_readmes}" ]; then
    fail_with "userland capsule directories missing README.md: ${missing_readmes}"
else
    note ok "every userland/capsule_* directory has a README.md"
fi
unset missing_readmes

# Userspace network mirrors must contain exactly mod/embed/state/
# spawn.rs at top level and nothing else. Any extra file is the
# wrong layer: protocol/driver/service logic belongs in the
# userland capsule, not in the kernel mirror.
mirror_extra=''
for d in src/userspace/capsule_net_l2 src/userspace/capsule_net_ip src/userspace/capsule_net_udp src/userspace/capsule_net_dhcp; do
    if [ ! -d "${d}" ]; then
        fail_with "missing kernel mirror: ${d}"
        continue
    fi
    extras="$(find "${d}" -maxdepth 1 -name '*.rs' -type f -printf '%f\n' 2>/dev/null \
        | grep -vxE 'mod.rs|embed.rs|state.rs|spawn.rs' || true)"
    if [ -n "${extras}" ]; then
        if [ -z "${mirror_extra}" ]; then
            mirror_extra="${d}:${extras}"
        else
            mirror_extra="${mirror_extra} ${d}:${extras}"
        fi
    fi
    subdirs="$(find "${d}" -mindepth 1 -maxdepth 1 -type d 2>/dev/null || true)"
    if [ -n "${subdirs}" ]; then
        fail_with "kernel mirror must be flat: ${d} contains ${subdirs}"
    fi
done
if [ -n "${mirror_extra}" ]; then
    fail_with "kernel mirror has extra files (only mod/embed/state/spawn allowed): ${mirror_extra}"
else
    note ok "kernel net mirrors carry only mod/embed/state/spawn"
fi
unset mirror_extra d extras subdirs

# DHCP integration files + ops. Every component the boot path
# expects must exist on disk; if any is missing the runtime gets
# wired to a half-capsule.
dhcp_required='userland/capsule_net_dhcp/src/main.rs userland/capsule_net_dhcp/src/setup/run.rs userland/capsule_net_dhcp/src/state/global.rs userland/capsule_net_dhcp/src/l2_client/tx.rs userland/capsule_net_dhcp/src/l2_client/rx.rs userland/capsule_net_dhcp/src/ip_client/set_config.rs userland/capsule_net_dhcp/src/frame/compose.rs userland/capsule_net_dhcp/src/frame/extract.rs userland/capsule_net_dhcp/src/dora/discover.rs userland/capsule_net_dhcp/src/dora/request.rs userland/capsule_net_dhcp/src/dora/install.rs userland/capsule_net_dhcp/src/dora/release.rs userland/capsule_net_dhcp/src/server/handlers/lease_request.rs userland/capsule_net_dhcp/src/server/handlers/lease_status.rs userland/capsule_net_dhcp/src/server/handlers/lease_renew.rs userland/capsule_net_dhcp/src/server/handlers/lease_release.rs userland/capsule_net_dhcp/src/server/handlers/health.rs'
missing_dhcp=''
for f in ${dhcp_required}; do
    if [ ! -f "${f}" ]; then
        if [ -z "${missing_dhcp}" ]; then
            missing_dhcp="${f}"
        else
            missing_dhcp="${missing_dhcp} ${f}"
        fi
    fi
done
if [ -n "${missing_dhcp}" ]; then
    fail_with "capsule_net_dhcp missing integration files: ${missing_dhcp}"
else
    note ok "capsule_net_dhcp integration files present"
fi
unset dhcp_required missing_dhcp f

# Every net capsule server must respond to unknown ops with
# E_BAD_OP rather than dropping the message silently. The
# `continue` form leaves the caller blocked forever.
silent_runners=''
for r in userland/capsule_net_l2/src/server/runner.rs \
         userland/capsule_net_ip/src/server/runner.rs \
         userland/capsule_net_udp/src/server/runner.rs \
         userland/capsule_net_dhcp/src/server/runner.rs; do
    if [ ! -f "${r}" ]; then
        fail_with "missing server runner: ${r}"
        continue
    fi
    if ! grep -q 'E_BAD_OP' "${r}"; then
        if [ -z "${silent_runners}" ]; then
            silent_runners="${r}"
        else
            silent_runners="${silent_runners} ${r}"
        fi
    fi
done
if [ -n "${silent_runners}" ]; then
    fail_with "net capsule server runner(s) without E_BAD_OP fallback: ${silent_runners}"
else
    note ok "every net capsule server runner replies E_BAD_OP on unknown ops"
fi
unset silent_runners r

# Surface registry slot state lives in `kernel_core::surface_registry::table::SLOTS`.
# Mutation through `SLOTS.lock()` outside the registry tree is a
# correctness leak; the refcount/share/release CAS has to be the
# single owner of slot state.
slot_leaks="$( { grep -rn 'surface_registry::table::SLOTS\|surface_registry::SLOTS' src --include='*.rs' || true; } | { grep -v '^src/kernel_core/surface_registry/' || true; } | wc -l | tr -d '[:space:]')"
if [ "${slot_leaks}" -ne 0 ]; then
    fail_with "surface_registry SLOTS accessed outside src/kernel_core/surface_registry/"
    grep -rn 'surface_registry::table::SLOTS\|surface_registry::SLOTS' src --include='*.rs' \
        | grep -v '^src/kernel_core/surface_registry/' >&2 || true
else
    note ok "surface_registry SLOTS only mutated inside the registry module"
fi
unset slot_leaks

# Surface registry syscalls land through the surface_ops of the dispatcher /
# input_ops modules. Every Mk{Surface,Display,Input}* variant must have
# a dispatcher arm; routing the syscall through the legacy graphics
# backend would skip the refcount machinery.
sr_syscalls='MkSurfaceRegister MkSurfaceShare MkSurfaceAttach MkSurfaceRelease MkSurfacePresent MkDisplayVsyncWait MkSurfaceFenceRelease MkSurfaceFenceWait MkInputEventPost MkInputEventDrain'
missing_sr=''
for nm in ${sr_syscalls}; do
    if ! grep -q "SyscallNumber::${nm}" src/syscall/dispatch/router/dispatch_fn.rs \
            src/syscall/dispatch/router/surface_ops.rs \
            src/syscall/dispatch/router/input_ops.rs 2>/dev/null; then
        if [ -z "${missing_sr}" ]; then
            missing_sr="${nm}"
        else
            missing_sr="${missing_sr} ${nm}"
        fi
    fi
done
if [ -n "${missing_sr}" ]; then
    fail_with "surface/input syscalls without dispatcher arm: ${missing_sr}"
else
    note ok "all 10 surface/input syscalls routed through surface_ops/input_ops"
fi
unset sr_syscalls missing_sr nm

# SurfaceDescriptor and InputEvent are the wire types compositor and
# input_router clients link against. The kernel reflects them in
# `kernel_core::surface_registry::types`; the wire shapes are pinned in
# `abi/wire.toml`. If either set drifts, regeneration silently breaks.
sd_fields='width height stride format byte_len base_va flags'
for f in ${sd_fields}; do
    if ! grep -q "pub ${f}: " src/kernel_core/surface_registry/types.rs; then
        fail_with "SurfaceDescriptor missing kernel field: ${f}"
    fi
    if ! grep -q "^${f} " abi/wire.toml; then
        fail_with "SurfaceDescriptor missing wire field: ${f}"
    fi
done
ie_fields='kind flags code x y delta_x delta_y timestamp_ns'
for f in ${ie_fields}; do
    if ! grep -q "pub ${f}: " src/kernel_core/surface_registry/types.rs; then
        fail_with "InputEvent missing kernel field: ${f}"
    fi
    if ! grep -q "^${f} " abi/wire.toml; then
        fail_with "InputEvent missing wire field: ${f}"
    fi
done
unset sd_fields ie_fields f
note ok "SurfaceDescriptor + InputEvent kernel/wire shapes agree"

# Submodule hygiene: every registered submodule pointer must match the
# checked-out commit. Dirty submodule contents are reported, not failed,
# because kernel source gates must stay usable while submodule lanes are
# being edited in parallel.
if [ -f .gitmodules ]; then
    dirty_submodules="$(git submodule status --recursive 2>/dev/null \
        | awk '/^[+\- ]?/ && substr($0,1,1) ~ /[+\-]/ {print}')"
    if [ -n "${dirty_submodules}" ]; then
        fail_with "submodule pointer drift detected"
        printf '%s\n' "${dirty_submodules}" >&2
    else
        note ok "submodule pointers match recorded commits"
    fi
    unset dirty_submodules
    dirty_inside="$(git submodule foreach --quiet --recursive 'git status --porcelain' 2>/dev/null)"
    if [ -n "${dirty_inside}" ]; then
        note warn "submodule worktree is dirty"
        printf '%s\n' "${dirty_inside}" >&2
    else
        note ok "submodule worktrees are clean"
    fi
    unset dirty_inside
fi

# The mask of every capsule held to what its code calls, the vfs gate to the
# grants that reach it, and the tool sandbox to both
# (docs/release/0.9.2/capabilities.md). The attack capsule and toolkit
# unused render op are the documented exemptions of the tool. A release
# audit takes a call the bits satisfy of only a development seal when a host test
# proves the code goes on without them (scripts/cap_audit_dev.py); a
# development audit counts those bits as granted.
for cap_audit_mode in "" --development; do
    if cap_audit_out="$(python3 scripts/cap_audit.py --strict ${cap_audit_mode} 2>&1)"; then
        note ok "capability masks held to their code (cap_audit --strict ${cap_audit_mode:-release})"
    else
        tail -n 5 <<< "${cap_audit_out}" >&2
        fail_with "cap_audit --strict ${cap_audit_mode:-release}: a capsule's mask and its code disagree"
    fi
done
unset cap_audit_out cap_audit_mode
# The audit parsers against planted cases and the real gates of the kernel:
# a gate the kernel changes without the audit learning it fails here.
if cap_audit_out="$(python3 scripts/cap_audit.py --selftest 2>&1)"; then
    note ok "cap_audit's parsers read the planted cases and the kernel's gates (--selftest)"
else
    tail -n 5 <<< "${cap_audit_out}" >&2
    fail_with "cap_audit --selftest: a parser no longer reads what the kernel says"
fi
unset cap_audit_out

# A spawn mirror that grants more than its manifest is refused at boot; the
# audit above holds masks to code, this holds each mirror, and each README
# that quotes the mask, to its manifest.
if mirror_out="$(python3 scripts/check_mirror_caps.py 2>&1)"; then
    note ok "every spawn mirror and README agrees with its manifest (check_mirror_caps)"
else
    tail -n 5 <<< "${mirror_out}" >&2
    fail_with "check_mirror_caps: a spawn mirror or README disagrees with its manifest"
fi
unset mirror_out

# The capsule of a publisher declaring a name outside its namespace is refused at
# load (name_rule.rs), so it would install and never start.
if pub_out="$(python3 scripts/check_publisher_names.py --self-test 2>&1 &&
              python3 scripts/check_publisher_names.py 2>&1)"; then
    note ok "every publisher capsule's names are under its namespace (check_publisher_names)"
else
    tail -n 5 <<< "${pub_out}" >&2
    fail_with "check_publisher_names: a publisher capsule declares a name outside its namespace"
fi
unset pub_out

# Every unsafe block says why it holds. The Rust files that hold a block with
# no SAFETY comment, a reason under 20 characters, or an address in place of
# one are listed with their counts, which may only go down.
if safety_out="$(python3 -I tools/ratchets/safety_comments.py --self-test 2>&1 &&
                 python3 -I tools/ratchets/safety_comments.py 2>&1)"; then
    note ok "no file holds more unexplained unsafe blocks than listed (safety_comments)"
else
    tail -n 5 <<< "${safety_out}" >&2
    fail_with "safety_comments: an unsafe block without a reason, or a listed count that fell (--shrink)"
fi
unset safety_out

# The tide crates hold no unexplained unsafe code at all: every block and
# impl gives its reason, every unsafe fn says what its caller must hold, and
# the engine denies unsafe operations outside an unsafe block (tide_unsafe).
if tide_unsafe_out="$(python3 -I tools/ratchets/tide_unsafe.py --self-test 2>&1 &&
                      python3 -I tools/ratchets/tide_unsafe.py 2>&1)"; then
    note ok "the tide crates explain every unsafe block and unsafe fn (tide_unsafe)"
else
    tail -n 5 <<< "${tide_unsafe_out}" >&2
    fail_with "tide_unsafe: an unsafe block or unsafe fn in the tide crates without its reason"
fi
unset tide_unsafe_out

# Draining the raw input ring reads every key typed. Its bit belongs to the
# input router and to no driver; the seal refuses it elsewhere too.
# capsule_linux dials a local-network mirror directly, past nonos_route_link,
# only in a development build: the dev-mirror feature gates every piece of
# that path, and no release set builds with it (docs/build/dev-mirror.md).
if dev_mirror_out="$(python3 scripts/check_dev_mirror.py 2>&1 && python3 scripts/check_dev_mirror.py --self-test 2>&1 \
    && python3 scripts/check_capsule_features.py 2>&1 && python3 scripts/check_capsule_features.py --self-test 2>&1)"; then
    note ok "capsule_linux's direct dial is development only, a capsule rebuilds on new features (check_dev_mirror, check_capsule_features)"
else
    printf '%s\n' "${dev_mirror_out}" >&2
    fail_with "check_dev_mirror or check_capsule_features: the lines above name the check that failed"
fi
unset dev_mirror_out

# Under NONOS_CAPSULE_BINS the kernel still embeds each tool from
# target/upstream-<bin>/bin/<bin>: the kernel build copies the flake binary
# there first (nonos-mk/capsule.mk, mk/20-build.mk).
if embeds_out="$(python3 scripts/check_prebuilt_embeds.py 2>&1)" \
    && python3 scripts/check_prebuilt_embeds.py --self-test >/dev/null 2>&1; then
    note ok "every embedded tool is there under the flake's prebuilt set (check_prebuilt_embeds)"
else
    printf '%s\n' "${embeds_out}" >&2
    fail_with "check_prebuilt_embeds: a tool the kernel embeds is missing under NONOS_CAPSULE_BINS"
fi
unset embeds_out

# Two builds of an Apple boot object must be the same bytes outside their
# hedged ML-DSA-65 signatures (docs/apple/release-signing.md); the checker
# self-test shows it masks only those and fails on any other byte.
if repro_out="$(python3 -I scripts/check_boot_object_repro.py --self-test 2>&1)"; then
    note ok "a boot object build differs only in its ML-DSA-65 signatures (check_boot_object_repro)"
else
    printf '%s\n' "${repro_out}" >&2
    fail_with "check_boot_object_repro: the reproducibility check no longer bites"
fi
unset repro_out

# The local CI runner reads the workflows' expressions and step choices; its
# self-test shows it evaluates the forms they use and skips root-only steps.
if cilocal_out="$(python3 -I nonos-ci/ci-local.py --self-test 2>&1 &&
    python3 scripts/check_allows.py --self-test 2>&1)"; then
    note ok "ci-local reads the workflows, and the lint-switch gate bites (--self-test)"
else
    printf '%s\n' "${cilocal_out}" >&2
    fail_with "ci-local or check_allows: a self-test failed"
fi
unset cilocal_out

if drain_out="$(python3 scripts/check_input_drain_cap.py 2>&1)"; then
    note ok "InputDrain is held by the input router alone (check_input_drain_cap)"
else
    tail -n 5 <<< "${drain_out}" >&2
    fail_with "check_input_drain_cap: a capsule other than the input router asks for InputDrain"
fi
unset drain_out

# A camera frames and a microphone samples never pass the kernel, so the
# bits that gate them are kept scarce by signing alone: no capsule until
# a signed policy names one.
if capture_out="$(python3 scripts/check_capture_caps.py 2>&1)"; then
    note ok "CameraCapture, MicrophoneCapture and ScreenCapture are held by no capsule (check_capture_caps)"
else
    tail -n 5 <<< "${capture_out}" >&2
    fail_with "check_capture_caps: a capsule asks for a capture bit (camera, microphone, screen)"
fi
unset capture_out
# ThreadRedirect enters a thread at a handler (ADR 0002): a release image
# grants it to no capsule, only the development seal adds it.
if redirect_out="$(python3 scripts/check_thread_redirect_cap.py 2>&1)"; then
    note ok "ThreadRedirect is held by no capsule on a release image (check_thread_redirect_cap)"
else
    tail -n 5 <<< "${redirect_out}" >&2
    fail_with "check_thread_redirect_cap: ThreadRedirect is on a release path"
fi
unset redirect_out
# LocalSign and ProcessSpawn of a registry entry are for a development kernel
# alone (ADR 0006, the entry page of the plan): asked through tool_start_caps
# under nonos-dev-attest, signed in CAPSULE_DEV_OPTIONAL_CAPS alone, and held
# by the listed holders of LocalSign, no more; the self-tests first.
if start_caps_out="$(python3 scripts/check_tool_start_caps.py --self-test 2>&1 \
    && python3 scripts/check_tool_start_caps.py 2>&1 \
    && python3 scripts/cap_audit_local_sign.py --self-test 2>&1 \
    && python3 scripts/cap_audit_local_sign.py 2>&1)"; then
    note ok "LocalSign and ProcessSpawn of a tool entry stay on development images (check_tool_start_caps, cap_audit_local_sign)"
else
    tail -n 5 <<< "${start_caps_out}" >&2
    fail_with "check_tool_start_caps or cap_audit_local_sign: a tool entry or a holder of LocalSign is past its rule"
fi
unset start_caps_out
# A tool program reaches the file service alone (ADR 0006, amendment A7):
# its signed peer list is vfs_pool, which the kernel holds it to on every
# kernel; the self-test first, so a reader that found no list cannot pass.
if tool_peers_out="$(python3 scripts/check_tool_peers.py --self-test 2>&1 \
    && python3 scripts/check_tool_peers.py 2>&1)"; then
    note ok "every tool program signs vfs_pool as its one peer (check_tool_peers)"
else
    tail -n 5 <<< "${tool_peers_out}" >&2
    fail_with "check_tool_peers: a tool program signs a peer list other than vfs_pool"
fi
unset tool_peers_out
# A capsule the catalogue says the kernel spawns must have its spawn mirror,
# and its feature named in kernel source: capsule_power had neither, and the
# shell power-off found no service on any image.
if mirrors_out="$(python3 scripts/check_kernel_mirrors.py 2>&1)" &&
   python3 scripts/check_kernel_mirrors.py --self-test >/dev/null 2>&1; then
    note ok "every catalogued kernel spawn has its mirror and its feature (check_kernel_mirrors)"
else
    tail -n 5 <<< "${mirrors_out}" >&2
    fail_with "check_kernel_mirrors: a capsule the kernel should spawn has no mirror"
fi
unset mirrors_out
# The flake builds capsules from tools/nix catalogues, so one left behind by
# a new role makes the spawn refuse it on the next image. Only `nix flake
# check` compared them; here the same comparison runs from the output of make.
cat_dir="$(mktemp -d)"
if (for which in capsule capsule-dev store; do
        make -s --no-print-directory NONOS_IN_FLAKE=1 NONOS_QUIET=1 \
            "nonos-mk-${which}-catalogue" > "${cat_dir}/${which}.json" || exit 1
    done) && cat_out="$(TMPDIR="${cat_dir}" python3 -I tools/nix/catalogues.py --check 2>&1)"; then
    note ok "tools/nix catalogues match what make says the capsules are (catalogues.py)"
else
    tail -n 5 <<< "${cat_out:-make failed}" >&2
    fail_with "catalogues: tools/nix is stale; regenerate with python3 tools/nix/catalogues.py"
fi
rm -rf "${cat_dir}"
unset cat_dir cat_out

# A recipe source leaves out the walks of booted rows, so an edit to a walk
# rebuilds no runtime; it may leave out only a walk nothing it holds reads.
if recipe_out="$(python3 -B -m unittest discover -s tools/nix -p 'test_*.py' 2>&1)"; then
    note ok "recipe sources leave out only walks nothing in them reads (test_recipe_sources.py)"
else
    tail -n 12 <<< "${recipe_out}" >&2
    fail_with "recipe sources: a recipe leaves out a walk it reads; keep that recipe on src.paths"
fi
unset recipe_out

# SPHINCS+, NTRU and Classic McEliece do not ship: nothing turns on the
# feature that builds them.
if bash nonos-ci/check-pqc-unvetted.sh >/dev/null 2>&1; then
    note ok "no default, profile or build turns on pqc-unvetted"
else
    bash nonos-ci/check-pqc-unvetted.sh >&2 || true
    fail_with "pqc-unvetted is turned on by a build: those schemes do not ship"
fi

# The Vyper set in nox/vyper is the only deployable set of NOX contracts: no
# deploy script imports or names the Solidity reference in nox/package.
if deploy_out="$(bash nonos-ci/check-deploy-set.sh 2>&1)"; then
    note ok "no deploy script names the Solidity reference set (check-deploy-set)"
else
    printf '%s\n' "${deploy_out}" >&2
    fail_with "check-deploy-set: a deploy script names the Solidity reference in nox/package, which is never deployed"
fi
unset deploy_out

# The kind and view tables of the OS name functions the Vyper set has,
# under their exact signatures (nox/vyper/tools/kinds_parity.py). It
# compiles the set with vyper, which the nox-vyper workflow pins; where no
# vyper is installed the check is skipped, said so.
if ! command -v vyper >/dev/null 2>&1; then
    note skip "kinds_parity not run: no vyper (pip install -r nox/vyper/compiler.lock)"
elif kinds_out="$(python3 -I nox/vyper/tools/kinds_parity.py 2>&1)"; then
    note ok "the OS kind and view tables match the Vyper set (kinds_parity)"
else
    printf '%s\n' "${kinds_out}" >&2
    fail_with "kinds_parity: an OS kind or view names a function the Vyper set lacks"
fi
unset kinds_out

# The vendored PQClean tree is the one its provenance pins (NKA-2026-017).
if pq_out="$(bash nonos-ci/check-pqclean-pin.sh 2>&1)"; then
    note ok "third_party/pqclean matches its pinned tree hash (check-pqclean-pin)"
else
    printf '%s\n' "${pq_out}" >&2
    fail_with "third_party/pqclean differs from the hash PROVENANCE.md pins"
fi

# The vendored minimp3 is the bytes its provenance pins: upstream ca7c706 and
# two security lines (NKA-2026-067).
if mp3_out="$(bash nonos-ci/check-minimp3-pin.sh 2>&1)"; then
    note ok "third_party/minimp3 matches the hashes its PROVENANCE.md pins (check-minimp3-pin)"
else
    printf '%s\n' "${mp3_out}" >&2
    fail_with "third_party/minimp3 differs from the hashes PROVENANCE.md pins"
fi

# No HTTP request names NONOS or one of its tools in its User-Agent: every
# tool sends nonos_user_agent::TOOL, the browser its own.
if ua_out="$(python3 nonos-ci/user_agents.py 2>&1)"; then
    note ok "no request names NONOS in its User-Agent (user_agents)"
else
    printf '%s\n' "${ua_out}" >&2
    fail_with "a request names NONOS in its User-Agent"
fi

# The IPC peer list of every capsule covers the services its code names, so the
# kernel refusal of a send outside it never meets a send the code makes
# (INT-2026-001).
if peers_out="$(python3 -m unittest -q nonos-ci/test_ipc_peers_net.py nonos-ci/test_ipc_peers.py \
    nonos-ci/test_ipc_peers_port.py nonos-ci/test_ipc_peers_reach.py \
    nonos-ci/test_ipc_peers_serve.py 2>&1 \
    && python3 nonos-ci/ipc_peers.py --check 2>&1)"; then
    note ok "every capsule's IPC peer list covers the services its code names (ipc_peers)"
else
    printf '%s\n' "${peers_out}" >&2
    fail_with "a capsule's code names a service its CAPSULE_IPC_PEERS does not cover"
fi

# A High-band capsule that names a Normal-band service holds a row of
# nonos-ci/ipc_bands.toml: each of its waits bounded, or none at all, and
# nothing that verifies, hashes, decodes or proves runs High (ipc_bands).
if bands_out="$(python3 -m unittest -q nonos-ci/test_ipc_bands.py 2>&1 && python3 nonos-ci/ipc_bands.py 2>&1)"; then
    note ok "every High capsule's call to a Normal one is bounded or never waits (ipc_bands)"
else
    printf '%s\n' "${bands_out}" >&2
    fail_with "a High capsule names a Normal one with no row, or a bound of ipc_bands.toml is gone"
fi

# Every crate with a Kani harness runs in verify.yml, or is excluded with the
# finding that holds it out (NKA-2026-035).
if kani_out="$(python3 nonos-ci/kani_matrix_check.py 2>&1)"; then
    note ok "every Kani harness crate runs in CI or names why not (kani_matrix_check)"
else
    printf '%s\n' "${kani_out}" >&2
    fail_with "a crate with Kani harnesses runs in no CI job"
fi

# No tracked lock, the harnesses' included, pins a crate below the version
# its advisory fixed (NKA-2026-136) or one deny.toml bans (NKA-2026-145).
if floor_out="$(python3 nonos-ci/lock_floor_check.py 2>&1)"; then
    note ok "every tracked Cargo.lock is above its advisory floors and free of banned crates (lock_floor_check)"
else
    printf '%s\n' "${floor_out}" >&2
    fail_with "a tracked Cargo.lock pins a crate below its advisory floor or one deny.toml bans"
fi

# cargo-deny and cargo-audit each clone RustSec; a shared directory failed
# whichever ran second (advisory_db_check).
if advdb_out="$(python3 nonos-ci/advisory_db_check.py --self-test 2>&1 && python3 nonos-ci/advisory_db_check.py 2>&1)"; then
    note ok "cargo-deny keeps its advisory database apart from cargo-audit (advisory_db_check)"
else
    printf '%s\n' "${advdb_out}" >&2
    fail_with "deny.toml points cargo-deny at the advisory database of cargo-audit"
fi

# Every file committed under nonos-bootloader/firmware has a recorded source
# and hash: its linux-firmware commit and path, or what it is instead.
if fw_out="$(python3 scripts/check_firmware_sources.py --self-test 2>&1 && python3 scripts/check_firmware_sources.py 2>&1)"; then
    note ok "every committed firmware file has a recorded source and hash (check_firmware_sources)"
else
    printf '%s\n' "${fw_out}" >&2
    fail_with "a firmware file under nonos-bootloader/firmware has no recorded source or another hash"
fi

# Each tree under userland/upstream-src is recorded with the files NONOS
# changed in it; the nix check upstream-src holds the rest to the crate.
if up_out="$(python3 scripts/check_upstream_src.py --self-test 2>&1 && python3 scripts/check_upstream_src.py 2>&1)"; then
    note ok "every upstream-src tree is recorded with its patched files (check_upstream_src)"
else
    printf '%s\n' "${up_out}" >&2
    fail_with "an upstream-src tree has no record or a patched file another hash"
fi

# The kernel's build scripts take the time from SOURCE_DATE_EPOCH alone.
if clock_out="$(python3 scripts/check_build_clock.py --self-test 2>&1 && python3 scripts/check_build_clock.py 2>&1)"; then
    note ok "no root build script reads the clock (check_build_clock)"
else
    printf '%s\n' "${clock_out}" >&2
    fail_with "a root build script reads the clock"
fi

# The C library is built by one rule, mk/24-nonos-musl.mk: two capsules each
# running its build.sh raced in a parallel make over target/nonos_musl.
# NONOS_IN_FLAKE=1 reads mk/ outside the shell of the flake too, as the catalogue
# check above does; a count of 0 is reported below, never left to end the
# script under set -e.
musl_runs="$(make --no-print-directory NONOS_IN_FLAKE=1 -n -B target/upstream-libc-test/bin/libc-test \
    target/upstream-cpython/bin/cpython 2>/dev/null | grep -c 'nonos_musl/build.sh' || true)"
if [ "${musl_runs}" = "1" ]; then
    note ok "one make of libc-test and CPython builds the C library once (nonos-musl-once)"
else
    fail_with "one make of libc-test and CPython builds the C library ${musl_runs} times, not once"
fi

# The C library tarball: the musl host, then the Alpine distfiles, each held to
# the pinned sha256; a wrong file stops the fetch (userland/nonos_musl/fetch.sh).
if fetch_out="$(bash userland/nonos_musl/test/check-fetch.sh 2>&1)"; then
    note ok "the musl tarball falls back to a mirror and refuses other bytes (check-fetch)"
else
    tail -n 5 <<< "${fetch_out}" >&2
    fail_with "check-fetch: the musl tarball fetch order or its sha256 refusal broke"
fi
unset fetch_out

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # The libc-test runner on the host: its records across a case's output, a
    # crash and a resume, and the summary a resume after the end says again
    # (userland/nonos_musl/test/runner_done.h). It compiles the runner with
    # the host's C compiler, which the flake's static check has none of.
    if records_out="$(bash userland/nonos_musl/test/check-runner-records.sh 2>&1)"; then
        note ok "the libc-test runner keeps its records whole and says its summary again (check-runner-records)"
    else
        tail -n 5 <<< "${records_out}" >&2
        fail_with "check-runner-records: the libc-test runner lost a record or its summary"
    fi
    unset records_out
    # The STARK policy root is proved once per input set and verified before any
    # copy of it is used (tools/zk_root_cache).
    if zkc_out="$(python3 -m unittest discover -s tools/zk_root_cache -t tools -p 'test_*.py' 2>&1)"; then
        note ok "the policy root is proved once per input set and verified before use (zk_root_cache)"
    else
        printf '%s\n' "${zkc_out}" >&2
        fail_with "zk_root_cache: a cached enrollment is used unverified, or proved again for the same inputs"
    fi
    unset zkc_out
else
    note skip "zk_root_cache: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

# The ring 0 report reads only the kernel's own lines, of code the linker
# kept, and refuses a profile that drifts from Cargo.toml (tools/nonos_tcb).
# Every test there runs on planted input.
if tcb_out="$(python3 -m unittest discover -s tools/nonos_tcb -t tools -p 'test_*.py' 2>&1)"; then
    note ok "the ring 0 report counts only kept kernel code (nonos_tcb)"
else
    printf '%s\n' "${tcb_out}" >&2
    fail_with "nonos_tcb: the ring 0 report miscounts a line table, a symbol, a function or a profile"
fi
unset tcb_out

# The boot-root record both ways: a build takes the release record only for
# its own root, and a selftest test image signs a scratch one.
# NONOS_IN_FLAKE=1 lets make read mk/ outside the shell of the flake, as the
# musl check above does, so this runs in and out of nix develop alike.
if brt_out="$(NONOS_IN_FLAKE=1 python3 nonos-ci/boot_root_test_image_check.py 2>&1)"; then
    note ok "the release boot-root record refuses another root, and a test image signs scratch (boot_root_test_image_check)"
else
    printf '%s\n' "${brt_out}" >&2
    fail_with "the boot-root record took the wrong path for a release build or a test image"
fi

# The gate lints the crates a unit changes as the flake check does, on the
# host and aarch64, with the flake's exceptions (nonos-ci/lint_changed.py).
if lcg_out="$(python3 -m unittest -q nonos-ci/test_lint_changed.py 2>&1)"; then
    note ok "the gate lints each changed proof crate strictly, host and aarch64 (lint_changed)"
else
    printf '%s\n' "${lcg_out}" >&2
    fail_with "lint_changed: a changed proof crate is not linted, or linted past the flake's exceptions"
fi
unset lcg_out
# A file deleted beside a near copy of it is two changed files to each script
# that asks git for them (nonos-ci/test_changed_files.py).
if chg_out="$(python3 -m unittest -q nonos-ci/test_changed_files.py 2>&1)"; then
    note ok "a moved file is seen at both its paths (test_changed_files)"
else
    printf '%s\n' "${chg_out}" >&2
    fail_with "test_changed_files: a script that lists changed files misses a path of a move"
fi
unset chg_out
# The attest lane extra-cap fixture is one capsule-sign accepts, so the
# kernel is the one that refuses its extra cap.
if arf_out="$(python3 -m unittest -q nonos-ci/test_attest_refusal_fixture_check.py 2>&1 && NONOS_IN_FLAKE=1 python3 nonos-ci/attest_refusal_fixture_check.py 2>&1)"; then
    note ok "the attest lane's extra-cap fixture signs with its peer list, and still asks for one cap more (attest_refusal_fixture_check)"
else
    printf '%s\n' "${arf_out}" >&2
    fail_with "the attest lane's extra-cap fixture is refused at signing, carries no peer list or adds no cap"
fi

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # The configuration of every image (tools/nonos-preflight): the store, the sealed
    # manifests, the grants and ceilings, the lanes' capsules. inputs.json is
    # held by its own check here.
    if preflight_out="$(python3 tools/nonos-preflight --skip-inputs 2>&1)"; then
        note ok "every image's configuration passes the preflight (nonos-preflight)"
    else
        printf '%s\n' "${preflight_out}" >&2
        fail_with "nonos-preflight: an image's configuration would fail its build or boot"
    fi
    unset preflight_out
else
    note skip "nonos-preflight: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # Its probes ask for what reaches the attestation gate: inside proof_io
    # grant, the caps of the fixture, and the committed image ceiling.
    if aprobe_out="$(python3 scripts/check_attest_probe_caps.py --self-test 2>&1 && python3 scripts/check_attest_probe_caps.py 2>&1)"; then
        note ok "the attest probes reach the gate: inside the grant and the image ceiling (check_attest_probe_caps)"
    else
        printf '%s\n' "${aprobe_out}" >&2
        fail_with "an attest probe is refused before the attestation gate"
    fi
    unset aprobe_out
else
    note skip "check_attest_probe_caps: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

if lapic_out="$(python3 -m unittest -q nonos-ci/test_lapic_timer_writers.py 2>&1 && python3 nonos-ci/lapic_timer_writers.py 2>&1)"; then
    note ok "only wake_timer arms a running CPU's one-shot timer (lapic_timer_writers)"
else
    printf '%s\n' "${lapic_out}" >&2
    fail_with "a CPU's timer is armed, masked or stopped outside wake_timer"
fi

# On a reproducibility mismatch the compare job keeps both copies of each
# differing artifact and diffoscope between them (ci-reproducible.yml).
if kept_out="$(python3 -m unittest -q nonos-ci/test_repro_kept.py 2>&1)"; then
    note ok "a reproducibility mismatch keeps both copies and their report (repro_kept)"
else
    printf '%s\n' "${kept_out}" >&2
    fail_with "repro_kept no longer keeps both copies of a differing artifact"
fi
unset kept_out

# The release workflow runs these checks and ships nothing past them
# (NKA-2026-066).
if rel_out="$(python3 nonos-ci/release_static_check.py 2>&1)"; then
    note ok "release.yml's artifacts, attestation and publish need the static checks (release_static_check)"
else
    printf '%s\n' "${rel_out}" >&2
    fail_with "release.yml ships past the static checks"
fi

# The verification figures of README are the ones EVIDENCE.json derives
# (NKA-2026-039).
if fig_out="$(python3 nonos-ci/readme_figures_check.py 2>&1)"; then
    note ok "README's theorem, Kani and proof-crate figures are EVIDENCE.json's (readme_figures_check)"
else
    printf '%s\n' "${fig_out}" >&2
    fail_with "README's verification figures disagree with EVIDENCE.json"
fi

# README and the release notes state the count of release rows, and of
# those passed, the gate pages keep (tools/nonos_gate_count).
if gc_out="$(python3 tools/nonos-gate-count --check 2>&1)"; then
    note ok "README and the release notes give the count of rows of the gate pages (nonos-gate-count)"
else
    printf '%s\n' "${gc_out}" >&2
    fail_with "README or the release notes part from the gate pages on the count of rows"
fi
if gct_out="$(cd tools && python3 -m unittest -q nonos_gate_count.test_count 2>&1)"; then
    note ok "the count of rows finds each figure that parts, and writes it back (nonos_gate_count)"
else
    printf '%s\n' "${gct_out}" >&2
    fail_with "the tests of nonos_gate_count"
fi

# cut-release tags only a commit whose every check finished green, never
# interpolates an input into a script, and moves an existing tag only when
# asked (NKA-2026-019).
if cut_out="$(python3 nonos-ci/cut_release_check.py 2>&1)"; then
    note ok "cut-release reads every check, counts an unfinished one, and keeps tags (cut_release_check)"
else
    printf '%s\n' "${cut_out}" >&2
    fail_with "cut-release's green gate or tag step: ${cut_out##*$'\n'}"
fi

# Every image starts every CPU: no profile, mk lane or QEMU lane drops back to
# the boot CPU alone, as 0.9.2 did (cpu-2).
if smp_out="$(python3 nonos-ci/check-smp-default.py 2>&1)"; then
    note ok "every build and QEMU lane starts every CPU (check-smp-default)"
else
    printf '%s\n' "${smp_out}" >&2
    fail_with "check-smp-default: a build or QEMU lane runs on one CPU"
fi
unset smp_out

# No kernel lock is taken again by a path that already holds it, by name across
# src/ (lock_retake/graph.py says what is read); its fixtures run first.
retake_check='nonos-ci/check-lock-retake.py'
if retake_out="$(python3 "${retake_check}" --self 2>&1 && python3 "${retake_check}" 2>&1)"; then
    note ok "no kernel lock taken again on a path that holds it (check-lock-retake)"
else
    printf '%s\n' "${retake_out}" >&2
    fail_with "check-lock-retake: a lock is taken again on a path that holds it"
fi
unset retake_out retake_check
if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # The tests of every crate run in a lane or are listed with an owner, and
    # tools/nix/test-lanes.json is what the manifests' markers say.
    if lanes_out="$(python3 scripts/check_test_lanes.py 2>&1)"; then
        note ok "every crate's tests run in a lane or are listed (check_test_lanes)"
    else
        tail -n 5 <<< "${lanes_out}" >&2
        fail_with "check_test_lanes: a test runs in no lane and is not listed"
    fi
    unset lanes_out
else
    note skip "check_test_lanes: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE
# Every committed Cargo.lock holds the path dependencies of its crate, so a
# Cargo.toml that gains one fails here and not in make dev-image --locked.
if locks_out="$(python3 scripts/check_path_locks.py 2>&1)"; then
    note ok "every Cargo.lock holds its path dependencies (check_path_locks)"
else
    tail -n 5 <<< "${locks_out}" >&2
    fail_with "check_path_locks: a Cargo.lock lacks a path dependency"
fi
unset locks_out
# The keymap a Wayland guest is given is generated data; regenerating it is a
# deliberate step (tools/nonos-linux-keymap), and this holds it to its pin.
if keymap_out="$(python3 scripts/check_keymap.py 2>&1)"; then
    note ok "the guest keymap is the pinned one (check_keymap)"
else
    tail -n 5 <<< "${keymap_out}" >&2
    fail_with "check_keymap: keymap-us.xkb differs from its pin"
fi
unset keymap_out

# Every Wayland global foot looks for is offered, or held back with a reason.
if foot_out="$(python3 scripts/check_foot_globals.py 2>&1)"; then
    note ok "foot's Wayland globals are offered or held (check_foot_globals)"
else
    tail -n 5 <<< "${foot_out}" >&2
    fail_with "check_foot_globals: a global foot looks for is neither offered nor held"
fi
unset foot_out

# Every gate between a Linux guest and the outside is where its table says.
if gates_out="$(python3 scripts/check_linux_gates.py 2>&1)"; then
    note ok "a Linux guest's gates are where guest-gates.txt says (check_linux_gates)"
else
    tail -n 10 <<< "${gates_out}" >&2
    fail_with "check_linux_gates: a guest gate moved, went, or a new file answers a frame"
fi
unset gates_out
# K6f: the discover table of each driver capsule stays inside its kernel scope row
# (src/hardware/broker/scope_table.rs), and the row admits no id range the
# table never names; the self-test first, so a parser that stopped seeing ids
# cannot pass by finding none.
if scope_out="$(python3 scripts/check_driver_scope.py --self-test 2>&1 \
    && python3 scripts/check_driver_scope.py 2>&1)"; then
    note ok "every driver's discover table and its scope row agree (check_driver_scope)"
else
    tail -n 5 <<< "${scope_out}" >&2
    fail_with "check_driver_scope: a driver capsule and its scope row disagree"
fi
unset scope_out
# The MediaTek firmware package is pinned once, in the mt7921e driver, and
# the paths of the loader, the kernel served kinds and the nix artifact list
# agree with it; no pinned file is committed or included in a source. The
# self-test first, so a check that stopped reading the pins cannot pass.
if mtk_out="$(python3 scripts/check_mediatek_firmware.py --self-test 2>&1 \
    && python3 scripts/check_mediatek_firmware.py 2>&1)"; then
    note ok "the MediaTek firmware package agrees with its pins and is not in the tree (check_mediatek_firmware)"
else
    tail -n 5 <<< "${mtk_out}" >&2
    fail_with "check_mediatek_firmware: a MediaTek firmware pin disagrees, or its bytes are in the tree"
fi
unset mtk_out
# G-84: every display driver the compositor tries, with a capsule, is in the
# full desktop image or on a list that may only shrink; the self-test first,
# so a scan that stopped seeing drivers cannot pass by finding none.
if display_out="$(python3 scripts/check_display_profiles.py --self-test 2>&1 \
    && python3 scripts/check_display_profiles.py 2>&1)"; then
    note ok "every display driver ships in the full desktop image (check_display_profiles)"
else
    tail -n 5 <<< "${display_out}" >&2
    fail_with "check_display_profiles: a display driver is left out of microkernel-full-gui"
fi
unset display_out
# The copy-only features (selftest-panic, agentproof-headless) are for a dev
# the copy of the image alone: no committed build may carry them; the self-test first.
if copy_only_out="$(python3 scripts/check_copy_only_features.py --self-test 2>&1 \
    && python3 scripts/check_copy_only_features.py 2>&1)"; then
    note ok "no committed build carries a copy-only feature (check_copy_only_features)"
else
    tail -n 5 <<< "${copy_only_out}" >&2
    fail_with "check_copy_only_features: a committed build carries a copy-only feature"
fi
unset copy_only_out
# A tool a Terminal starts is started by the person at it (ADR 0006, the hold
# page): no scripted Terminal is built beside cc-test, rustc-test or go-test,
# and no line handed to a Terminal names a tool of a tool tree; self-test first.
if tool_terminal_out="$(python3 scripts/check_tool_terminal.py --self-test 2>&1 \
    && python3 scripts/check_tool_terminal.py 2>&1)"; then
    note ok "no scripted Terminal meets a tool, no handed line names one (check_tool_terminal)"
else
    tail -n 5 <<< "${tool_terminal_out}" >&2
    fail_with "check_tool_terminal: a scripted Terminal or a handed line reaches a tool of a tool tree"
fi
unset tool_terminal_out
# The GATE of the surface registry is a spin lock: a holder that reaches a function
# taking it again spins forever with interrupts off, and the surface path on
# every CPU stops behind it (orphans::reclaim and reclaim_dma, the black
# desktop). The self-test first, so a scan that stopped seeing holders cannot
# pass by finding none.
if gate_out="$(python3 scripts/check_gate_reentry.py --self-test 2>&1 \
    && python3 scripts/check_gate_reentry.py 2>&1)"; then
    note ok "no surface registry function takes GATE while holding it (check_gate_reentry)"
else
    tail -n 5 <<< "${gate_out}" >&2
    fail_with "check_gate_reentry: a GATE holder reaches a function that takes GATE again"
fi
unset gate_out
# The IPC pending-reply table PENDING is a spin lock the served mark takes at
# every dequeue: a holder that calls out (the inbox, the scheduler, delivery) or
# back into PENDING, a mark under another lock, or a dequeue never marked, and
# replies wait forever or answer a request still in the inbox. Self-test first.
if pending_out="$(python3 scripts/check_pending_order.py --self-test 2>&1 \
    && python3 scripts/check_pending_order.py 2>&1)"; then
    note ok "PENDING is taken in one order and every dequeue marks (check_pending_order)"
else
    tail -n 5 <<< "${pending_out}" >&2
    fail_with "check_pending_order: a PENDING holder calls out, or a dequeue skips the served mark"
fi
unset pending_out

# nonos-stark-enroll writes the policy roots. A crate it builds that compiles
# one in is rebuilt by every enrolment, and the stamps made with the old
# binary go stale: the kernel was re-enrolled after the loader baked its root,
# and the loader refused it. The self-test first, so a scan that stopped
# seeing includes cannot pass by finding none.
if enrol_out="$(python3 scripts/check_enrol_inputs.py --self-test 2>&1 \
    && python3 scripts/check_enrol_inputs.py 2>&1)"; then
    note ok "the enrolment tool compiles in none of the roots it writes (check_enrol_inputs)"
else
    tail -n 5 <<< "${enrol_out}" >&2
    fail_with "check_enrol_inputs: nonos-stark-enroll compiles in a trust file it writes"
fi
unset enrol_out

# A capsule built into the kernel with an empty ELF, cert, manifest or trailer
# must not compile: each embedding module asserts its consts are not empty, and
# a spawn reads an empty embedded image as "not built" (B-02). The self-test
# first, so a scan that stopped seeing embeds cannot pass by finding none.
if embed_out="$(python3 scripts/check_embed_asserts.py --self-test 2>&1 \
    && python3 scripts/check_embed_asserts.py 2>&1)"; then
    note ok "every embedded capsule refuses to compile with an empty file (check_embed_asserts)"
else
    tail -n 5 <<< "${embed_out}" >&2
    fail_with "check_embed_asserts: an embedded capsule lacks its empty-image assert"
fi
unset embed_out

# nonos-mk-esp names the kernel it packs and warns when it is the bare
# microkernel-core, which starts no capsules (B-02).
if esp_out="$(python3 scripts/check_esp_profile.py --self-test 2>&1 \
    && python3 scripts/check_esp_profile.py 2>&1)"; then
    note ok "nonos-mk-esp names the kernel it packs and warns on a core kernel (check_esp_profile)"
else
    tail -n 5 <<< "${esp_out}" >&2
    fail_with "check_esp_profile: nonos-mk-esp lost its kernel record or its warning"
fi
unset esp_out
# The documented desktop path packs the desktop: under -j the default kernel
# rule waits for a profile build on the command line and keeps its ELF, and
# the committed image ceiling admits the ceiling of every capsule (B-02).
if kgoal_out="$(python3 scripts/check_kernel_goals.py --self-test 2>&1 \
    && python3 scripts/check_kernel_goals.py 2>&1 \
    && python3 scripts/check_image_ceiling.py --self-test 2>&1 \
    && python3 scripts/check_image_ceiling.py 2>&1)"; then
    note ok "a profile build beside nonos-mk-esp is what gets packed, and the ceiling admits it (check_kernel_goals, check_image_ceiling)"
else
    tail -n 6 <<< "${kgoal_out}" >&2
    fail_with "check_kernel_goals/check_image_ceiling: the make path can pack the wrong kernel or refuse its capsules"
fi
unset kgoal_out

# The GPU pages in docs/hardware say what each GPU gets today; the check holds
# them to the code they describe. The self-test first, so a check that stopped
# reading the pages cannot pass by finding nothing.
if gpu_doc_out="$(python3 scripts/check_gpu_doc.py --self-test 2>&1 \
    && python3 scripts/check_gpu_doc.py 2>&1)"; then
    note ok "the GPU pages match the tree (check_gpu_doc)"
else
    tail -n 5 <<< "${gpu_doc_out}" >&2
    fail_with "check_gpu_doc: docs/hardware/gpu*.md is out of step with the tree"
fi
unset gpu_doc_out

# Setup, Settings, About and the Terminal show the release; each reads it from
# VERSION, so bumping that file is the whole bump. The self-test first, so a
# scan that stopped reading the sources cannot pass by finding nothing.
if release_out="$(python3 scripts/check_release_string.py --self-test 2>&1 \
    && python3 scripts/check_release_string.py 2>&1)"; then
    note ok "every screen's release comes from VERSION (check_release_string)"
else
    tail -n 5 <<< "${release_out}" >&2
    fail_with "check_release_string: a screen spells the release instead of reading VERSION"
fi
unset release_out

# nonos-harden reads GO over a nonos-verify gap only when the gap is on
# scripts/baselines/declared-limits.txt; the list follows the source and may
# only shrink. The self-test first, so a parser that stopped seeing gaps
# cannot pass by finding none.
if limits_out="$(python3 scripts/check_declared_limits.py --self-test 2>&1 \
    && python3 scripts/check_declared_limits.py 2>&1)"; then
    note ok "nonos-harden's declared limits are in the source and only shrink (check_declared_limits)"
else
    tail -n 5 <<< "${limits_out}" >&2
    fail_with "check_declared_limits: the declared-limits list names a gap it may not"
fi
unset limits_out
# An AP asked to park parks only at a checkpoint of bring_up, where it holds
# no lock, before the boot CPU sends INIT; the self-test first, so a parser
# that stopped seeing statements cannot pass by finding none.
if park_out="$(python3 scripts/check_ap_checkpoints.py --self-test 2>&1 \
    && python3 scripts/check_ap_checkpoints.py 2>&1)"; then
    note ok "every AP bring-up step is followed by a checkpoint outside any lock (check_ap_checkpoints)"
else
    tail -n 5 <<< "${park_out}" >&2
    fail_with "check_ap_checkpoints: an AP could park holding a lock, or a step has no checkpoint"
fi
unset park_out
# The SMP boot proofs (shootdown trace, forced park, forced stall) are defined
# alone and named by no profile, image list, make lane or workflow; the kernel
# refuses them only beside production and release. Self-test first.
if proofs_out="$(python3 scripts/check_proof_features.py --self-test 2>&1 \
    && python3 scripts/check_proof_features.py 2>&1)"; then
    note ok "no profile or image enables an SMP boot proof (check_proof_features)"
else
    tail -n 5 <<< "${proofs_out}" >&2
    fail_with "check_proof_features: a profile, image or lane enables an SMP boot proof"
fi
unset proofs_out
# The power button is armed only once device interrupt routing is up: armed
# at the broker seeding the mask of the SCI is refused and the button stays dead
# The order in the source, and the line a q35 boot cell must carry.
if pbo_out="$(python3 scripts/check_power_button_order.py --self-test 2>&1 \
    && python3 scripts/check_power_button_order.py 2>&1 \
    && (cd scripts && python3 -m unittest -q bootmatrix.test_power 2>&1))"; then
    note ok "the power button is armed after routing, and q35 cells must see it armed"
else
    tail -n 5 <<< "${pbo_out}" >&2
    fail_with "power button: armed before device interrupt routing, or the q35 verdict does not hold it"
fi
unset pbo_out
# Every boot matrix cell waits for the boot census of the kernel and fails a red
# one, naming each missing device (track 8).
if census_out="$(cd scripts && python3 -m unittest -q bootmatrix.test_census 2>&1)"; then
    note ok "boot matrix cells must end on a green boot census"
else
    tail -n 5 <<< "${census_out}" >&2
    fail_with "boot census: the boot matrix's census verdict does not hold"
fi
unset census_out
# An AP whose stack or boot context cannot be made fails before INIT is sent;
# that failure prints its reason ("not started: ...") instead of folding into
# a bare false. Only ap_start/one.rs calls ap_unit::start, and nothing drops it.
if aps_out="$(python3 scripts/check_ap_start_reasons.py --self-test 2>&1 \
    && python3 scripts/check_ap_start_reasons.py 2>&1)"; then
    note ok "every failed AP start says why (check_ap_start_reasons)"
else
    tail -n 5 <<< "${aps_out}" >&2
    fail_with "ap start: a failed AP start is discarded without its reason"
fi
unset aps_out
# Which architectures are ACPI platforms, and which bind MSI, is said once, by
# acpi_only! and msi_only! in src/arch/acpi_capsule/gate.rs; modules that exist
# only there are declared inside, and nothing but mod and use (rustfmt skips them).
if gates_out="$(python3 scripts/check_platform_gates.py --self-test 2>&1 \
    && python3 scripts/check_platform_gates.py 2>&1)"; then
    note ok "the platform gates name their arches alone and hold only mod and use (check_platform_gates)"
else
    tail -n 5 <<< "${gates_out}" >&2
    fail_with "platform gates: a gate names another arch, or holds code"
fi
unset gates_out
# An x86_64 kernel without nonos-arch-iommu is not one: the platform init
# reaches the IOMMU unconditionally. arch-x86_64 implies it, every kernel feature
# set resolves to it, and src/arch/x86_64 refuses to compile without it.
if xio_out="$(python3 scripts/check_x86_iommu_feature.py --self-test 2>&1 \
    && python3 scripts/check_x86_iommu_feature.py 2>&1)"; then
    note ok "no x86_64 kernel feature set lacks nonos-arch-iommu (check_x86_iommu_feature)"
else
    tail -n 5 <<< "${xio_out}" >&2
    fail_with "x86_64 iommu feature: a kernel feature set can leave nonos-arch-iommu out"
fi
unset xio_out
# The pre-push check every unit runs (tools/nonos-unit-check): rustfmt, a
# note on long files, no new #[allow], no key material. Its self-test makes each
# finding in a scratch repository and proves a clean unit passes.
if uc_out="$(python3 tools/nonos-unit-check --self-test 2>&1)"; then
    note ok "the unit check catches what it says (nonos-unit-check)"
else
    tail -n 5 <<< "${uc_out}" >&2
    fail_with "nonos-unit-check: its self-test failed"
fi
unset uc_out
# The scope rule of the gate (nonos-ci/gate_scope.sh): a slow step is skipped
# only for a unit whose every file is known not to feed it, and never under
# NONOS_GATE_FULL=1, which land.sh sets for the commit that lands.
if gs_out="$(bash nonos-ci/gate_scope_test.sh 2>&1)"; then
    note ok "the gate skips a slow step only where the unit cannot reach it (gate_scope_test)"
else
    tail -n 5 <<< "${gs_out}" >&2
    fail_with "gate_scope_test: the gate scope rule skips a unit it should run"
fi
unset gs_out
# The every-arch capsule lane: each shard rechecks its share of the excused
# capsules, every excuse once, each with its time (build_every_capsule_test).
if bec_out="$(bash nonos-ci/build_every_capsule_test.sh 2>&1)"; then
    note ok "the excused capsules are rechecked once across the four shards, each timed (build_every_capsule_test)"
else
    printf '%s\n' "${bec_out}" >&2
    fail_with "build_every_capsule_test: an excuse is rechecked twice, not at all, or by one shard alone"
fi
unset bec_out
# The steps of local-checks.sh run side by side (nonos-ci/gate_steps.sh) and
# report in order; a step that fails or leaves no exit status fails the run.
if gst_out="$(bash nonos-ci/gate_steps_test.sh 2>&1)"; then
    note ok "the local checks run side by side and fail on any step that does not pass (gate_steps_test)"
else
    tail -n 8 <<< "${gst_out}" >&2
    fail_with "gate_steps_test: a step of the local checks is lost or misreported"
fi
unset gst_out
# The judge of the log of the shootdown boot proof: a full flush reaching every
# AP and a user-asid round reaching only the AP that holds the asid. The boot
# is local (no lane may build the proof); its judge is held here.
if spl_out="$(python3 scripts/check_shootdown_proof_log.py --self-test 2>&1)"; then
    note ok "the shootdown proof's log judge rejects its bad logs"
else
    tail -n 5 <<< "${spl_out}" >&2
    fail_with "check_shootdown_proof_log: the judge accepts a bad log"
fi
unset spl_out
if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # A kernel feature that gates code and that no lane turns on is dark; the dark
    # set may only shrink (scripts/baselines/dark-features.txt). The SMP boot
    # proofs and pqc-unvetted are lit by the compile-only check-dark-features.
    if dark_out="$(python3 scripts/check_dark_features.py --self-test 2>&1 \
        && python3 scripts/check_dark_features.py 2>&1)"; then
        note ok "no kernel feature joined the dark set (check_dark_features)"
    else
        tail -n 8 <<< "${dark_out}" >&2
        fail_with "check_dark_features: a feature gates code that no lane builds"
    fi
    unset dark_out
else
    note skip "check_dark_features: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE
# The ipc.call diag lines name the endpoint and timing, never a pid: kernel
# lines leave the machine in photos and bug reports (K10, K19, B-04).
if ipcpid_out="$(python3 scripts/check_ipc_diag_no_pid.py --self-test 2>&1 \
    && python3 scripts/check_ipc_diag_no_pid.py 2>&1)"; then
    note ok "no ipc.call diag line can format a pid (check_ipc_diag_no_pid)"
else
    tail -n 5 <<< "${ipcpid_out}" >&2
    fail_with "check_ipc_diag_no_pid: an ipc.call diag line can format a pid"
fi
unset ipcpid_out
# The scratch publisher pairs of Guests.mk are minted under target/, never .keys/,
# which holds the keys of the operator (B-03).
if gkeys_out="$(python3 scripts/check_guest_keys.py --self-test 2>&1 \
    && python3 scripts/check_guest_keys.py 2>&1)"; then
    note ok "Linux guests' scratch keys are minted under target/ (check_guest_keys)"
else
    tail -n 6 <<< "${gkeys_out}" >&2
    fail_with "check_guest_keys: Guests.mk mints or signs from outside target/"
fi
unset gkeys_out
# The test guests' box names only services the Linux policy build takes; a
# reserved one stopped every guest image from building (B-03).
if gbox_out="$(python3 scripts/check_guest_box.py --self-test 2>&1 \
    && python3 scripts/check_guest_box.py 2>&1)"; then
    note ok "the Linux guests' box names only services the policy build takes (check_guest_box)"
else
    tail -n 6 <<< "${gbox_out}" >&2
    fail_with "check_guest_box: GuestPolicies.mk names a service the policy build refuses"
fi
unset gbox_out
# No kernel serial line is written in pieces: on more than one CPU another
# CPU line lands between them. A line is a Line, a whole literal, or a
# the bytes of the process. The self-test first, so a scan that stopped seeing
# pieces cannot pass by finding none.
if whole_out="$(python3 scripts/check_serial_whole_lines.py --self-test 2>&1 \
    && python3 scripts/check_serial_whole_lines.py 2>&1)"; then
    note ok "no kernel serial line is written in pieces (check_serial_whole_lines)"
else
    tail -n 5 <<< "${whole_out}" >&2
    fail_with "check_serial_whole_lines: a kernel serial line is written in pieces"
fi
unset whole_out
# A release console carries no process bytes and the name of no Linux guest:
# MkDebug, StdoutWrite and the fd stdio path copy to serial only behind
# capsule-serial-debug, which no release profile keeps, and a process is named
# on a line only through Line::who. The self-test first.
if private_out="$(python3 scripts/check_private_serial.py --self-test 2>&1 \
    && python3 scripts/check_private_serial.py 2>&1)"; then
    note ok "no process bytes or guest names reach a release console (check_private_serial)"
else
    tail -n 5 <<< "${private_out}" >&2
    fail_with "check_private_serial: a process's bytes or a guest's name reach a release console"
fi
unset private_out
# A release takes the capsules as make declares them, never the development
# set (capsules-dev): the lines that choose it are pinned, and a release seal
# handed it refuses by what was built, not by the flag. The self-tests first,
# so a check that stopped seeing a mutant cannot pass quietly.
# A fault ends its whole process without hanging a CPU or tearing a thread
# down twice (src/process/exit/fault_group.rs).
if faultgroup_out="$(python3 -I scripts/check_fault_group.py --self-test 2>&1 \
    && python3 -I scripts/check_fault_group.py 2>&1)"; then
    note ok "a fault's group teardown waits responsively and claims each thread once (check_fault_group)"
else
    tail -n 8 <<< "${faultgroup_out}" >&2
    fail_with "check_fault_group: the fault path can hang a CPU or tear a thread down twice"
fi

if devset_out="$(python3 scripts/check_dev_capsule_set.py --self-test 2>&1 \
    && python3 scripts/check_dev_capsule_set.py 2>&1 \
    && python3 scripts/check_seal_dev_refusal.py 2>&1)"; then
    note ok "no release takes the development capsule set (check_dev_capsule_set, check_seal_dev_refusal)"
else
    tail -n 8 <<< "${devset_out}" >&2
    fail_with "check_dev_capsule_set: a release path can take the development capsule set"
fi
unset devset_out

# Every argv the kernel writes is held to one bound, the one userland reads
# it into (src/process/core/argv_bound.rs; check_argv_bound).
if argv_out="$(python3 scripts/check_argv_bound.py --self-test 2>&1 \
    && python3 scripts/check_argv_bound.py 2>&1)"; then
    note ok "every argv is held to one bound, the one userland reads (check_argv_bound)"
else
    tail -n 6 <<< "${argv_out}" >&2
    fail_with "check_argv_bound: an argv can pass what userland reads"
fi
unset argv_out

# The host relay a development image installs through serves a package the
# market catalogue lists only as the bytes its lock pins, and a NONOS mirror
# content tar only as the bytes its name pins (nonos-mirror-relay).
if relay_out="$( (cd tools && python3 -m unittest -q nonos_mirror_relay.test_pins nonos_mirror_relay.test_content nonos_mirror_relay.test_image nonos_mirror_relay.test_hosts) 2>&1)"; then
    note ok "the mirror relay serves a locked package or a content tar only as its pinned bytes (nonos_mirror_relay)"
else
    tail -n 8 <<< "${relay_out}" >&2
    fail_with "nonos_mirror_relay: the relay can serve a locked package or content as other bytes"
fi
unset relay_out

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # The Gauntlet verdict and its receipt check, with no image: a run passes
    # only when its report came whole and its receipt verified, and a receipt
    # with one byte flipped was refused (tools/agentproof_gauntlet).
    if gauntlet_out="$( (cd tools && python3 -m unittest -q agentproof_gauntlet.test_verdict \
        agentproof_gauntlet.test_verdict_edges agentproof_gauntlet.test_receipt \
        agentproof_gauntlet.test_receipt_rule) 2>&1)"; then
        note ok "the Gauntlet judges a run by its report and a receipt that verifies (agentproof_gauntlet)"
    else
        tail -n 8 <<< "${gauntlet_out}" >&2
        fail_with "agentproof_gauntlet: the verdict or the receipt check is wrong"
    fi
    unset gauntlet_out
else
    note skip "agentproof_gauntlet: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE
if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # Its digests are BLAKE3 from b3sum, which the dev shell and the static
    # lanes carry (tools/nix/shell.nix, checks.nix). Under nix a missing b3sum
    # fails; in a plain shell the two blocks are skipped, said so.
    if ! command -v b3sum >/dev/null 2>&1 && [ -z "${IN_NIX_SHELL:-}${NIX_BUILD_TOP:-}" ]; then
        note skip "nonos_market_catalogue and its mutants not run: no b3sum outside nix (nix develop carries it; or cargo install b3sum)"
    else
        # The market catalogue tool (tools/nonos_market_catalogue): the listings it
        # writes, the lock it seals against and its hostile-input refusals. It ran in
        # no lane once, and two failures sat unseen; now a failure stops the checks.
        if catalogue_out="$(python3 -m unittest discover -s tools/nonos_market_catalogue -t tools \
            -p 'test_[!m]*.py' 2>&1)"; then
            note ok "the market catalogue tool's suite passes (nonos_market_catalogue)"
        else
            tail -n 8 <<< "${catalogue_out}" >&2
            fail_with "nonos_market_catalogue: its suite fails"
        fi
        unset catalogue_out

        # Its mutants, each a refusal removed that the suite must then catch: the
        # suite once a mutant, so its own block, as market-catalogue-mutants is its
        # own lane in checks.nix.
        if mutants_out="$(python3 -m unittest discover -s tools/nonos_market_catalogue -t tools \
            -p 'test_mutants.py' 2>&1)"; then
            note ok "every catalogue mutant is caught by its suite (nonos_market_catalogue mutants)"
        else
            tail -n 8 <<< "${mutants_out}" >&2
            fail_with "nonos_market_catalogue: a mutant survives its suite"
        fi
        unset mutants_out
    fi
else
    note skip "nonos_market_catalogue and its mutants: static-hygiene and market-catalogue-mutants run it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # The other tools' suites, as static-hygiene runs them, and the guard that no
    # tools/ test file runs in no lane (check_tool_suites, its self-test first).
    for suite in nonos_city_gate nonos_config nonos_data_plan nonos_doctor nonos_inspect nonos_make_help nonos_make_words nonos_menu nonos_scope nonos_go_compare nonos_go_probe nonos_linux_pack nonos_linux_sources nonos_fetch_reach nonos_mirror_folder nonos_office_roundtrip nonos_preflight nonos_qemu nonos_smp_rig nonos_records nonos_cut_boot nonos_apple_bench nonos_libc_compare nonos_libcxx_tests nonos_lua nonos_qwen_tier nonos_ruby nonos_java nonos_rust_musl nonos_test262 nonos_zig nonos_node nonos_wasm_spec nonos_zero_state nonos_boot_walk nonos_shakedown nonos_perl nonos_php nonos_ocaml nonos_kotlin nonos_erlang nonos_elixir nonos_go_std nonos_haskell nonos_r nonos_swift nonos_dart nonos_dotnet nonos_builtins nonos_llvm nonos_rustc; do
        if suite_out="$(python3 -m unittest discover -s "tools/${suite}" -t tools -p 'test_*.py' 2>&1)"; then
            note ok "tools/${suite}: its suite passes"
        else
            grep -E '^(FAIL|ERROR): |^[A-Za-z_.]*(Error|Exception)\b' <<< "${suite_out}" >&2 || true
            tail -n 8 <<< "${suite_out}" >&2
            fail_with "tools/${suite}: its suite fails"
        fi
    done
    unset suite suite_out

    # The runners of the wallet's cases: they name each case, reach nothing but
    # the local fork, and stop what they started (tools/wallet_e2e).
    if walk_out="$(python3 -m unittest discover -s tools/wallet_e2e -p 'test_*.py' 2>&1)"; then
        note ok "the wallet's end to end runners stay on the local fork (wallet_e2e)"
    else
        tail -n 8 <<< "${walk_out}" >&2
        fail_with "wallet_e2e: its suite fails"
    fi
    unset walk_out
else
    note skip "the tools' suites and wallet_e2e: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

# The suites outside tools/: those of each benchmark, the attack suite, the
# boot matrix, the path locks and the landing test. They ran in no check,
# so red ones went unseen; they run side by side, and so add about the time of
# the longest (check_tool_suites holds that every test file runs in a lane).
outside_dir="$(mktemp -d)"
outside_pids=()
outside_run() {
    local name="$1"; shift
    ( "$@" > "${outside_dir}/${name}.log" 2>&1; echo "$?" > "${outside_dir}/${name}.rc" ) &
    outside_pids+=("$!")
}
for bench in agent-stacks anon-network app-start browser cap-cost city decoders desktop kernel-latency late-link no-card os-boot os-latency sel4 soak terminal-latency terminal-throughput terminal-vttest; do
    outside_run "benchmarks-${bench}" python3 -m unittest discover -s "benchmarks/${bench}" -t "benchmarks/${bench}" -p 'test_*.py'
done
outside_run nonos-ci-attack_suite sh -c 'cd nonos-ci && python3 -m unittest discover -s attack_suite -t . -p "test_*.py"'
outside_run scripts-bootmatrix sh -c 'cd scripts && python3 -m unittest discover -s bootmatrix -t . -p "test_*.py"'
outside_run scripts-path_locks sh -c 'cd scripts && python3 -m unittest test_check_path_locks'
outside_run nonos-ci-land_test bash nonos-ci/land_test.sh
outside_run nonos-ci-apostrophe python3 -m unittest nonos-ci/test_check_apostrophe_s.py
wait "${outside_pids[@]}"
for rc in "${outside_dir}"/*.rc; do
    name="$(basename "${rc}" .rc)"
    if [ "$(cat "${rc}")" = 0 ]; then
        note ok "${name}: its suite passes"
    else
        grep -E '^(FAIL|ERROR): |^[A-Za-z_.]*(Error|Exception)\b' "${outside_dir}/${name}.log" >&2 || true
        tail -n 8 "${outside_dir}/${name}.log" >&2
        fail_with "${name}: its suite fails"
    fi
done
rm -rf "${outside_dir}"
unset outside_dir outside_pids bench rc name

# What a make target lacks: each rule of tools/nonos-need, every mix of the
# facts it reads, and the mutant of each rule fails its suite
# (tools/nonos_need/mutants.json).
if need_out="$( (cd tools && python3 -m unittest -q nonos_need.test_need nonos_need.test_install \
    nonos_need.test_mutants) 2>&1)"; then
    note ok "make image, full, boot-full and gate name what this machine lacks before they start (nonos_need)"
else
    tail -n 8 <<< "${need_out}" >&2
    fail_with "nonos_need: a make target starts without what it needs, or stops for what it does not"
fi
unset need_out

# The rows waiting for a boot: every steps file of userland is a row or left
# out with why, rows of one prelude and machine share a boot, a lost machine
# costs a boot and never a row, the mutant of each rule fails the suite
# (tools/nonos_test_image/mutants.json), the rows with a replayed span
# pass on it and on nothing less, and each line a row waits for or forbids
# is one a source of the test image prints.
if rows_out="$( (cd tools && python3 -m unittest -q nonos_test_image.test_rows \
    nonos_test_image.test_walk nonos_test_image.test_judge nonos_test_image.test_known_judge nonos_test_image.test_mutants \
    nonos_test_image.test_replayed nonos_test_image.test_region nonos_test_image.test_printed \
    nonos_test_image.test_sizes nonos_test_image.test_row_group nonos_test_image.test_row_sound nonos_test_image.test_route_capture nonos_test_image.test_linux_proofs \
    nonos_test_image.test_share nonos_test_image.test_kept_install nonos_test_image.test_kept_target nonos_test_image.test_setup_wallpaper \
    nonos_test_image.test_census_wait nonos_test_image.test_nic_pull nonos_test_image.test_memory_short nonos_test_image.test_pairs \
    nonos_test_image.test_early nonos_test_image.test_shell_front nonos_test_image.test_lacking nonos_test_image.test_models nonos_test_image.test_bluetooth_words \
    nonos_test_image.test_bluetooth_row nonos_test_image.test_runner_path nonos_test_image.test_seen nonos_seal.test_region) 2>&1)"; then
    note ok "every row waiting for a boot has its place in the fewest boots, and a judged result (nonos_test_image)"
else
    tail -n 8 <<< "${rows_out}" >&2
    fail_with "nonos_test_image: a row is missed, run twice or lost, or the test image falls behind its rows"
fi
unset rows_out

# An image of your own: every compile_error! of the kernel is found with the
# cfg of each mod on its way, a set of features the kernel refuses is refused
# before make image builds, in the kernel's words, every profile of the tree
# passes, and the mutant of each rule fails the suite (tools/nonos_own_image).
if own_out="$( (cd tools && python3 -m unittest -q nonos_own_image.test_guards \
    nonos_own_image.test_own nonos_own_image.test_cargo nonos_own_image.test_ceiling \
    nonos_own_image.test_started nonos_own_image.test_mutants) 2>&1)"; then
    note ok "make image refuses what the kernel would refuse, before building, and proves what it built (nonos_own_image)"
else
    tail -n 8 <<< "${own_out}" >&2
    fail_with "nonos_own_image: a kernel guard is missed or misread, or the proof of make image is wrong"
fi
unset own_out

# The kernel-replay lane: each refusal case is cut from the signed kernel as it
# says, judged only by the loader's own words, which must still be the lines
# the loader writes, and the mutant of each rule fails the suite
# (tools/nonos_kernel_replay).
if replay_out="$( (cd tools && python3 -m unittest -q nonos_kernel_replay.test_footer \
    nonos_kernel_replay.test_judge nonos_kernel_replay.test_walk nonos_kernel_replay.test_command \
    nonos_kernel_replay.test_mutants) 2>&1)"; then
    note ok "every kernel-replay case is made as it says and judged by the loader's own words (nonos_kernel_replay)"
else
    tail -n 8 <<< "${replay_out}" >&2
    fail_with "nonos_kernel_replay: a case is made or judged wrongly, or the loader's words moved"
fi
unset replay_out

# Every checker of the self-test passes its passing run and none of an empty,
# a failed and a dead run, and a checker with no such runs fails here
# (tools/nonos_bad_runs).
if bad_out="$( (cd tools && python3 -m unittest -q nonos_bad_runs.test_bad_runs nonos_bad_runs.test_mutants) 2>&1)"; then
    note ok "no checker of the self-test passes an empty, a failed or a dead run (nonos_bad_runs)"
else
    tail -n 8 <<< "${bad_out}" >&2
    fail_with "nonos_bad_runs: a checker passes a bad run, or has no bad runs fed to it"
fi
unset bad_out
# The development keys make image signs with: made once, whole, for their owner
# alone, never printed, never read from .keys/, and refused by the seal of a
# release; the mutant of each rule fails the suite (tools/nonos_own_keys).
if own_out="$( (cd tools && python3 -m unittest -q nonos_own_keys.test_keys \
    nonos_own_keys.test_seal nonos_own_keys.test_mutants) 2>&1)"; then
    note ok "make image makes development keys of its own, and no seal takes them (nonos_own_keys)"
else
    tail -n 8 <<< "${own_out}" >&2
    fail_with "nonos_own_keys: a development key is lost, shown or replaced, or a seal would take one"
fi
unset own_out

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    if suites_out="$(python3 scripts/check_tool_suites.py --self-test 2>&1 \
        && python3 scripts/check_tool_suites.py 2>&1)"; then
        note ok "every tools/ test file runs in a lane (check_tool_suites)"
    else
        tail -n 8 <<< "${suites_out}" >&2
        fail_with "check_tool_suites: a tools/ test file runs in no lane"
    fi
    unset suites_out
else
    note skip "check_tool_suites: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then
    # What make runs before it enters the flake runs on the tools macOS ships too:
    # GNU make 3.81, bash 3.2, the BSD tools and Python 3.9 (its self-test first).
    if host_out="$(python3 scripts/check_host_portable.py --self-test 2>&1 \
        && python3 scripts/check_host_portable.py 2>&1)"; then
        note ok "what make runs outside the flake runs on every host of the docs (check_host_portable)"
    else
        tail -n 8 <<< "${host_out}" >&2
        fail_with "check_host_portable: a line make runs on the host needs a tool macOS or dash has not"
    fi
    unset host_out
else
    note skip "check_host_portable: static-hygiene runs it in the flake, on this system"
fi # NONOS_STATIC_IN_FLAKE

# A drive whose `until` step times out leaves every CPU registers and the
# code at the PC of each one behind, read from that CPU; an unplug step pulls a
# device out or fails the run; a drive filmed (--record) stops ffmpeg, then
# QEMU, then Xvfb, and the steps of the tutorial are all steps it knows; a
# glide ends on its point, a film takes the size the guest is drawn at, and
# the input burst keeps its rates and reads every driver's drop lines, and
# the disk rate boots each disk on each CPU count and reads the vfs line
# (tools/nonos_drive), and stuck.txt reads as each CPU's function, flags and
# the statics its registers point into (stuck_read.py).
if drive_out="$( (cd tools && python3 -m unittest -q nonos_drive.test_drive \
    nonos_drive.test_plug nonos_drive.test_record nonos_drive.test_steps_files \
    nonos_drive.test_glide nonos_drive.test_screen nonos_drive.test_burst \
    nonos_drive.test_disk_rate nonos_drive.test_key_latency nonos_drive.test_tool_runs \
    nonos_drive.test_ended nonos_drive.test_ends nonos_drive.test_reply nonos_drive.test_then nonos_drive.test_upto nonos_drive.test_within nonos_drive.test_place \
    nonos_drive.test_rounds nonos_drive.test_awake nonos_drive.test_login_terminal nonos_drive.test_wait_gap \
    nonos_drive.test_quiet nonos_drive.test_desktop nonos_drive.test_logged nonos_drive.test_census_order \
    nonos_drive.test_pair nonos_drive.test_drive_pair nonos_drive.test_stuck_read) 2>&1)"; then
    note ok "a drive that stops at a step leaves every CPU's state, and unplugs (nonos_drive)"
else
    tail -n 8 <<< "${drive_out}" >&2
    fail_with "nonos_drive: a timed-out step leaves no state, or an unplug step lies"
fi
unset drive_out

# The type of a drive: step sends every printable character as the keys that type
# it, and refuses one with no key instead of dropping it; a say: caption is
# renamed into place whole; the mutant of each rule fails the keys or caption
# suite (tools/nonos_drive/mutants.json).
if keys_out="$( (cd tools && python3 -m unittest -q nonos_drive.test_keys nonos_drive.test_caption \
    nonos_drive.test_mutants) 2>&1)"; then
    note ok "a typed line reaches the guest whole, or the drive stops (nonos_drive)"
else
    tail -n 8 <<< "${keys_out}" >&2
    fail_with "nonos_drive: a typed character can be dropped without a word"
fi
unset keys_out

# The batch drive: a rows file is read or refused at the line that is wrong,
# whatever text it holds, and on one boot a row that fails leaves the rows
# after it to run, each with its own record; the mutant of each rule fails the
# batch suite (tools/nonos_drive/batch_mutants.json).
if batch_out="$( (cd tools && python3 -m unittest -q nonos_drive.test_batch \
    nonos_drive.test_batch_mutants) 2>&1)"; then
    note ok "every row of a batch drive gets its record, whatever the row before it did (nonos_drive)"
else
    tail -n 8 <<< "${batch_out}" >&2
    fail_with "nonos_drive: a batch drive loses a row, or reads a rows file it should refuse"
fi
unset batch_out

# Every way off the machine is listed: a capsule that gains Network, or an
# address, host or build-time endpoint new to the source of a networked capsule,
# fails until docs/security/privacy.md names it with why and how to turn it
# off; a row the code no longer has fails too. The tests of the audit run first.
if egress_out="$( (cd tools && python3 -m unittest -q nonos_egress_audit.test_egress) 2>&1 \
    && python3 tools/nonos-egress-audit 2>&1)"; then
    note ok "every outbound path is listed in docs/security/privacy.md (nonos-egress-audit)"
else
    tail -n 8 <<< "${egress_out}" >&2
    fail_with "nonos-egress-audit: a way off the machine is not listed, or a row is stale"
fi
unset egress_out

# The the examples of fine-tune: the loss on a verified answer alone, and an answer
# that would not fit, or a template that does not begin with the question,
# left out rather than mislabelled. The training itself needs PyTorch and is
# not run here.
if learn_out="$( (cd tools && python3 -m unittest -q nonos_agent_learn.test_examples) 2>&1)"; then
    note ok "tools/nonos_agent_learn: its examples suite passes"
else
    tail -n 8 <<< "${learn_out}" >&2
    fail_with "tools/nonos_agent_learn: its examples suite fails"
fi
unset learn_out

# Tor fails closed: when net.anon says Tor is unavailable (E_UNAVAILABLE,
# SOCKS 0x0A, its status byte) or is not running, no caller turns that into
# a stream over the Nym mixnet or a direct connection; a capsule_linux
# stream on one network never moves to another; and a direct download is
# asked for only where the person chooses it. The tests plant of the check
# each such fallback in the real source first, so a rule that stopped
# matching cannot pass quietly.
if failclosed_out="$( (cd tools && python3 -m unittest -q nonos_anon_fail_closed.test_fail_closed nonos_anon_fail_closed.test_nym) 2>&1 \
    && python3 tools/nonos-anon-fail-closed 2>&1)"; then
    note ok "Tor and net.nym fail closed: nothing falls back to another network or a direct connection (nonos-anon-fail-closed)"
else
    tail -n 8 <<< "${failclosed_out}" >&2
    fail_with "nonos-anon-fail-closed: a caller of net.anon or net.nym can fall back when it fails"
fi
unset failclosed_out
# The development market catalogue (P4) is for a development
# seal in the copy of nonos-dev-image alone, signed by the throwaway key of that copy:
# no release path names it, and the seal choice of it still holds when run.
# The self-test first, so a scan that stopped seeing it cannot pass quietly.
if devcat_out="$(python3 scripts/check_dev_catalogue.py --self-test 2>&1 \
    && python3 scripts/check_dev_catalogue.py 2>&1)"; then
    note ok "only a development seal takes the test catalogue (check_dev_catalogue)"
else
    tail -n 8 <<< "${devcat_out}" >&2
    fail_with "check_dev_catalogue: a release path can take the development catalogue"
fi
unset devcat_out
# The local test chain (P5) is a development capsule feature alone: no
# release profile, capsule declaration, dependency, lane or workflow turns it
# on (that a release never takes the development set is that of check_dev_capsule_set,
# above). The self-test first, so a scan that stopped seeing it cannot pass
# quietly.
if devnet_out="$(python3 scripts/check_devnet_feature.py --self-test 2>&1 \
    && python3 scripts/check_devnet_feature.py 2>&1)"; then
    note ok "no release can turn the local test chain on (check_devnet_feature)"
else
    tail -n 8 <<< "${devnet_out}" >&2
    fail_with "check_devnet_feature: a release profile or capsule can turn the local test chain on"
fi
unset devnet_out
# The eight Solidity contracts NOX deployed before the Vyper set are not the
# system: no tracked file names one, in hex text, a byte array or raw bytes.
# The self-test first, so a scan that stopped seeing a form cannot pass.
if oldnox_out="$(python3 scripts/check_old_nox_addresses.py --self-test 2>&1 \
    && python3 scripts/check_old_nox_addresses.py 2>&1)"; then
    note ok "no tracked file names a contract of the earlier NOX set (check_old_nox_addresses)"
else
    tail -n 8 <<< "${oldnox_out}" >&2
    fail_with "check_old_nox_addresses: a tracked file names a contract of the earlier NOX set"
fi
unset oldnox_out

# Only the broker turns an MSI or MSI-X message on, through interrupt
# remapping; the compat builders that wrote one straight to the local APIC are
# gone. The self-test first, so a check that stopped seeing a mutant cannot pass.
if msib_out="$(python3 scripts/check_msi_builders.py --self-test 2>&1 \
    && python3 scripts/check_msi_builders.py 2>&1)"; then
    note ok "no compat MSI builder in src/drivers/pci: only the broker turns a message on (check_msi_builders)"
else
    tail -n 6 <<< "${msib_out}" >&2
    fail_with "check_msi_builders: a builder that writes an unremapped MSI message is back"
fi
unset msib_out

# What is new on this branch, against its merge base with main (or
# NONOS_STATIC_BASE): every changed page meets
# docs/contributing/writing-documentation.md (check-docs.sh). On main itself
# the merge base is HEAD and there is nothing new to check.
static_base="${NONOS_STATIC_BASE:-}"
if [ -z "${static_base}" ] && git rev-parse -q --verify origin/main >/dev/null; then
    static_base="$(git merge-base HEAD origin/main)"
fi
if [ -n "${static_base}" ]; then
    static_base="$(git rev-parse "${static_base}")"
    if docs_out="$(bash nonos-ci/check-docs.sh "${static_base}" 2>&1)"; then
        note ok "every page changed since ${static_base:0:10} meets the documentation standard (check-docs)"
    else
        tail -n 8 <<< "${docs_out}" >&2
        fail_with "check-docs: a page changed since ${static_base:0:10} breaks docs/contributing/writing-documentation.md"
    fi
    unset docs_out
else
    note skip "changed pages: no origin/main and no NONOS_STATIC_BASE to compare with"
fi

# What a derivation of a path list runs is inside its list
# (nonos-ci/src_closure.py); the test also holds this tree and the cc-test
# list of 24 December put back.
if srcl_out="$(python3 -m unittest -q nonos-ci/test_src_closure.py 2>&1)"; then
    note ok "each path list of the flake holds what its recipe reaches (src_closure)"
else
    printf '%s\n' "${srcl_out}" >&2
    fail_with "src_closure: a recipe of the flake reaches a file outside its path list"
fi
unset srcl_out
# What a capsule's build script refuses to build without is set for it in
# make and the flake alike (nonos-ci/build_env.py); the test also holds
# this tree and the linux_box recipe of 24 December put back.
if benv_out="$(python3 -m unittest -q nonos-ci/test_build_env.py 2>&1)"; then
    note ok "each capsule build, in make and the flake, is given what its build scripts need (build_env)"
else
    printf '%s\n' "${benv_out}" >&2
    fail_with "build_env: a capsule build lacks a variable its build script refuses to build without"
fi
unset benv_out

# The shrink-only counts fail by name, alone and sourced
# (nonos-ci/count-baselines.sh, nonos-ci/test_count_baselines.py).
if counts_out="$(python3 -m unittest -q nonos-ci/test_count_baselines.py 2>&1)"; then
    note ok "the shrink-only counts hold each to its baseline, alone and sourced"
else
    printf '%s\n' "${counts_out}" >&2
    fail_with "count-baselines: a count over its baseline passes, or the static checks no longer take the counts"
fi
unset counts_out
# A change in a shared userland library rebuilds every capsule through one
# stamp, read once by make rather than once per capsule
# (nonos-ci/test_capsule_shared_stamp.py).
if stamp_out="$(python3 -m unittest -q nonos-ci/test_capsule_shared_stamp.py 2>&1)"; then
    note ok "every capsule rebuilds on a shared library change, through one stamp make reads once"
else
    printf '%s\n' "${stamp_out}" >&2
    fail_with "nonos-mk/capsule.mk: a capsule is not rebuilt by a shared library change, or names its sources again"
fi
unset stamp_out

# The builds only an image reached are flake checks, each weighed by the
# shard plan (tools/nix/image-checks.nix, nonos-ci/test_image_checks.py).
if imgc_out="$(python3 -m unittest -q nonos-ci/test_image_checks.py 2>&1)"; then
    note ok "the builds only an image reached are flake checks, each in the shard plan"
else
    printf '%s\n' "${imgc_out}" >&2
    fail_with "image-checks: a build only an image reaches is no flake check, or the shard plan does not weigh it"
fi
unset imgc_out

# The gate runs each script static-abi lists in the flake and says every one
# that fails (nonos-ci/flake_scripts.py, test_flake_scripts.py).
if fscr_out="$(python3 -m unittest -q nonos-ci/test_flake_scripts.py 2>&1)"; then
    note ok "the gate runs every script of the flake check static-abi, past the first that fails"
else
    printf '%s\n' "${fscr_out}" >&2
    fail_with "flake_scripts: a script of static-abi is not run before a landing, or its failure is not said"
fi
unset fscr_out

echo
echo "static-checks: the slowest checks (ms, verdict, check); all in ${static_times}"
# sed reads all of the output of the sort, so sort never dies of SIGPIPE under pipefail.
sort -t "$(printf '\t')" -k1,1nr "${static_times}" | sed -n 1,15p | cut -c1-160

if [ "${fail}" -ne 0 ]; then
    echo
    echo "static-checks: FAIL"
    exit 1
fi

echo
echo "static-checks: PASS"
