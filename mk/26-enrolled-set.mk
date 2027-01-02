# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The binaries the policy root was enrolled over, in a file written only when
# the list changes. The dates of the binaries alone do not show that one built
# before joined the set: it is older than the root, so the root was kept and
# the kernel refused its trailer, made under another root.
ifneq ($(NONOS_TRUST_REUSE),1)
NONOS_ENROLLED_SET := $(TARGET_DIR)/.nonos-enrolled-set
$(ZK_CAPSULE_ROOT): $(NONOS_ENROLLED_SET)

.PHONY: nonos-mk-enrolled-set-force
nonos-mk-enrolled-set-force:

$(NONOS_ENROLLED_SET): nonos-mk-enrolled-set-force
	@mkdir -p "$(@D)"
	@want='$(strip $(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_BIN)))'; \
		[ -f "$@" ] && [ "$$(cat "$@")" = "$$want" ] || printf '%s\n' "$$want" > "$@"
endif
