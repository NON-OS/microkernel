# Booting under QEMU, the run lanes: GUI, headless and serial boots, the
# software TPM, the wizard, the serial log a harness reads, GDB and the
# tamper drills. The disk and its lanes are mk/40-boot-disk.mk.

# The kernel link and the ESP come last, in that order, because everything
# before them can refresh capsule ELFs and trailers the kernel embeds and an
# ESP packed earlier ships a kernel one generation behind the tree. They sit
# in the recipe rather than the prerequisite list: a prerequisite list states
# no order, it only states a set.
nonos-mk-run: nonos-mk-swtpm-start $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-zerostate)
	@echo "Booting NONOS in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  TPM: swtpm $(if $(QEMU_LANE_TPM),TIS,CRB)"
	@echo "  Quit: Ctrl+A then X"
	@rm -f "$(QEMU_QMP_SOCK)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_TPM) $(QEMU_AUDIO) \
		$(QEMU_LANE_ARGS) $(QEMU_QMP) \
		-serial mon:stdio -vga none -display $(QEMU_DISPLAY) -no-reboot

nonos-mk-run-net:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=hostfwd nonos-mk-run

nonos-mk-run-nat:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=nat nonos-mk-run

nonos-mk-swtpm-stop:
	@# Matched on this run's state directory. `pkill -f swtpm` ends every
	@# emulator on the machine, and the victim sees only its TPM disappear.
	@pkill -f "tpmstate dir=$(SWTPM_STATE)" 2>/dev/null || true

nonos-mk-swtpm-start: nonos-mk-swtpm-stop
	@command -v "$(SWTPM)" >/dev/null || { echo "swtpm not found: run make from the flake shell"; exit 1; }
	@rm -rf "$(SWTPM_STATE)"
	@mkdir -p "$(SWTPM_STATE)"
	@# Give the emulated part an endorsement key before the daemon takes the
	@# state directory. Without one every EK read answers TPM_RC_HANDLE, so the
	@# boot chain measures but never binds to a hardware identity, and the one
	@# path that matters most goes untested. Skipped rather than fatal when the
	@# tool is absent: measured boot still works, EK binding does not.
	@# --create-ek-cert is what makes swtpm_setup generate the key; the
	@# certificate it then tries to issue needs a local CA that a dev box has no
	@# reason to own, so that step is expected to fail and the key it already
	@# wrote is what matters. ReadPublic needs the key, not a certificate.
	@if command -v "$(SWTPM_SETUP)" >/dev/null; then \
		"$(SWTPM_SETUP)" --tpm2 --tpmstate "$(SWTPM_STATE)" \
			--create-ek-cert --overwrite --config /dev/null 2>&1 \
			| grep -q 'created RSA .* EK' \
			&& echo "  swtpm: endorsement key provisioned at 0x81010001" \
			|| echo "  swtpm: no endorsement key; EK binding will be skipped"; \
	else \
		echo "  swtpm_setup not found; EK binding will be skipped"; \
	fi
	@# swtpm_setup runs its own swtpm to author the state and normally tears it
	@# down, but the failing certificate step aborts it first and leaves that
	@# daemon holding the state lock. The real daemon below then cannot lock and
	@# the boot dies, so reap it by the pidfile only setup uses.
	@pkill -f 'swtpm_setup.pidfile' >/dev/null 2>&1 || true
	@while pgrep -f 'swtpm_setup.pidfile' >/dev/null 2>&1; do \
		sleep 0.1; \
	done
	@rm -f "$(SWTPM_STATE)/.lock"
	@$(SWTPM) socket --tpm2 --tpmstate dir="$(SWTPM_STATE)" --ctrl type=unixio,path="$(SWTPM_SOCK)" --flags startup-clear --daemon
	@while [ ! -S "$(SWTPM_SOCK)" ]; do sleep 0.1; done

nonos-mk-run-wizard: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_OVMF_VARS_RW)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "Booting NONOS (first-boot setup; skipped once a boot kept its answers)..."
	@echo "  Network: $(QEMU_NET_DESC); quit: Ctrl+A then X"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) \
		-serial mon:stdio -vga none -no-reboot

