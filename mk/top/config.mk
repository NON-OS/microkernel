# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Choosing what a build carries and building it: the full-screen menu over
# tools/nonos-config, which writes .nonos-config (read by mk/00-config.mk for
# the from-config lane), the image of that choice, and the release gate on a
# KVM host.

## Configure: choose capsules, drivers, attestation and the machine a boot starts (PLAIN=1 for prompts); writes .nonos-config
menu:
	@if command -v python3 >/dev/null; then python3 tools/nonos-menu $(if $(PLAIN),--plain); \
	else $(NIX) develop --command python3 tools/nonos-menu $(if $(PLAIN),--plain); fi

# The device make gate needs and the gate it runs; tests point these, and
# NONOS_CONFIG_FILE (the Makefile's), elsewhere to see each target refuse
# or hand over without a build, a boot or a gate.
KVM_DEV ?= /dev/kvm
GATE ?= tools/kvm-host/gate.sh
# What a target lacks, named before it starts (tools/nonos_need); without
# python3 on the host there is nothing to ask, and the flake shell has it.
# make passes NONOS_CONFIG_FILE and KVM_DEV given on its command line on to it.
NEED ?= $(if $(shell command -v python3 2>/dev/null),python3 tools/nonos-need,true)

# Each recipe is one shell line, so a refusal cannot fall through to the work.
## Build: the image .nonos-config describes (make menu writes it), signed with the local development key
image:
	@$(NEED) image && $(MAKE) --no-print-directory nonos-mk-from-config

## Test: the release gate of one commit (COMMIT=..., default HEAD) on a KVM host, by tools/kvm-host/gate.sh
gate:
	@$(NEED) gate && $(GATE) $(or $(COMMIT),$$(git rev-parse HEAD))
