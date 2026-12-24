# QEMU and its firmware, and the prerequisites every build shares: the pinned
# toolchain, the signing keys, and the transparent-STARK enrollment tools.

.PHONY: nonos-mk nonos-mk-check-deps nonos-mk-ensure-signing-key nonos-mk-toolchain

# QEMU and its UEFI firmware. The firmware is QEMU's own build of edk2, which
# the flake's shell names in OVMF and OVMF_VARS (tools/nix/shell.nix), so no
# lane searches the host for one.
QEMU := qemu-system-x86_64
OVMF ?=
OVMF_VARS ?=
# The aarch64 build of the same edk2, for the arm64 boot lanes.
AAVMF ?=
AAVMF_VARS ?=

QEMU_MEM := 2G
QEMU_CPU := max
# The accelerator follows the host, by the rule scripts/bootmatrix/qemu.py
# already uses: KVM when /dev/kvm opens read-write, hvf on an Intel Mac, TCG
# otherwise. An arm64 host gets TCG, since neither its KVM nor its hvf runs an
# x86_64 guest. TCG emulates the processor, so `-cpu host` names nothing there
# and it gets `max`, which carries RDRAND. Set QEMU_ACCEL to override.
ifeq ($(shell [ $(UNAME_M) = x86_64 ] && [ -r /dev/kvm ] && [ -w /dev/kvm ] && echo y),y)
    QEMU_ACCEL_AUTO := kvm
else ifeq ($(UNAME_S)-$(UNAME_M),Darwin-x86_64)
    QEMU_ACCEL_AUTO := hvf
else
    QEMU_ACCEL_AUTO := tcg
endif
QEMU_ACCEL ?= $(QEMU_ACCEL_AUTO)
ifeq ($(QEMU_ACCEL),tcg)
    QEMU_ACCEL_ARGS := -accel tcg -cpu $(QEMU_CPU)
else
    QEMU_ACCEL_ARGS := -accel $(QEMU_ACCEL) -cpu host,+rdrand,+rdseed
endif
QEMU_SMP ?= 4
QEMU_HOST_SSH_PORT ?= 2222
QEMU_HOST_HTTP_PORT ?= 8080
QEMU_NET_MODE ?= nat
# Every networked run is captured, so what a boot sent is on disk rather than
# inferred from the code: the guest's egress here, and what it was sent beside
# it as -in.pcap; tools/nonos-pcap-egress judges them. Set it empty to run
# without one.
QEMU_NET_CAPTURE ?= $(TARGET_DIR)/qemu-net.pcap
QEMU_SERIAL_LOG ?= $(TARGET_DIR)/qemu-serial.log
QEMU_SMP_SERIAL_LOG ?= $(TARGET_DIR)/qemu-smp-serial.log
QEMU_IOMMU_SERIAL_LOG ?= $(TARGET_DIR)/qemu-iommu-serial.log
# Options for the intel-iommu device the IOMMU lane adds; a knob like the
# others so the lane can be driven from the command line.
QEMU_IOMMU_OPTS ?= intremap=on,caching-mode=on
# A virtio device uses the vIOMMU only with iommu_platform=on, and only then is
# VIRTIO_F_ACCESS_PLATFORM offered. Without it the device addresses memory
# physically and the lane tests nothing about it. disable-legacy=on because a
# legacy driver cannot take bit 33: it fails to bind instead of bypassing.
QEMU_IOMMU_VIRTIO ?= iommu_platform=on,disable-legacy=on
_iv := $(_boot_comma)$(QEMU_IOMMU_VIRTIO)$(_boot_comma)
iommu_virtio = $(foreach d,virtio-blk-pci virtio-net-pci virtio-rng-pci virtio-vga virtio-vga-gl,\
	$(eval _iommu_args := $(patsubst $(d),$(d)$(_boot_comma)$(QEMU_IOMMU_VIRTIO),\
	$(subst $(d)$(_boot_comma),$(d)$(_iv),$(_iommu_args)))))$(_iommu_args)
