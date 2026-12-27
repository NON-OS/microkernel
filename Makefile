# SPDX-License-Identifier: AGPL-3.0-or-later
#
# NONOS is built by its flake (flake.nix, tools/nix/). This file is the short
# way to type it: a few words, each one job, and you need nothing but Nix.
#
#   make            opens the menu in a terminal; with none, prints the words
#   make image      THE image: FOR=desktop|laptop|server|airgap|small|everything,
#                   a profile or a saved choice; without FOR the saved choice,
#                   and without one the desktop
#   make run        starts the newest image, whichever command built it
#                   (FOR=, HEADLESS=1, INSTALL=1, INSTALLED=1)
#   make usb        writes that same image to a stick, asking twice
#   make test       what a change needs before it is sent
#   make status     what is built here, and the next step
#   make doctor     what this machine can do, and how to install what it lacks
#   make release    the signed release, with the release keys
#   make help       the words; make help all shows every target, in groups
#
# Every older name still works, with the same recipe, and says its word first
# (tools/nonos_make_words). tools/nix/README.md says all of it at length. The
# nonos-mk-* lanes in mk/ (smoke tests, the attack suite, the boot matrix) run in
# the shell of the flake; `make nonos-mk-<lane>` enters it.

.DEFAULT_GOAL := .nonos-start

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
# The few words of make: the short help, the line an older name says, and the
# images make run and make status find (tools/nonos_make_words).
WORDS = $(HOST_PY) tools/nonos-make-words
# The line an older name says first, its word now; not when a word ran it.
SAY_WORD = $(WORDS) old $@
# A value of the command line, quoted for the shell of a recipe.
QUOTED = '$(subst ','\'',$(1))'
# A step of a long build: what it does, its command, and the command to try
# when it fails. The steps of a target run in order under one live line, with
# the whole output in target/logs (tools/nonos_make_words/steps.py).
STEP = $(call QUOTED,$(1)) $(call QUOTED,$(2)) $(call QUOTED,$(3))
STEPS = $(WORDS) steps
# A goal no rule makes gets the nearest word, after every makefile is read;
# in the shell of the flake, where the lanes build files, make says it itself.
ifeq ($(NONOS_IN_FLAKE),)
.DEFAULT:
	@$(WORDS) typo $@ $(MAKECMDGOALS)
endif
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

.PHONY: .nonos-start all test release run status build check seal boot dev-image dev-boot selftest boot-install boot-installed qemu qemu-tpm qemu-install qemu-installed profiles shell usb doctor clean help menu inspect image gate full boot-full test-image test-rows twice boot-image copyleft-sources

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
	@echo "Next: make release (with your keys), then make run."

# Every check, then what each proved: passed or failed, tests run, the bill of
# materials. The record goes to receipts/check-<system>.json.
## Test [test check]: every proof crate and static check, with the record in receipts/
test check:
	@$(if $(filter check,$@),$(SAY_WORD); )$(NEED) check && $(NIX) run .#check-report$(if $(JOBS), -- --jobs $(JOBS))

## Build [release seal]: enroll, sign and pack the build into a bootable image, with the release keys
release seal:
	@$(if $(filter seal,$@),$(SAY_WORD); )$(NEED) seal
	$(NIX) run .#seal -- $(if $(PROFILE),--profile $(PROFILE)) $(SEAL_ARGS)

# Every boot attaches a software TPM, so the loader measures what it starts.
## Boot: the sealed image under QEMU with a software TPM (SMP=, IOMMU=intel|amd, GPU=gop|bga)
boot:
	@$(SAY_WORD); $(BOOT_HW_CHECK); $(if $(findstring --image,$(QEMU_ARGS)),,$(NEED) boot && )$(NIX) run .#qemu -- $(if $(PROFILE),--profile $(PROFILE)) $(BOOT_TPM) $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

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

# Plain make: the menu where a person can answer it, else the words alone.
.nonos-start:
	@if [ -t 0 ] && [ -t 1 ]; then $(MAKE) --no-print-directory menu; else $(WORDS) help; fi

## Tools: the words of make; make help all lists every target, in groups
help:
	@$(WORDS) help $(filter all,$(MAKECMDGOALS))

## Tools: with make help, every target in its group
all:
	@$(if $(filter help,$(MAKECMDGOALS)),:,$(WORDS) typo all)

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
