# Paths, versions and keys: the global variables every other module builds on.
# No targets live here.
#
# These lanes run inside the shell of the flake only (the Makefile enters it), so
# every tool below is the pinned one on PATH and nothing here asks which
# operating system it is on.

# The component selection tools/nonos-config writes, for the from-config lane.
# Optional: the leading dash keeps an absent file from being an error.
NONOS_CONFIG_FILE ?= .nonos-config
-include $(NONOS_CONFIG_FILE)

BOOTLOADER_DIR := nonos-bootloader
TARGET_DIR     := target
ESP_DIR        := $(TARGET_DIR)/esp
USB_IMG        := $(TARGET_DIR)/nonos.img
# Total image size in MiB. The attested kernel alone is ~70 MB, so keep generous headroom.
USB_IMG_MB     ?= 384
KEYS_DIR       := $(BOOTLOADER_DIR)/keys
# Where the seeds of the capsules and of the trust anchor are.
NONOS_KEYS_DIR := .keys
NONOS_TRUST_DIR := nonos-data/trust

# An image of your own (NONOS_OWN_KEYS=1, set by the nonos-mk-own-* targets) is
# signed with the development keys of this checkout, made once in .nonos-keys
# (tools/nonos_own_keys). Its trust set is under target/, so a fresh clone builds
# one, and neither .keys/ nor nonos-data/trust is read for it or written.
NONOS_OWN_KEYS ?= 0
ifeq ($(NONOS_OWN_KEYS),1)
KEYS_DIR       := .nonos-keys
NONOS_KEYS_DIR := .nonos-keys
NONOS_TRUST_DIR := $(TARGET_DIR)/own-trust
SIGNING_KEY    := $(KEYS_DIR)/signing_key_v1.bin
KERNEL_MLDSA65_PREFIX := $(KEYS_DIR)/kernel_mldsa65
DEVICE_POLICY_KEY := $(NONOS_KEYS_DIR)/device_policy_p256.pem
NONOS_BAKED_TRUST_DIR := $(NONOS_TRUST_DIR)
NONOS_ENROLL_KEY := $(abspath $(NONOS_KEYS_DIR)/enroll_key.bin)
export NONOS_OWN_KEYS NONOS_BAKED_TRUST_DIR NONOS_ENROLL_KEY
endif

export SOURCE_DATE_EPOCH ?= $(shell git log -1 --format=%ct 2>/dev/null || cat tools/nix/source-date-epoch)
export CARGO_INCREMENTAL := 0

# Capsules are independent targets and their shared inputs are real
# prerequisites, so the set fans out safely. NONOS_JOBS=1 when bisecting a
# build failure and interleaved output gets in the way.
#
# How wide is a memory question rather than a core-count one. A rustc pass over
# the kernel crate holds a couple of gigabytes, and make fan-out multiplies
# that by cargo, so sizing purely off logical cores oversubscribes badly:
# eight make jobs each starting an eight-way cargo is dozens of concurrent
# rustc on a machine that fits about six. That drives the host into swap, where
# the build gets slower than it was serial and anything else running, a QEMU
# guest in particular, fails to allocate at all.
#
# So the width is the smaller of the cores and what memory can hold at
# roughly four gigabytes a job, and cargo is held to two jobs a call, so make
# fanning out over capsules runs at most twice that many rustc. Cargo cannot
# share make jobs here: a recipe line without "+" does not inherit the
# jobserver pipe (GNU make closes it; MAKEFLAGS still names it), and "+" would
# make the make -n checks build for real. A width of NONOS_JOBS per cargo
# would run NONOS_JOBS squared.
NONOS_CORES := $(shell nproc)
NONOS_RAM_GB := $(shell python3 -c 'import os; print(os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") >> 30)')
NONOS_JOBS ?= $(shell \
	c=$(NONOS_CORES); m=$$(expr $(NONOS_RAM_GB) / 4); \
	[ "$$m" -lt "$$c" ] && c=$$m; [ "$$c" -lt 1 ] && c=1; echo $$c)
MAKEFLAGS += -j$(NONOS_JOBS)
export CARGO_BUILD_JOBS ?= 2

