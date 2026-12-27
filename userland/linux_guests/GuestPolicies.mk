# Every test guest runs in the box a guest had before policies: every
# service, every call. What these guests test is the personality's own
# refusals, which hold under any box, and a narrower one would turn their
# expected answers into policy refusals. The list names each guest program
# by its store path and its ELF (file=); nonos_linux_policy's build binds it
# by BLAKE3 into the vendor table, beside policies.txt (build/table.rs).
# Only make sets the list: the guests exist only in the test images make
# builds, and the flake, whose capsules can ship, binds no test guest
# (tools/nix/capsules.nix says so where it builds them).

#
# Every service but FILES_USER: nothing serves the person's files yet, and
# nonos_linux_policy's build refuses any row that claims it (build/line.rs),
# so naming it stopped every guest image from building. check_guest_box.py
# holds the box to what the builder takes.
LINUX_GUEST_POLICIES := $(TARGET_DIR)/linux-guests/policies.txt
LINUX_GUEST_ALL := WAYLAND NET_ANON NET_LISTEN_LO FILES_HOME MODELS_RO EXEC JIT TTY
LINUX_GUEST_POLICY_BINS := $(foreach l,$(LINUX_GUEST_POLICY_LINES),$(lastword $(subst =, ,$(l))))
$(LINUX_GUEST_POLICIES): $(LINUX_GUEST_POLICY_BINS) $(LINUX_GUESTS_DIR)/GuestPolicies.mk
	@mkdir -p $(@D)
	@: > $@
	@$(foreach l,$(LINUX_GUEST_POLICY_LINES),printf '%s file=%s $(LINUX_GUEST_ALL)\n' \
		'$(firstword $(subst =, ,$(l)))' '$(abspath $(lastword $(subst =, ,$(l))))' >> $@;)
$(linux_BIN) $(linux_box_BIN): $(LINUX_GUEST_POLICIES)
$(linux_BIN) $(linux_box_BIN): export NONOS_LINUX_GUEST_POLICIES := $(abspath $(LINUX_GUEST_POLICIES))
