# The booted spawn gate against broken capsules: a test profile, never a
# production build (lib.rs refuses it beside nonos-production). Every variant
# starts from an honest enrollment and is changed afterwards, and the enroll
# tool checks each one is refused before it writes it.

.PHONY: nonos-mk-attest-refusal-variants nonos-mk-attest-refusal-test nonos-mk-attest-refusal-image \
	nonos-mk-attest-refusal-run nonos-mk-attest-refusal-boot

ATTEST_REFUSAL_DIR := $(TARGET_DIR)/attest-refusal
ATTEST_REFUSAL_LOG := $(TARGET_DIR)/attest-refusal/serial.log
ATTEST_REFUSAL_CERT := $(ATTEST_REFUSAL_DIR)/extra_cap.nonos_id_cert.bin
ATTEST_REFUSAL_MANIFEST := $(ATTEST_REFUSAL_DIR)/extra_cap.manifest.bin
# proof_io enrolled with 0x18 (IPC, Memory); the probe identity grants one
# bit more, CoreExec, which the image ceiling holds, so the attestation gate
# is what refuses it (IO, the bit once used, the ceiling forbids, and the
# ceiling refused the spawn before the gate saw it).
ATTEST_REFUSAL_CAPS := 0x19
# The certificate of the probe covers what its manifest asks for, the optional
# Debug cap with the rest, so capsule-sign accepts the fixture and the kernel
# attestation check is the one that refuses the extra cap. A ceiling of the
# required caps alone was refused at signing ("caps exceed cert ceiling").
# It carries the IPC peer list of proof_io as the honest manifest does: without
# one it is schema v3, which the peer gate refuses (NoPeerList) before the
# attestation gate sees it, so the extra cap was never put to that gate.
# nonos-ci/attest_refusal_fixture_check.py holds both sides.
ATTEST_REFUSAL_CEILING = $(shell printf '0x%X' $$(( $(ATTEST_REFUSAL_CAPS) | $(proof-io_OPTIONAL_CAPS) )))

# One run writes all three, so they hang off one stamp the other rules can
# name.
ATTEST_REFUSAL_STAMP := $(ATTEST_REFUSAL_DIR)/.variants
$(ATTEST_REFUSAL_STAMP): $(proof-io_ATTESTATION) $(ZK_CAPSULE_ROOT) $(NONOS_STARK_ENROLL)
	@mkdir -p $(ATTEST_REFUSAL_DIR)
	@echo "Writing the refusal variants from proof_io's honest enrollment..."
	@$(NONOS_STARK_ENROLL) refusal-variants $(ZK_CAPSULE_ROOT) \
		$(proof-io_REQUIRED_CAPS):$(proof-io_BIN):$(proof-io_ATTESTATION) $(ATTEST_REFUSAL_DIR)
	@touch $@

$(ATTEST_REFUSAL_CERT): $(NONOS_TRUST_ANCHOR_POLICY_BIN) $(proof-io_KEY_ED_PUB) $(proof-io_KEY_MLDSA_PUB) \
		$(CAPSULE_SIGN_BIN) | nonos-mk-check-trust-keys nonos-mk-check-proof-io-keys
	@mkdir -p $(ATTEST_REFUSAL_DIR)
	@$(CAPSULE_SIGN_BIN) sign-id-cert --serial 9001 --nonos-id $(proof-io_NONOS_ID_HEX) \
		--ns-glob $(proof-io_NAMESPACE) --caps-ceiling $(ATTEST_REFUSAL_CEILING) \
		--epoch $(NONOS_TRUST_ANCHOR_EPOCH) \
		--valid-from-ms $(NONOS_CERT_VALID_FROM_MS) --valid-until-ms $(NONOS_CERT_VALID_UNTIL_MS) \
		--pub-key ed25519=$(proof-io_KEY_ED_PUB) --pub-key mldsa65=$(proof-io_KEY_MLDSA_PUB) \
		--ta-seed ed25519=$(NONOS_TA_ED25519_SEED) --ta-seed mldsa65=$(NONOS_TA_MLDSA65_SEED) \
		--metadata "attest refusal probe" --out $@

