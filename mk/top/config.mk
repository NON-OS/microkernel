# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Choosing what a build carries and building it: the full-screen menu, which
# writes .nonos-config as tools/nonos-config does (read by mk/00-config.mk for
# the from-config lane) and starts the targets of these files, the image of that
# choice, and the release gate on a KVM host.

## Configure: one screen to choose what an image carries, build it, boot it, test it and write a USB stick (PLAIN=1 for prompts)
menu:
	@$(HOST_PY) tools/nonos-menu $(if $(PLAIN),--plain)

# The code of one built program, as the listing page of make menu shows it
# (tools/nonos_scope), read with the llvm-objdump of the pinned toolchain.
SCOPE ?= cd tools && NIX='$(NIX)' sh nonos-python -m nonos_scope

## Tools: the code of one built program, its functions and each kernel call with the right it needs (PROGRAM=name)
inspect:
	@if [ -z '$(PROGRAM)' ]; then echo "make inspect: name the program, as PROGRAM=terminal; make menu shows them all" >&2; exit 2; fi
	@$(NEED) inspect
	@$(SCOPE) listing '$(PROGRAM)'

# The device make gate needs and the gate it runs; tests point these, and
# NONOS_CONFIG_FILE (the Makefile's), elsewhere to see each target refuse
# or hand over without a build, a boot or a gate.
KVM_DEV ?= /dev/kvm
GATE ?= tools/kvm-host/gate.sh
# What a target lacks, named before it starts (tools/nonos_need). make passes
# NONOS_CONFIG_FILE and KVM_DEV given on its command line on to it.
NEED ?= $(HOST_PY) tools/nonos-need
# The file read strictly: a setting it does not have, a component the tree does
# not have or a feature list behind its components stops the build here.
CONFIG_TOOL ?= $(HOST_PY) tools/nonos-config
# The kernel's own refusals of the chosen features, said before the build, and
# the proof after it that the packed kernel is the one asked for (tools/nonos_own_image).
OWN ?= NONOS_SMP=$(NONOS_SMP) $(HOST_PY) tools/nonos-own-image


# What make image builds is said first, with why (tools/nonos_make_words/choose.py):
# FOR=everything is make full, any other choice is built from its file below.
# A choice of another file is built by make image of that file; a refusal
# cannot fall through to the work, which is one shell line.
## Build: THE image: FOR= desktop, laptop, server, airgap, small or everything, a profile or a saved choice; without FOR the saved choice make menu wrote, and without one the desktop; refused first if the kernel cannot build it, signed with development keys of this checkout and proved
image:
	@plan=$$(FOR=$(call QUOTED,$(FOR)) NONOS_SAVED=$(call QUOTED,$(NONOS_CONFIG_FILE)) $(WORDS) choose) || exit 2; \
	[ "$$plan" != full ] || exec $(MAKE) --no-print-directory full NONOS_WORD=image; \
	[ "$$plan" = $(call QUOTED,$(NONOS_CONFIG_FILE)) ] || { NONOS_CONFIG_FILE="$$plan" $(NEED) image && \
	exec $(MAKE) --no-print-directory image NONOS_CONFIG_FILE="$$plan" FOR= NONOS_CHOSEN=1; exit 2; }; \
	mkdir -p target && exec 9>target/make-image.lock && $(STEPS) image --key $(call QUOTED,$(NONOS_CONFIG_FILE)) \
	$(call STEP,checks what this machine has,$(NEED) image --lock 9,make doctor) \
	$(call STEP,reads the choice,$(CONFIG_TOOL) --check $(NONOS_CONFIG_FILE),make menu) \
	$(call STEP,asks the kernel whether it can build that,$(OWN) check --config $(NONOS_CONFIG_FILE),make menu) \
	$(call STEP,builds and signs the capsules and the kernel,$(MAKE) --no-print-directory nonos-mk-own-image 9>&-,make doctor) \
	$(call STEP,proves the packed kernel is the one asked for,$(OWN) prove --config $(NONOS_CONFIG_FILE),make image) \
	&& $(WORDS) record image && $(WORDS) table image

# The newest image, whichever command built it, started by the target that
# boots its kind, with the line that says which image it is.
## Boot: the newest image, whichever command built it (FOR= image, full, dev or release, HEADLESS=1, INSTALL=1 beside an empty disk, INSTALLED=1 the disk it wrote); it says which image, its age, its commit and its keys
run:
	@plan=$$(FOR=$(call QUOTED,$(FOR)) HEADLESS=$(call QUOTED,$(HEADLESS)) INSTALL=$(call QUOTED,$(INSTALL)) \
	INSTALLED=$(call QUOTED,$(INSTALLED)) QEMU_ARGS=$(call QUOTED,$(QEMU_ARGS)) $(WORDS) run) || exit 2; \
	eval "$(MAKE) --no-print-directory NONOS_WORD=run $$plan"

## Tools: what is built here, from which commit, for what, how big, signed by which keys, whether it is up to date, and the next step
status:
	@$(WORDS) status

# HEADLESS=1 boots with no window until the kernel names its features (or
# TIMEOUT= seconds), then holds the serial log to the choice (started.py).
## Boot: the image make image built, in a window or HEADLESS=1 with its serial log held to the choice, on the machine .nonos-config names (SMP=, IOMMU=, GPU=, MEM=, TPM=, NET=, DATA=)
boot-image:
	@$(SAY_WORD); $(BOOT_HW_CHECK); $(NEED) boot-image && $(if $(wildcard $(NONOS_CONFIG_FILE)),$(CONFIG_TOOL) --check $(NONOS_CONFIG_FILE) && )$(MAKE) --no-print-directory nonos-mk-run-own-image $(if $(HEADLESS),QEMU_ARGS="--timeout $(or $(TIMEOUT),600) --expect '\[IMAGE\] features' $(QEMU_ARGS)" && $(OWN) started --config $(NONOS_CONFIG_FILE) --log $(QEMU_SERIAL_LOG),WINDOW=1)

## Test: the release gate of one commit (COMMIT=..., default HEAD) on a KVM host, by tools/kvm-host/gate.sh
gate:
	@$(NEED) gate && $(GATE) $(or $(COMMIT),$$(git rev-parse HEAD))
