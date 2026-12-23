# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The choice make menu saved, read into make. choice.sh reads the file first,
# since an include runs what is in it. A file it refuses is never included: the
# targets that only look, and the menu that can write a new one, go on without
# it, and every other target stops.
NONOS_CONFIG_FILE ?= .nonos-config
ifndef NONOS_CHOICE_READ
NONOS_CHOICE_READ := 1
ifneq ($(wildcard $(NONOS_CONFIG_FILE)),)
NONOS_CHOICE_BAD := $(shell sh mk/top/choice.sh '$(subst ','\'',$(NONOS_CONFIG_FILE))')
ifeq ($(NONOS_CHOICE_BAD),)
include $(NONOS_CONFIG_FILE)
else ifneq ($(filter-out menu doctor help profiles clean,$(or $(MAKECMDGOALS),$(.DEFAULT_GOAL))),)
  $(error $(NONOS_CONFIG_FILE) is not read: $(NONOS_CHOICE_BAD). tools/nonos-config --check says more; make menu writes a new one)
endif
endif
endif