$(ATTEST_REFUSAL_MANIFEST): $(ATTEST_REFUSAL_CERT) $(proof-io_BIN) $(CAPSULE_SIGN_BIN)
	@$(CAPSULE_SIGN_BIN) sign-manifest --cert $(ATTEST_REFUSAL_CERT) \
		--namespace $(proof-io_NAMESPACE) --version $(proof-io_VERSION) \
		--target $(proof-io_TARGET) --elf $(proof-io_BIN) \
		--required-caps $(ATTEST_REFUSAL_CAPS) --optional-caps $(proof-io_OPTIONAL_CAPS) \
		--endpoint $(proof-io_SERVICE_ENDPOINT) --endpoint $(proof-io_REPLY_ENDPOINT) \
		$(proof-io_IPC_PEER_FLAGS) \
		--pub-seed ed25519=$(proof-io_KEY_ED_SEED) --pub-seed mldsa65=$(proof-io_KEY_MLDSA_SEED) \
		--out $@
	@# A manifest the signer refuses is removed, so the next make builds it
	@# again instead of taking it as done.
	@$(CAPSULE_SIGN_BIN) verify-manifest --manifest $@ --cert $(ATTEST_REFUSAL_CERT) \
		--policy $(NONOS_TRUST_ANCHOR_POLICY_BIN) >/dev/null || { rm -f $@; exit 1; }

nonos-mk-attest-refusal-variants: $(ATTEST_REFUSAL_STAMP) $(ATTEST_REFUSAL_MANIFEST)

nonos-mk-attest-refusal-test: $(proof-io_ARTIFACTS) nonos-mk-attest-refusal-variants \
		nonos-mk-check-deps nonos-mk-ensure-signing-key
	$(call nonos_kernel_build,nonos-attest-refusal-smoketest,nonos-attest-refusal-smoketest)

# Boot the probe kernel headless, then read the log: one admission and four
# refusals, each from the gate itself, or the run fails. The probe powers the
# machine off once its lines are written, so the run takes as long as the
# boot; the bound only ends a boot that hangs. 240 s once ended a boot under load
# before init reached the probe.
ATTEST_REFUSAL_BOUND ?= 1800
# The probe image alone: the kernel, the enrollment its variants are cut
# from and the ESP. The selftest builds it under its build bound before the
# the starts of the boot (tools/nonos_selftest/boots.py); the run below builds it too,
# a no-op then, so it still stands alone.
nonos-mk-attest-refusal-image: $(QEMU_BLK_IMG) $(QEMU_BLK_STORE_STAMP)
	$(call nonos_kernel_and_esp,nonos-mk-attest-refusal-test)

nonos-mk-attest-refusal-run: nonos-mk-attest-refusal-image
	@$(MAKE) --no-print-directory nonos-mk-attest-refusal-boot

# The boot and the read of its log alone: no prerequisite and no make, so the
# bound of the selftest is the boot, not a rebuild of the image it already built.
nonos-mk-attest-refusal-boot:
	@mkdir -p $(dir $(ATTEST_REFUSAL_LOG))
	@-timeout $(ATTEST_REFUSAL_BOUND) $(QEMU) -m $(QEMU_MEM) $(QEMU_ACCEL_ARGS) -smp $(QEMU_SMP) $(QEMU_MACHINE_ARGS) \
		-drive "format=raw,file=fat:rw:$(ESP_DIR)" \
		-drive if=pflash,format=raw,readonly=on,file="$(OVMF)" \
		$(call qemu_devices,$(QEMU_BLK) $(QEMU_RNG)) -serial "file:$(ATTEST_REFUSAL_LOG)" -display none -no-reboot
	@$(NONOS_PYTHON) nonos-ci/attest_refusal_check.py --log $(ATTEST_REFUSAL_LOG)
