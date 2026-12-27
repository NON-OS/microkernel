# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The development image and its boot, and the self-test, read by the
# Makefile at the top of the tree whether or not the flake shell is entered.

# A development image: the twin of the profile, with path-only attestation,
# sealed with the throwaway keys of CI in a copy of the tree under target/dev,
# never beside the release keys. It boots in minutes and is never a release.
DEV_ATTR = $(if $(filter dev,$(PROFILE)),dev,$(if $(PROFILE),$(PROFILE),qemu)-dev)
# Without PROFILE it is the qemu desktop as 0.9.4 ships it, the City and the
# Tide engine in it (DEV_DESKTOP); BARE=1 builds the qemu twin alone.
DEV_DESKTOP = $(if $(PROFILE)$(BARE),,--tide --with-feature nonos-capsule-city)
# The development IOMMU opt-ins .nonos-config names (make menu), and only
# those two: a development image alone takes them, and the kernel refuses
# them beside nonos-production (src/memory/iommu/dev_unconfined.rs).
DEV_OPTINS = $(foreach f,$(filter nonos-dev-unconfined-dma nonos-dev-unremapped-interrupts,$(NONOS_DEV_FEATURES)),--with-feature $(f))
## Build: the development twin of a profile, sealed with throwaway keys in target/dev
dev-image:
	@$(STEPS) dev-image --key $(call QUOTED,$(PROFILE)) $(call STEP,checks what this machine has,$(NEED) dev-image,make doctor) \
	$(call STEP,builds and seals the development image,$(NIX) develop --command python3 tools/nonos-dev-image $(if $(PROFILE),--profile $(PROFILE)) $(DEV_DESKTOP) $(DEV_OPTINS),make doctor) \
	&& $(WORDS) record $(if $(filter standard-dev,$(DEV_ATTR)),full,dev $(patsubst %-dev,%,$(DEV_ATTR)))

## Boot: the development image under QEMU
dev-boot:
	@$(SAY_WORD); $(BOOT_HW_CHECK); $(NEED) dev-boot && $(NIX) run .#qemu -- --image target/dev/tree/target/release/$(DEV_ATTR)/nonos.img $(BOOT_TPM) $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

# The full system: the development twin of the standard profile with every
# app and service a person can use added (Tide, the City, the Linux box, the
# image viewer, the clock, drives, WebAssembly, the meter), the list the Everything goal
# of make menu chooses (tools/nonos_config/full.py), sealed with throwaway
# keys like dev-image. No test runner, and no driver held back: the build
# names each one it left out, and why. The opt-ins of .nonos-config stay out:
# the standard kernel carries nonos-production, which refuses them.
FULL_IMAGE = target/dev/tree/target/release/standard-dev/nonos.img
## Build: every app and service a person can use, on the development twin of the standard profile, sealed with throwaway keys
full:
	@$(SAY_WORD); $(STEPS) full $(call STEP,checks what this machine has,$(NEED) full,make doctor) \
	$(call STEP,builds and seals every app and service,$(NIX) develop --command python3 tools/nonos-full,make doctor) && $(WORDS) record full && $(WORDS) table full

## Boot: the image make full sealed, under QEMU with a software TPM (SMP=, IOMMU=, GPU=)
boot-full:
	@$(SAY_WORD); $(BOOT_HW_CHECK); $(NEED) boot-full && $(NIX) run .#qemu -- --image $(FULL_IMAGE) $(BOOT_TPM) $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

# The shared test image: the standard profile's twin with Tide, the image
# viewer, every runtime runner a row names and the packages drive, stamped by
# sha256 (tools/nonos_test_image). It is written where make full writes, and
# the rows run only on the image the stamp names.
ROWS_OUT ?= target/rows
ROWS ?= $(NIX) develop --command python3 tools/nonos-drive-rows
## Build: the shared test image every row waiting for a boot runs on: the standard twin with Tide, the runtimes and a packages drive
test-image:
	@$(NEED) test-image && $(NIX) develop --command python3 tools/nonos-test-image

## Test: every row waiting for a boot, walked on the test image in the fewest boots, one result per row (ROWS_OUT=)
test-rows:
	@$(NEED) test-rows && $(ROWS) --out "$(ROWS_OUT)"

# Two builds of one source: the development image sealed, every derivation
# of it this machine built made again by Nix from the same inputs, the image
# sealed again, and the two images compared byte for byte; each output, file
# or region that differs is named (tools/nonos-image-twice).
## Test: the same source gives the same image bytes: two builds of the image and of every derivation in it, compared (PROFILE=)
twice:
	@$(NEED) twice && $(NIX) develop --command python3 tools/nonos-image-twice $(if $(PROFILE),--profile $(PROFILE))

# The self-test: the development image of the selftest profile and the attest
# and Linux guest lanes of make, each boot bounded, then the checker of the
# attack suite over all three logs. SELFTEST_ARGS=--dry-run prints what it would run.
## Test: the capsule, attest and linux attack boots, and the verdict on every attempt
selftest:
	@$(if $(findstring --dry-run,$(SELFTEST_ARGS)),,$(NEED) selftest)
	$(NIX) develop --command python3 tools/nonos-selftest $(SELFTEST_ARGS)

# One lane of the self-test, judged for its own attacks alone, so each runs
# in a runner slot of its own; the three pass on one commit for the whole.
# Run each from a checkout of its own: the lanes share the copy under
# target/dev, and two at once in one checkout would rebuild it under each other.
SELFTEST_LANES = selftest-capsule selftest-attest selftest-linux
.PHONY: $(SELFTEST_LANES)
## Test [selftest-capsule selftest-attest selftest-linux]: one lane of the self-test alone
$(SELFTEST_LANES):
	@$(if $(findstring --dry-run,$(SELFTEST_ARGS)),,$(NEED) selftest)
	$(NIX) develop --command python3 tools/nonos-selftest --only $(@:selftest-%=%) $(SELFTEST_ARGS)
