# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Choosing what a build carries and building it: the full-screen menu, which
# writes .nonos-config as tools/nonos-config does (read by mk/00-config.mk for
# the from-config lane) and starts the targets of these files, the image of that
# choice, and the release gate on a KVM host.

## Configure: one screen to choose what an image carries, build it, boot it, test it and write a USB stick (PLAIN=1 for prompts)
menu:
	@$(HOST_PY) tools/nonos-menu $(if $(PLAIN),--plain)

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

# Each recipe is one shell line, so a refusal cannot fall through to the work.
## Build: the image .nonos-config describes (make menu writes it), refused first if the kernel cannot build it, signed with development keys of this checkout and proved
image:
	@mkdir -p target && exec 9>target/make-image.lock && $(NEED) image --lock 9 && $(CONFIG_TOOL) --check $(NONOS_CONFIG_FILE) && $(OWN) check --config $(NONOS_CONFIG_FILE) && $(MAKE) --no-print-directory nonos-mk-own-image 9>&- && $(OWN) prove --config $(NONOS_CONFIG_FILE)

# HEADLESS=1 boots with no window until the kernel names its features (or
# TIMEOUT= seconds), then holds the serial log to the choice (started.py).
## Boot: the image make image built, in a window or HEADLESS=1 with its serial log held to the choice, on the machine .nonos-config names (SMP=, IOMMU=, GPU=, MEM=, TPM=, NET=, DATA=)
boot-image:
	@$(BOOT_HW_CHECK); $(NEED) boot-image && $(if $(wildcard $(NONOS_CONFIG_FILE)),$(CONFIG_TOOL) --check $(NONOS_CONFIG_FILE) && )$(MAKE) --no-print-directory nonos-mk-run-own-image $(if $(HEADLESS),QEMU_ARGS="--timeout $(or $(TIMEOUT),600) --expect '\[IMAGE\] features' $(QEMU_ARGS)" && $(OWN) started --config $(NONOS_CONFIG_FILE) --log $(QEMU_SERIAL_LOG),WINDOW=1)

## Test: the release gate of one commit (COMMIT=..., default HEAD) on a KVM host, by tools/kvm-host/gate.sh
gate:
	@$(NEED) gate && $(GATE) $(or $(COMMIT),$$(git rev-parse HEAD))
