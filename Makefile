# SPDX-License-Identifier: AGPL-3.0-or-later
#
# NONOS is built by its flake (flake.nix, tools/nix/). This file is the short
# way to type it: every target is one nix command, and you need nothing but Nix.
#
#   1. build   make                  the kernel, every capsule, the Linux
#                                    userland and the loader, unsigned and
#                                    reproducible: anyone gets the same bytes
#              make check            every proof crate and every static check
#
#   2. seal    make seal             enroll, sign and pack those bytes into a
#                                    bootable image, with the release keys. The build
#                                    never holds a key and the seal never
#                                    compiles; this is the one seam between them
#
#   3. boot    make boot             the sealed image under QEMU
#              make boot-install     beside a blank disk, to try the installer
#              make boot-installed   the disk the installer wrote, alone
#              make usb DISK=...     write the sealed image to a stick
#
#   4. test    make dev-image        the development twin of a profile, sealed with
#                                    throwaway keys in target/dev and path-only
#                                    attestation: minutes, no prover, no real key
#              make dev-boot         boot it under QEMU
#              make menu             choose what an image of your own carries,
#              make image            build it, and
#              make boot-image       boot it
#              make selftest         three boots that each try what an attacker
#                                    would, and the verdict on every attempt
#                                    (docs/security/self-test.md)
#              make selftest-linux   one of them alone (capsule, attest, linux)
#
#   A boot keeps its data disk, and the encrypted volume on it, from one boot
#   to the next. FRESH=1 starts it again; MODEL=auto lays the Qwen tier setup
#   picks for the memory on that new disk (or MODEL=small, MODEL=qwen3-4b ...):
#              make dev-boot FRESH=1 MODEL=auto
#
#   make profiles       what each profile is for, and its privacy posture
#   PROFILE=airgapped make build seal boot    the same for another profile
#   make shell          the pinned toolchain, for work by hand
#   make doctor         which targets this machine can run, and what is missing
#                       for the others (FOR=usb for one of them, JSON=1)
#   JOBS=1              builds one thing at a time, on a machine short of memory
#
# tools/nix/README.md says all of it at length. The nonos-mk-* lanes in mk/
# (smoke tests, the attack suite, the boot matrix) run in the shell of the flake;
# `make nonos-mk-<lane>` enters it.

.DEFAULT_GOAL := build

PROFILE ?=
ATTR := $(if $(PROFILE),$(PROFILE),default)
NIX ?= nix
# Every nix make starts, and every nix those start, has flakes on, whatever
# nix.conf says; what NIX_CONFIG held already is kept. JOBS=1 builds one
# derivation at a time, for a machine short of memory.
define NIX_FLAKES
$(NIX_CONFIG)
extra-experimental-features = nix-command flakes
$(if $(JOBS),max-jobs = $(JOBS))
endef
export NIX_CONFIG := $(NIX_FLAKES)
include mk/top/host.mk
# The data disk and the model a boot starts with (tools/nonos_qemu/disk.py).
BOOT_DISK = $(if $(FRESH),--fresh) $(foreach m,$(MODEL),--model $(m))
# What make menu chose (tools/nonos-config writes it): its NONOS_BOOT_* fields
# are the defaults of the variables below. The command line wins over them, and
# a variable of the environment that has such a name by chance does not count.
include mk/top/choice.mk
$(foreach v,SMP IOMMU GPU MEM TPM NET CAPTURE DATA BLANK SCREEN PACKAGE_DRIVE MODEL_DRIVE,\
	$(if $(filter command,$(origin $v)),,$(eval $v := $(NONOS_BOOT_$v))))
