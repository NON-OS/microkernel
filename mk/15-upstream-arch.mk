# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The directory suffix of an upstream tool: every build tree has one per
# architecture, so a tool made for one is never taken as up to date for
# another. x86_64 keeps the path it always had.
NONOS_UPSTREAM_ARCH   := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
NONOS_UPSTREAM_SUFFIX := $(if $(filter x86_64,$(NONOS_UPSTREAM_ARCH)),,-$(NONOS_UPSTREAM_ARCH))

# Off x86_64 a tool is linked without symbols or debug data, which the flake
# strips and make did not: the kernel carries these bytes and measures them.
NONOS_UPSTREAM_STRIP := $(if $(NONOS_UPSTREAM_SUFFIX),CARGO_PROFILE_RELEASE_STRIP=true)

# The command-line tools the arm desktop carries, and the kernel features
# that name them. install-cli is in the desktop base. Tokei, dotenv-linter and
# grex are left to name: the image runs from memory, and they double its growth.
ARM_TOOL_SLUGS    ?= ripgrep sd csview huniq jsonxf pastel
_arm_tool_comma   := ,
ARM_TOOL_FEATURES := $(subst $() $(),,$(foreach s,$(ARM_TOOL_SLUGS),$(_arm_tool_comma)nonos-capsule-$(s)))
