# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Choosing what a build carries and building it: the full-screen menu over
# tools/nonos-config, which writes .nonos-config (read by mk/00-config.mk for
# the from-config lane), the image of that choice, and the release gate on a
# KVM host.

## Configure: choose capsules, drivers and attestation on one full screen (PLAIN=1 for prompts); writes .nonos-config
menu:
	@if command -v python3 >/dev/null; then python3 tools/nonos-menu $(if $(PLAIN),--plain); \
	else $(NIX) develop --command python3 tools/nonos-menu $(if $(PLAIN),--plain); fi

# The configuration make image builds, the device make gate needs, and the
# gate it runs; tests point these elsewhere to see each target refuse or hand
# over without a build, a boot or a gate.
NONOS_CONFIG_FILE ?= .nonos-config
KVM_DEV ?= /dev/kvm
GATE ?= tools/kvm-host/gate.sh

# Each recipe is one shell line, so a refusal cannot fall through to the work.
## Build: the image .nonos-config describes (make menu writes it), signed with the local development key
image:
	@if [ -f "$(NONOS_CONFIG_FILE)" ]; then $(MAKE) --no-print-directory nonos-mk-from-config; \
	else echo "make image: no $(NONOS_CONFIG_FILE); run make menu first"; exit 2; fi

## Test: the release gate of one commit (COMMIT=..., default HEAD) on a KVM host, by tools/kvm-host/gate.sh
gate:
	@if [ -r "$(KVM_DEV)" ] && [ -w "$(KVM_DEV)" ]; then $(GATE) $(or $(COMMIT),$$(git rev-parse HEAD)); \
	else echo "make gate: runs on a KVM host; $(KVM_DEV) is not readable and writable here"; exit 2; fi