# Every attestation proof the enroll tool makes, by what it proves: the
# capsules', the kernel and those of the loader. A rebuild that asks for the same
# proof reads it back, checked before use (nonos-stark-enroll/src/stark/cache.rs).
export NONOS_PROOF_CACHE ?= $(CURDIR)/target/proof-cache

# The toolchain is that of the flake: rust-toolchain.toml read through rust-overlay,
# with the std platform layer already applied (tools/nix/capsules.nix). The
# name stays for the recipes that pass it; with no rustup it changes nothing.
TOOLCHAIN := $(shell sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
CARGO     := cargo
NONOS_PYTHON ?= python3
# Compares a capsule `.nonos.caps` section against the capability set its
# manifest is about to be signed for. Runs before every manifest signature, so
# a manifest granting powers the source never declared is never signed.
NONOS_CAPS_CHECK ?= $(NONOS_PYTHON) scripts/check_declared_caps.py
NONOS_BENCH_OUT ?=
NONOS_BENCH_BUILD_CMD ?= make nonos-mk-verify-fast
NONOS_BENCH_SKIP_BUILD ?= 0
NONOS_BENCH_SKIP_BOOT ?= 0
NONOS_BENCH_STRICT ?= 0
NONOS_BENCH_BOOT_TIMEOUT ?= 360
NONOS_BENCH_BOOT_CMD ?=
NONOS_BENCH_HOST_OUT ?= target/bench/host
NONOS_BENCH_BOOT_JSON ?= target/bench/boot-log.json
NONOS_BENCH_SERIAL_LOG ?=
NONOS_BENCH_BASELINE ?=
NONOS_BENCH_CANDIDATE ?=
NONOS_BENCH_REGRESSION_LIMIT ?= 15

UNAME_S := $(shell uname -s)
UNAME_M := $(shell uname -m)
HOST_TARGET := $(shell rustc -vV | sed -n 's/^host: //p')
SHA256 := sha256sum

# Signing key. Auto-generated on first use.
SIGNING_KEY ?= $(KEYS_DIR)/signing_key_v1.bin
KERNEL_MLDSA65_PREFIX ?= $(KEYS_DIR)/kernel_mldsa65
KERNEL_MLDSA65_KEY ?= $(KERNEL_MLDSA65_PREFIX).seed
KERNEL_MLDSA65_PUB ?= $(KERNEL_MLDSA65_PREFIX).pub

# Transparent post-quantum STARK enrollment. Produces the capsule policy root
# and every capsule money-grade membership trailer, verified by the same
# nonos-attest-path the kernel and bootloader link.
NONOS_STARK_ENROLL := nonos-stark-enroll/target/$(HOST_TARGET)/release/nonos-stark-enroll
CAPSULE_SIGN_BIN := nonos-sign/target/release/capsule-sign
ZK_CAPSULE_ROOT  ?= $(NONOS_TRUST_DIR)/policy/zk_capsule_policy_root.bin
# The kernel embeds this root at compile time (security/capsule_attest), so an
# attested kernel build depends on the capsule enrollment having run first.
ZK_POLICY_ROOT   ?= $(ZK_CAPSULE_ROOT)
# Kernel self-attestation: the bootloader embeds this root and verifies the
# the STARK membership trailer of kernel before the jump. Provisioned by the
# kernel enrollment step below.
KERNEL_ATTEST_ROOT_BIN ?= $(NONOS_TRUST_DIR)/policy/kernel_attest_root.bin
KERNEL_ATTEST_TRAILER  ?= $(TARGET_DIR)/kernel-attest/kernel.zk_trailer.bin
KERNEL_ATTEST_ELF      ?= $(TARGET_DIR)/x86_64-nonos/release/nonos-kernel
# The tree of the bootloader. It cannot share those of the kernel, since the loader
# embeds the kernel root; this root is embedded in nothing and is published with
# the release for the device proof and outside verifiers to open.
BOOTLOADER_ATTEST_ROOT_BIN ?= $(NONOS_TRUST_DIR)/policy/bootloader_attest_root.bin
# The boot-root record the kernel checks the loader against. A release uses
# the record a maintainer signs for its bootloader root; a test image, with no such
# record, gets one signed by the scratch policy key, at the rollback index.
BOOT_ROOT_APPROVAL ?= $(NONOS_TRUST_DIR)/policy/boot_root.approval
# A test image: the selftest make lanes (attest, linux) build in the
# throwaway copy with its scratch keys, so their bootloader root is never the
# release root the committed record names, and the record rule stopped them
# ("names another bootloader root"). NONOS_TEST_IMAGE=1 points the record at
# a path no tree carries, so the rule signs a scratch record with
# DEVICE_POLICY_KEY. The committed record is left as it is, and a build
# without the switch still refuses a record for another root.
# nonos-ci/boot_root_test_image_check.py holds both directions, and that only
# the selftest lanes set it.
NONOS_TEST_IMAGE ?= 0
ifeq ($(NONOS_TEST_IMAGE),1)
BOOT_ROOT_APPROVAL := $(TARGET_DIR)/test-image/no-release-boot-root.approval
endif
DEVICE_POLICY_KEY  ?= $(NONOS_KEYS_DIR)/device_policy_p256.pem
BOOTLOADER_ATTEST_TRAILER  ?= $(TARGET_DIR)/bootloader-attest/bootloader.zk_trailer.bin
_boot_comma := ,
EMBED_TOOL       := $(BOOTLOADER_DIR)/tools/embed-trailer/target/$(HOST_TARGET)/release/embed-trailer
SIGN_TOOL        := $(BOOTLOADER_DIR)/tools/sign-kernel/target/$(HOST_TARGET)/release/sign-kernel

# Anti-rollback index baked into and signed over the kernel image. Starts at 1,
# the minimum the bootloader accepts (index 0 means unset and is rejected); bump
# only for security-critical releases. The TPM monotonic counter enforces it as
# a floor so an older signed kernel cannot be rolled back onto a device.
NONOS_ROLLBACK_INDEX ?= 1

# Changing the index must force a re-sign: the signed kernel does not otherwise
# depend on the value, so it keys on this per-index stamp.
NONOS_ROLLBACK_STAMP := $(TARGET_DIR)/.rollback-index.$(NONOS_ROLLBACK_INDEX)

# Header and status line, shown once per invocation. Fields are read from
# the working tree at parse time.
NONOS_BRANCH    := $(shell git rev-parse --abbrev-ref HEAD 2>/dev/null || echo detached)
NONOS_COMMIT    := $(shell git rev-parse --short HEAD 2>/dev/null || echo none)
NONOS_DIRTY     := $(shell test -n "$$(git status --porcelain 2>/dev/null)" && echo '*' || echo '')
NONOS_ATTESTED  := $(shell ls $(NONOS_TRUST_DIR)/capsules/*.zk_trailer.bin 2>/dev/null | wc -l | tr -d ' ')
NONOS_SIGNED    := $(shell ls $(NONOS_TRUST_DIR)/capsules/*.manifest.bin 2>/dev/null | wc -l | tr -d ' ')
NONOS_KERNEL_ROOT_FPR := $(shell test -f $(KERNEL_ATTEST_ROOT_BIN) && $(SHA256) $(KERNEL_ATTEST_ROOT_BIN) | cut -c1-16 || echo unenrolled)

define NONOS_BANNER

  ███╗   ██╗ ██████╗ ███╗   ██╗ ██████╗ ███████╗
  ████╗  ██║██╔═══██╗████╗  ██║██╔═══██╗██╔════╝
  ██╔██╗ ██║██║   ██║██╔██╗ ██║██║   ██║███████╗
  ██║╚██╗██║██║   ██║██║╚██╗██║██║   ██║╚════██║
  ██║ ╚████║╚██████╔╝██║ ╚████║╚██████╔╝███████║
  ╚═╝  ╚═══╝ ╚═════╝ ╚═╝  ╚═══╝ ╚═════╝ ╚══════╝
endef
export NONOS_BANNER

# NONOS_QUIET=1 keeps stdout to what a target prints, for tools that parse it.
ifeq ($(NONOS_QUIET),)
$(info $(NONOS_BANNER))
endif