iommu_virtio_args = $(eval _iommu_args := $(1))$(call iommu_virtio)
# QEMU_IOMMU=intel boots a serial lane behind an intel-iommu with interrupt
# remapping, the machine of the IOMMU lane and of `--lane iommu=intel`: the
# interrupt controller split, the unit first, and every virtio device sending
# its DMA through it. A kernel that requires a unit confining DMA stops at once
# on a machine without one. Empty, the machine has none.
QEMU_IOMMU ?=
ifeq ($(QEMU_IOMMU),intel)
QEMU_MACHINE_ARGS = -machine q35,kernel-irqchip=split -device intel-iommu,$(QEMU_IOMMU_OPTS)
qemu_devices = $(call iommu_virtio_args,$(1))
else ifeq ($(QEMU_IOMMU),)
QEMU_MACHINE_ARGS = -machine q35
qemu_devices = $(1)
else
$(error QEMU_IOMMU=$(QEMU_IOMMU): intel, or empty for no IOMMU)
endif
QEMU_BLK_IMG := $(TARGET_DIR)/qemu-virtio-blk.img
QEMU_OVMF_VARS_RW := $(TARGET_DIR)/qemu-OVMF_VARS.fd
QEMU_BLK := -drive "file=$(QEMU_BLK_IMG),if=none,id=vd0,format=raw" -device virtio-blk-pci,drive=vd0
# Control socket for screendumps and input injection against a live desktop.
QEMU_QMP_SOCK := $(TARGET_DIR)/qemu-run.qmp
QEMU_QMP := -qmp unix:$(QEMU_QMP_SOCK),server,nowait
# These feed xres=/yres= on the GPU device line. The bootloader keeps the
# mode the firmware set, or the EDID native one, as on hardware; only an
# 800x600-class firmware default gives way to the largest offered mode, so
# OVMF's splash may come up smaller than xres/yres. NONOS_GOP_PREF pins one.
#
# The desktop resolution is a separate decision: it comes from the virtio-gpu
# GET_DISPLAY_INFO reply, not from GOP. Under -display cocoa the UI overrides
# xres/yres with its own window geometry, fitted to the host screen in logical
# POINTS -- on a 1440x900-point Retina panel every 16:9 request comes back as
# 1280x720, whether 2560x1440 or 5120x2880 was asked for. No xres/yres value
# escapes that cap. For a full-resolution desktop, serve the framebuffer over
# VNC: with no client attached at boot nothing overrides xres/yres, and the
# guest reads GET_DISPLAY_INFO once at driver init, so attaching a viewer
# afterwards cannot shrink it.
#   make QEMU_XRES=2560 QEMU_YRES=1440 \
#        QEMU_DISPLAY=vnc=127.0.0.1:1 nonos-mk-run
#   open vnc://127.0.0.1:5901
# Screendumps over QMP ($(QEMU_QMP_SOCK)) work on either display.
# The default stays 1080p because fill cost scales with pixel count on 1 vCPU.
QEMU_XRES ?= 1920
QEMU_YRES ?= 1080
# QEMU_GL=1 swaps the display device for virtio-vga-gl (modern transport,
# virglrenderer backend) so the guest can negotiate the 3D command set; the
# cocoa display then needs a GL context. Default stays the plain 2D device.
# cocoa exists only on macOS; elsewhere the window is gtk.
ifeq ($(UNAME_S),Darwin)
QEMU_UI := cocoa
else
QEMU_UI := gtk
endif
ifeq ($(QEMU_GL),1)
QEMU_GPU := -device virtio-vga-gl,xres=$(QEMU_XRES),yres=$(QEMU_YRES)
QEMU_DISPLAY ?= $(QEMU_UI),gl=es,zoom-to-fit=on
else
QEMU_GPU := -device virtio-vga,vectors=0,edid=on,xres=$(QEMU_XRES),yres=$(QEMU_YRES)
QEMU_DISPLAY ?= $(QEMU_UI),zoom-to-fit=on
endif
# Keyboard/mouse via the q35 i8042 (PS/2). USB HID interrupt-IN transfers
# are not serviced under macOS hvf, so usb-kbd/usb-mouse never deliver input
# there; the xHCI controller stays for the USB stack/storage paths.
QEMU_USB := -device qemu-xhci,id=xhci
QEMU_RNG := -device virtio-rng-pci
ifeq ($(UNAME_S),Darwin)
QEMU_AUDIODEV ?= coreaudio
else
QEMU_AUDIODEV ?= none
endif
QEMU_AUDIO := -audiodev $(QEMU_AUDIODEV),id=snd0 -device intel-hda -device hda-duplex,audiodev=snd0

# Software TPM 2.0 for measured boot. The guest reaches it by direct MMIO at
# 0xFED40000 (tpm-crb), so no TCG2 firmware is needed; swtpm backs it over a
# unix socket.
SWTPM ?= swtpm
SWTPM_STATE ?= $(abspath $(TARGET_DIR))/swtpm
SWTPM_SOCK ?= $(SWTPM_STATE)/swtpm-sock
# Provisioning tool. A TPM with no endorsement key answers TPM_RC_HANDLE to
# every EK read, so without this the boot chain exercises measurement but never
# the hardware identity it is supposed to bind to. Real parts ship with an EK
# already in them; an emulated one has to be given one.
SWTPM_SETUP ?= swtpm_setup
QEMU_TPM := -chardev socket,id=chrtpm,path=$(SWTPM_SOCK) -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-crb,tpmdev=tpm0