nonos-mk-terminal-only-run: $(QEMU_OVMF_VARS_RW)
	$(call nonos_kernel_and_esp,nonos-mk-terminal-only-prod)
	@echo "Booting NONOS terminal-only in QEMU..."
	@echo "  Quit: Ctrl+A then X"
	@$(QEMU) -m 1G -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,unit=0,readonly=on,file="$(OVMF)" \
		-drive if=pflash,format=raw,unit=1,file="$(QEMU_OVMF_VARS_RW)" \
		$(QEMU_GPU) $(QEMU_RNG) \
		-serial mon:stdio -no-reboot

nonos-mk-run-serial: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "Booting NONOS serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) $(QEMU_LANE_ARGS) \
		-serial mon:stdio -display none -no-reboot

nonos-mk-run-serial-net:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=hostfwd nonos-mk-run-serial

nonos-mk-run-serial-nat:
	@$(MAKE) --no-print-directory QEMU_NET_MODE=nat nonos-mk-run-serial

# What nonos-mk-run-serial-log boots, built and not booted: the selftest
# linux lane builds it first under its build bound (tools/nonos_selftest/
# linux_lane.py), so the bound of the boot is the boot alone.
nonos-mk-run-serial-log-image: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP) $(QEMU_LANE_IMAGES)
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)

nonos-mk-run-serial-log: nonos-mk-run-serial-log-image
	@$(MAKE) --no-print-directory nonos-mk-run-serial-log-boot

# The boot alone, of the image the target above builds: no prerequisite and
# no make, so a harness that built the image first bounds only the boot.
# Re-entering the image rule here once rebuilt the loader and repacked the ESP
# inside that bound (mk/20-build.mk nonos-mk-esp).
nonos-mk-run-serial-log-boot:
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting NONOS serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  Serial log: $(QEMU_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) $(QEMU_MACHINE_ARGS) \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(call qemu_devices,$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG)) $(QEMU_LANE_ARGS) \
		-serial "file:$(QEMU_SERIAL_LOG)" -display none -no-reboot

nonos-mk-run-input-probe-inject-serial-log: nonos-mk-input-probe-inject-esp $(QEMU_BLK_IMG) $(QEMU_OVMF_VARS_RW)
	@mkdir -p $(dir $(QEMU_SERIAL_LOG))
	@echo "Booting NONOS input-probe inject serial console in QEMU..."
	@echo "  Network: $(QEMU_NET_DESC)"
	@echo "  Serial log: $(QEMU_SERIAL_LOG)"
	@$(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(NONOS_INPUT_PROBE_INJECT_ESP)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_BLK) $(QEMU_GPU) $(QEMU_NET) $(QEMU_USB) $(QEMU_RNG) \
		-serial "file:$(QEMU_SERIAL_LOG)" -display none -no-reboot

nonos-mk-debug:
	$(call nonos_kernel_and_esp,nonos-mk-desktop-gui-prod)
	@echo "QEMU listening for GDB on :1234   (gdb -ex 'target remote :1234')"
	@$(QEMU) -m $(QEMU_MEM) -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_NET) $(QEMU_RNG) \
		-serial mon:stdio -vga std -s -S -no-reboot

.PHONY: nonos-mk-tamper nonos-mk-tamper-run nonos-mk-tamper-restore nonos-mk-tamper-status
nonos-mk-tamper:
	@nonos-utils/tamper_kernel.sh tamper $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-restore:
	@nonos-utils/tamper_kernel.sh restore $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-status:
	@nonos-utils/tamper_kernel.sh status $(ESP_DIR)/EFI/nonos/kernel.bin

nonos-mk-tamper-run:
	@echo "Booting current ESP as-is (no rebuild)..."
	@$(QEMU) -m $(QEMU_MEM) -cpu $(QEMU_CPU) -smp $(QEMU_SMP) -machine q35 \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(QEMU_NET) $(QEMU_RNG) \
		-serial mon:stdio -vga std -no-reboot