# The machine a boot is given (tools/nonos_qemu): SMP CPUs, 1 to the 256 of
# MAX_CPUS (src/smp/constants.rs); IOMMU intel or amd, an emulated VT-d or
# AMD-Vi with interrupt remapping (tools/nonos_qemu/iommu.py), or off; GPU
# virtio-gpu (the default), gop (the firmware framebuffer alone) or bga; MEM
# such as 8G; TPM crb (the default), tis or none; NET nat (the default),
# isolated (nothing past this machine) or off; CAPTURE=on writes what the guest
# sends to target/boot-net.pcap; DATA the bus of the data disk, virtio, nvme or
# ahci; BLANK a second, empty disk of so many GiB for the installer; SCREEN such
# as 1280x800, of virtio-gpu alone; PACKAGE_DRIVE and
# MODEL_DRIVE a drive image of each kind, read-only.
BOOT_HW = $(if $(SMP),--smp $(SMP)) $(if $(filter intel amd,$(IOMMU)),--lane iommu=$(IOMMU)) \
	$(if $(filter gop,$(GPU)),--lane gpu=gop-only) $(if $(filter bga,$(GPU)),--lane gpu=bga) \
	$(if $(MEM),--mem $(MEM)) $(if $(filter isolated off,$(NET)),--net $(NET)) \
	$(if $(filter on,$(CAPTURE)),$(if $(filter off,$(NET)),,--capture target/boot-net.pcap)) \
	$(if $(filter nvme ahci,$(DATA)),--lane data=$(DATA)) $(if $(SCREEN),--size $(SCREEN)) \
	$(if $(PACKAGE_DRIVE),--package-drive $(PACKAGE_DRIVE)) $(if $(MODEL_DRIVE),--model-drive $(MODEL_DRIVE)) \
	$(if $(BLANK),$(if $(findstring --install,$(QEMU_ARGS)),,--install-target $(BLANK)))
BOOT_TPM = $(if $(filter none,$(TPM)),,--tpm$(if $(filter tis,$(TPM)), --lane tpm-tis))
# A boot recipe runs this first, on the same line, so a value it refuses
# never reaches QEMU. The shell is given each value in quotes, so none is run.
BOOT_HW_CHECK = $(foreach v,IOMMU GPU SMP MEM TPM NET CAPTURE \
	DATA BLANK SCREEN PACKAGE_DRIVE MODEL_DRIVE,$v='$(subst ','\'',$($v))';) \
	case "$$IOMMU" in ""|off|intel|amd) ;; *) echo "IOMMU=$$IOMMU: intel, amd or off"; exit 2;; esac; \
	case "$$GPU" in ""|virtio-gpu|gop|bga) ;; *) echo "GPU=$$GPU: virtio-gpu, gop or bga"; exit 2;; esac; \
	case "$$SMP" in "") ;; *[!0-9]*) echo "SMP=$$SMP: a count of CPUs, 1 to 256"; exit 2;; \
	*) [ "$$SMP" -ge 1 ] && [ "$$SMP" -le 256 ] || { echo "SMP=$$SMP: 1 to 256, the MAX_CPUS of the kernel"; exit 2; };; esac; \
	case "$$MEM" in "") ;; 0*|*[!0-9GM]*|*[GM]?*|[GM]|*[!GM]) echo "MEM=$$MEM: memory such as 8G or 4096M"; exit 2;; esac; \
	case "$$TPM" in ""|none|crb|tis) ;; *) echo "TPM=$$TPM: crb, tis or none"; exit 2;; esac; \
	case "$$NET" in ""|nat|isolated|off) ;; *) echo "NET=$$NET: nat, isolated or off"; exit 2;; esac; \
	case "$$CAPTURE" in ""|off|on) ;; *) echo "CAPTURE=$$CAPTURE: on or off"; exit 2;; esac; \
	case "$$DATA" in ""|virtio|nvme|ahci) ;; *) echo "DATA=$$DATA: virtio, nvme or ahci"; exit 2;; esac; \
	case "$$BLANK" in "") ;; 0*|*[!0-9]*) echo "BLANK=$$BLANK: 3 to 2048 GiB"; exit 2;; \
	*) [ "$$BLANK" -ge 3 ] && [ "$$BLANK" -le 2048 ] || { echo "BLANK=$$BLANK: 3 to 2048 GiB"; exit 2; };; esac; \
	for drive in "$$PACKAGE_DRIVE" "$$MODEL_DRIVE"; do case "$$drive" in *[!A-Za-z0-9._/~+-]*) \
	echo "$$drive: the path of a drive image, of letters, digits and . _ / ~ + -"; exit 2;; esac; done; \
	case "$$SCREEN" in "") ;; [1-9]*[0-9]x[1-9]*[0-9]) case "$$SCREEN" in *[!0-9x]*|*x*x*) echo "SCREEN=$$SCREEN: a size such as 1280x800"; exit 2;; esac;; \
	*) echo "SCREEN=$$SCREEN: a size such as 1280x800"; exit 2;; esac