ifeq ($(QEMU_NET_MODE),off)
    # No NIC at all: without it q35 adds its default e1000e.
    QEMU_NET := -nic none
    QEMU_NET_DESC := disabled
else ifeq ($(QEMU_NET_MODE),nat)
    QEMU_NET := -device virtio-net-pci,netdev=net0 -netdev user,id=net0
    QEMU_NET_DESC := nat outbound virtio-net
    ifneq ($(QEMU_NET_CAPTURE),)
        QEMU_NET += -object filter-dump,id=net0dump,netdev=net0,queue=rx,file=$(QEMU_NET_CAPTURE)
        QEMU_NET += -object filter-dump,id=net0in,netdev=net0,queue=tx,file=$(QEMU_NET_CAPTURE:.pcap=-in.pcap)
        QEMU_NET_DESC := $(QEMU_NET_DESC) capture=$(QEMU_NET_CAPTURE)
    endif
else ifeq ($(QEMU_NET_MODE),isolated)
    # The nat card and DHCP with nothing past the host (restrict=on), as
    # nonos-qemu --net isolated: for a boot judged on this machine alone.
    QEMU_NET := -device virtio-net-pci,netdev=net0 -netdev user,id=net0,restrict=on
    QEMU_NET_DESC := isolated virtio-net
else ifeq ($(QEMU_NET_MODE),hostfwd)
    QEMU_NET := -device virtio-net-pci,netdev=net0 -netdev user,id=net0,hostfwd=tcp::$(QEMU_HOST_SSH_PORT)-:22,hostfwd=tcp::$(QEMU_HOST_HTTP_PORT)-:80
    QEMU_NET_DESC := hostfwd ssh=$(QEMU_HOST_SSH_PORT) http=$(QEMU_HOST_HTTP_PORT)
    ifneq ($(QEMU_NET_CAPTURE),)
        QEMU_NET += -object filter-dump,id=net0dump,netdev=net0,queue=rx,file=$(QEMU_NET_CAPTURE)
        QEMU_NET += -object filter-dump,id=net0in,netdev=net0,queue=tx,file=$(QEMU_NET_CAPTURE:.pcap=-in.pcap)
        QEMU_NET_DESC := $(QEMU_NET_DESC) capture=$(QEMU_NET_CAPTURE)
    endif
else
    $(error Unsupported QEMU_NET_MODE=$(QEMU_NET_MODE). Use off, nat, isolated, or hostfwd)
endif

VERSION ?= $(shell git describe --tags --always --dirty 2>/dev/null || echo "dev")

# nonos-mk: build the microkernel-capsules runtime baseline.

nonos-mk: nonos-mk-capsules
	@echo
	@echo "Built microkernel-capsules ($(VERSION))."
	@echo "  make nonos-mk-esp           package the ESP for QEMU"
	@echo "  make nonos-mk-run           full OS under QEMU + OVMF + TPM + NAT"
	@echo "  make nonos-mk-verify        static gates + symbol scan"
	@echo "  make nonos-mk-test          verify + the boot harnesses"

# Toolchain + key bootstrap

nonos-mk-toolchain: $(TARGET_DIR)/.nonos-toolchain.stamp

nonos-mk-check-deps: $(TARGET_DIR)/.nonos-toolchain.stamp

$(SIGNING_KEY):
	@echo "Generating signing key (Ed25519 seed)..."
	@mkdir -p $(KEYS_DIR)
	@head -c 32 /dev/urandom > $@
	@echo "Wrote $@"

# Order-only on the tool: a rebuilt capsule-sign must never invalidate
# an existing keypair. A key regenerates when the key is missing, not
# when the binary that mints it is newer.
$(KERNEL_MLDSA65_KEY): | $(CAPSULE_SIGN_BIN)
	@echo "Generating kernel signing key (ML-DSA-65)..."
	@mkdir -p $(KEYS_DIR)
	@$(CAPSULE_SIGN_BIN) keygen --alg mldsa65 --out $(KERNEL_MLDSA65_PREFIX)

$(KERNEL_MLDSA65_PUB): $(KERNEL_MLDSA65_KEY)
	@test -f $@

nonos-mk-ensure-signing-key: $(SIGNING_KEY) $(KERNEL_MLDSA65_KEY) $(KERNEL_MLDSA65_PUB)
