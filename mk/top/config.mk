# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Choosing what a build carries: the full-screen menu over tools/nonos-config,
# which writes .nonos-config (read by mk/00-config.mk for the from-config lane).

## Configure: choose capsules, drivers and attestation on one full screen (PLAIN=1 for prompts); writes .nonos-config
menu:
	@if command -v python3 >/dev/null; then python3 tools/nonos-menu $(if $(PLAIN),--plain); \
	else $(NIX) develop --command python3 tools/nonos-menu $(if $(PLAIN),--plain); fi