.PHONY: build check seal boot dev-image dev-boot selftest boot-install boot-installed qemu qemu-tpm qemu-install qemu-installed profiles shell usb doctor clean help menu image gate full boot-full test-image test-rows twice boot-image copyleft-sources

# The build, then its receipt: every artifact, the toolchain and every pinned
# input by hash, what the seal will sign, and whether these are the bytes the
# committed receipts/<profile>.json names. A tree with tracked changes outside
# receipts/ gets its receipt shown, not written: a receipt names its commit.
RECEIPT_DIRTY = $(shell git status --porcelain --untracked-files=no -- . ':(exclude)receipts' | grep -q . && echo --show-only)
## Build: the kernel, every capsule, the userland and the loader, unsigned, then the receipt
build:
	@$(NEED) build
	$(NIX) build .#$(ATTR)
	@$(NIX) run .#receipt -- $(RECEIPT_DIRTY)
	@echo "Next: make seal (with your keys), then make boot."

# Every check, then what each proved: passed or failed, tests run, the bill of
# materials. The record goes to receipts/check-<system>.json.
## Test: every proof crate and static check, with the record in receipts/
check:
	@$(NEED) check && $(NIX) run .#check-report$(if $(JOBS), -- --jobs $(JOBS))

## Build: enroll, sign and pack the build into a bootable image, with the release keys
seal:
	@$(NEED) seal
	$(NIX) run .#seal -- $(if $(PROFILE),--profile $(PROFILE)) $(SEAL_ARGS)

# Every boot attaches a software TPM, so the loader measures what it starts.
## Boot: the sealed image under QEMU with a software TPM (SMP=, IOMMU=intel|amd, GPU=gop|bga)
boot:
	@$(BOOT_HW_CHECK); $(if $(findstring --image,$(QEMU_ARGS)),,$(NEED) boot && )$(NIX) run .#qemu -- $(if $(PROFILE),--profile $(PROFILE)) $(BOOT_TPM) $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

## Configure: what each profile is for, and its privacy posture
profiles:
	@cat "$$($(NIX) build .#profiles --no-link --print-out-paths)"

# The pinned source of every copyleft program the image ships, the scripts
# that build those programs, a manifest and SHA256SUMS, in one directory to
# keep beside a release; it is checked complete against
# tools/nonos_sbom/beside.json. It fetches what target/src-cache lacks and
# publishes nothing.
SOURCES_OUT ?= target/copyleft-sources
## Build: the pinned sources and build scripts of the copyleft programs, in SOURCES_OUT
copyleft-sources:
	@$(HOST_PY) tools/nonos-copyleft-sources $(SOURCES_OUT)

## Tools: the pinned toolchain of the flake, for work by hand
shell:
	$(NIX) develop

## Tools: remove result links and target/
clean:
	rm -rf result result-* target

## Tools: this list, generated from the targets
help:
	@$(HOST_PY) tools/nonos-make-help

include mk/top/dev.mk mk/top/boot.mk mk/top/config.mk

# The lanes in mk/ need the tools of the flake; outside its shell they enter it.
# The compile-only check-dark-features needs only cargo, so it is read either way,
# with the nsh release-refusal check it runs (mk/56-nsh-release.mk).
include mk/55-dark-features.mk
include mk/56-nsh-release.mk
# The make of the flake by name, not $(MAKE): on macOS that is the path of its
# own make, 3.81, which would then read these lanes.
ifeq ($(NONOS_IN_FLAKE),)
nonos-mk-% ci-%:
	@$(NIX) develop --command make --no-print-directory $@
else
include $(sort $(wildcard mk/*.mk))
endif
