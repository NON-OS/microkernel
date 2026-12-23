# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The host make runs on, known before any target starts: one the flake builds
# for (`systems`, flake.nix) goes on, any other is told so in plain words. A
# shell under Rosetta says x86_64 on Apple silicon, so the CPU itself is asked.

HOST := $(shell s=`uname -s`; m=`uname -m`; \
	if [ "$$s-$$m" = Darwin-x86_64 ] && [ "`sysctl -n hw.optional.arm64 2>/dev/null`" = 1 ]; then m=arm64; fi; \
	echo "$$s-$$m")
HOSTS := Linux-x86_64 Linux-aarch64 Darwin-arm64
# The goals that build nothing, so any host may run them.
HOST_FREE := help menu doctor clean

ifeq ($(filter $(HOST),$(HOSTS)),)
ifneq ($(filter-out $(HOST_FREE),$(or $(MAKECMDGOALS),$(.DEFAULT_GOAL))),)
ifeq ($(HOST),Darwin-x86_64)
$(error NONOS does not build on an Intel Mac, because nixpkgs no longer builds for one. Use a Mac with Apple silicon, a Linux machine, or Windows with WSL2)
endif
ifneq ($(filter MINGW% MSYS% CYGWIN%,$(HOST)),)
$(error NONOS builds on Windows inside WSL2, not in this shell. Open a WSL2 distribution and run make there)
endif
$(error NONOS does not build on $(HOST). It builds on Linux (x86_64, aarch64), macOS on Apple silicon, and Windows with WSL2)
endif
endif

# The Python that runs a tool of the tree before any flake shell is entered:
# the python3 of the machine, or that of the flake when it is missing or old.
HOST_PY = NIX='$(NIX)' sh tools/nonos-python
