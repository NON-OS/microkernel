# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Each tool of ARM_CAPSULES by its binary name, in the one folder the arm
# kernel embeds tools from (src/userspace/tool_capsules/embed_macro.rs).
ARM_TOOLS_DIR := $(TARGET_DIR)/$(NONOS_USER_TARGET)/embedded-tools
ARM_TOOL_BINS = $(foreach s,$(ARM_CAPSULES),$(if $(filter systems.nonos.tool.%,$($(s)_NAMESPACE)),$($(s)_BIN)))
.PHONY: nonos-mk-arm-tools
nonos-mk-arm-tools: $(ARM_CAPSULE_ARTIFACTS)
	@rm -rf $(ARM_TOOLS_DIR) && mkdir -p $(ARM_TOOLS_DIR)
	@$(foreach b,$(ARM_TOOL_BINS),install -m 0644 $(b) $(ARM_TOOLS_DIR)/$(notdir $(b)) &&) true

# Capsules the arm desktop carries as well, none by default, each under its own
# feature: make nonos-mk-arm-gui ARM_DEV_SLUGS="city tide".
ARM_DEV_SLUGS ?=
ARM_DEV_FEATURES = $(subst $() $(),,$(foreach s,$(ARM_DEV_SLUGS),$(_boot_comma)$(or $($(s)_FEATURE),$(error ARM_DEV_SLUGS: no capsule $(s)))))
