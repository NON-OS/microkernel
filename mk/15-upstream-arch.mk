# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The directory suffix of an upstream tool: every build tree has one per
# architecture, so a tool made for one is never taken as up to date for
# another. x86_64 keeps the path it always had.
NONOS_UPSTREAM_ARCH   := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
NONOS_UPSTREAM_SUFFIX := $(if $(filter x86_64,$(NONOS_UPSTREAM_ARCH)),,-$(NONOS_UPSTREAM_ARCH))
