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
	$(NIX) develop --command python3 tools/nonos-dev-image $(if $(PROFILE),--profile $(PROFILE)) $(DEV_DESKTOP) $(DEV_OPTINS)

## Boot: the development image under QEMU
dev-boot:
	@$(BOOT_HW_CHECK); $(NIX) run .#qemu -- --image target/dev/tree/target/release/$(DEV_ATTR)/nonos.img --tpm $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

# The full system: every capsule and driver of the standard profile, in its
# development twin (tools/nix/config.nix), sealed with throwaway keys like
# dev-image. The opt-ins of .nonos-config stay out: the standard kernel
# carries nonos-production, which refuses them.
FULL_IMAGE = target/dev/tree/target/release/standard-dev/nonos.img
## Build: the full system, the development twin of the standard profile with every driver, sealed with throwaway keys
full:
	@$(NEED) full && $(NIX) develop --command python3 tools/nonos-dev-image --profile standard

## Boot: the full image make full sealed, under QEMU with a software TPM (SMP=, IOMMU=, GPU=)
boot-full:
	@$(BOOT_HW_CHECK); $(NEED) boot-full && $(NIX) run .#qemu -- --image $(FULL_IMAGE) --tpm $(BOOT_DISK) $(strip $(BOOT_HW)) $(QEMU_ARGS)

# The self-test: the development image of the selftest profile and the attest
# and Linux guest lanes of make, each boot bounded, then the checker of the
# attack suite over all three logs. SELFTEST_ARGS=--dry-run prints what it would run.
## Test: the capsule, attest and linux attack boots, and the verdict on every attempt
selftest:
	$(NIX) develop --command python3 tools/nonos-selftest $(SELFTEST_ARGS)

# One lane of the self-test, judged for its own attacks alone, so each runs
# in a runner slot of its own; the three pass on one commit for the whole.
# Run each from a checkout of its own: the lanes share the copy under
# target/dev, and two at once in one checkout would rebuild it under each other.
SELFTEST_LANES = selftest-capsule selftest-attest selftest-linux
.PHONY: $(SELFTEST_LANES)
## Test [selftest-capsule selftest-attest selftest-linux]: one lane of the self-test alone
$(SELFTEST_LANES):
	$(NIX) develop --command python3 tools/nonos-selftest --only $(@:selftest-%=%) $(SELFTEST_ARGS)
