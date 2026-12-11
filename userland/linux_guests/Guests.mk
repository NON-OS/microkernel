# Linux guests signed and enrolled like capsules, for test images.
#
# NONOS_LINUX_GUESTS=1 builds each guest, signs it through the capsule
# template and enrols it under the policy root, so the personality verifies it
# as it would any NØNOS-built Linux program; no check is weakened for a test.
# Scratch trust only: publisher keys are minted on first use. A guest holds no
# capabilities; its endpoints are declared, never registered.

ifneq ($(NONOS_DEV),1)
$(error NONOS_LINUX_GUESTS=1 mints scratch publisher keys and needs NONOS_DEV=1)
endif

LINUX_GUESTS_DIR := userland/linux_guests
# The guests are built for the architecture the image is: x86_64, or aarch64
# when the user target is aarch64-nonos-user. An aarch64 guest links with
# The lld of Rust, as no aarch64 C toolchain is needed for a static program.
LINUX_GUESTS_ARCH := $(if $(filter aarch64-%,$(NONOS_USER_TARGET)),aarch64,x86_64)
LINUX_GUESTS_TRIPLE := $(LINUX_GUESTS_ARCH)-unknown-linux-musl
LINUX_GUESTS_LINK := $(if $(filter aarch64,$(LINUX_GUESTS_ARCH)),-C linker=rust-lld -C linker-flavor=ld.lld,)
LINUX_GUESTS_OUT := $(LINUX_GUESTS_DIR)/target/$(LINUX_GUESTS_TRIPLE)/release
LINUX_GUESTS_SRCS := $(shell find $(LINUX_GUESTS_DIR)/src -name '*.rs') \
	$(LINUX_GUESTS_DIR)/Cargo.toml $(LINUX_GUESTS_DIR)/Cargo.lock

# Static and non-PIE, like the busybox the personality already runs.
$(LINUX_GUESTS_OUT)/%: $(LINUX_GUESTS_SRCS)
	@echo "Building Linux guest $*..."
	@cd $(LINUX_GUESTS_DIR) && RUSTUP_TOOLCHAIN=$(TOOLCHAIN) \
		RUSTFLAGS="-C target-feature=+crt-static -C relocation-model=static $(LINUX_GUESTS_LINK)" \
		cargo build --release --target $(LINUX_GUESTS_TRIPLE) --bin $*
# The scratch pairs live under target/, seed and public half together: never
# in .keys/, which holds the keys of the operator, nor beside the committed
# public keys, where an untracked .pub could be committed (B-03). Cleaning
# target/ drops both halves, so the next build mints a fresh pair.
LINUX_GUESTS_KEYS := $(TARGET_DIR)/linux-guest-keys
$(LINUX_GUESTS_KEYS)/guest_%_publisher_ed25519.pub \
$(LINUX_GUESTS_KEYS)/guest_%_publisher_mldsa65.pub: | $(CAPSULE_SIGN_BIN)
	@mkdir -p $(LINUX_GUESTS_KEYS)
	@for alg in ed25519 mldsa65; do \
		$(CAPSULE_SIGN_BIN) keygen --alg $$alg --out $(LINUX_GUESTS_KEYS)/guest_$*_publisher_$$alg && \
		chmod 600 $(LINUX_GUESTS_KEYS)/guest_$*_publisher_$$alg.seed; \
	done

# name, service port, reply port[, prebuilt ELF[, guest path]]. The enrolled
# copy is named guest_<name>, so its certificate and trailer cannot collide
# with those of a capsule. The guest path defaults to /bin/<name>.
# Every guest is built, signed and proven, but the store the vfs loads holds
# at most 16 MiB, which the whole set outgrows. LINUX_GUEST_SET, when set,
# names the guests the store carries, for example
#   make LINUX_GUEST_SET="busybox csock" LINUX_GUEST_BOOT_ARGS=... \
#        target/qemu-virtio-blk.img.store.stamp
# and unset it carries them all, as before. Two branches each added a way to
# pick the set and the merge kept both, so every guest went in twice and
# nonos-store-pack refused the duplicate paths; only this one remains.
define LINUX_GUEST
CAPSULE_SLUG             := linux-guest-$(1)
CAPSULE_HANDLE           := linux.guest.$(1)
CAPSULE_DIR              := $(LINUX_GUESTS_DIR)
CAPSULE_BIN_NAME         := guest_$(1)
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_NAMESPACE        := systems.nonos.linux.guest.$(1)
CAPSULE_TARGET           := $(LINUX_GUESTS_TRIPLE)
CAPSULE_SERVICE_ENDPOINT := service:$(2):linux.guest.$(1)
CAPSULE_REPLY_ENDPOINT   := reply:$(3):endpoint.linux.guest.$(1).reply
CAPSULE_REQUIRED_CAPS    := 0x0
CAPSULE_PREBUILT_BIN     := $(or $(4),$(LINUX_GUESTS_OUT)/$(1))
CAPSULE_MK_FILE          := $(LINUX_GUESTS_DIR)/Guests.mk
CAPSULE_METADATA         := NØNOS Linux guest $(1)
CAPSULE_KEY_SEED_PREFIX  := $(LINUX_GUESTS_KEYS)/guest_$(1)_publisher
CAPSULE_KEY_PUB_PREFIX   := $(LINUX_GUESTS_KEYS)/guest_$(1)_publisher
include nonos-mk/capsule.mk
# The template checks the keys exist; this makes it wait for the mint.
nonos-mk-check-linux-guest-$(1)-keys: \
	$(LINUX_GUESTS_KEYS)/guest_$(1)_publisher_ed25519.pub \
	$(LINUX_GUESTS_KEYS)/guest_$(1)_publisher_mldsa65.pub
LINUX_GUEST_STORE_DEPS += $$(linux-guest-$(1)_ARTIFACTS) $$(linux-guest-$(1)_ATTESTATION)
# A program in /bin gets a box; a library (a store path given) is bound to none.
LINUX_GUEST_POLICY_LINES += $(if $(5),,/bin/$(1)=$$(linux-guest-$(1)_BIN))
LINUX_GUEST_ENTRIES_$(1) := --entry /linux$(or $(5),/bin/$(1))=$$(linux-guest-$(1)_BIN) \
	--entry /linux$(or $(5),/bin/$(1)).nonos_id_cert.bin=$$(linux-guest-$(1)_CERT) \
	--entry /linux$(or $(5),/bin/$(1)).manifest.bin=$$(linux-guest-$(1)_MANIFEST) \
	--entry /linux$(or $(5),/bin/$(1)).zk_trailer.bin=$$(linux-guest-$(1)_ATTESTATION)
# Every guest, or only those LINUX_GUEST_SET names: vfs loads 16 MiB at most.
LINUX_GUEST_STORE_ENTRIES += $$(if $$(filter $(1),$$(or $$(LINUX_GUEST_SET),$(1))),$$(LINUX_GUEST_ENTRIES_$(1)))
endef

$(eval $(call LINUX_GUEST,suite,5026,5027))
$(eval $(call LINUX_GUEST,holder,5028,5029))
$(eval $(call LINUX_GUEST,reader,5030,5031))
$(eval $(call LINUX_GUEST,window,4964,4965))
$(eval $(call LINUX_GUEST,scroll,5038,5039))
$(eval $(call LINUX_GUEST,signal,4966,4967))
# The static busybox of Alpine, the one app.linux embeds, as a program from the store.
$(eval $(call LINUX_GUEST,busybox,5032,5033,userland/capsule_linux/guests/busybox.elf))

# Tier 2: a dynamically linked program, its library, and the loader of musl, which
# is also its libc. Each is proved like any program; the loader refuses a
# library whose bytes were not.
LINUX_GUESTS_C := $(TARGET_DIR)/linux-guests/c
# The C compiler for musl and musl libc.so, which is also its loader, both
# for the guests' architecture: the dev shell zig and musl
# (NONOS_ZIG, NONOS_LINUX_MUSL_LIBC and NONOS_LINUX_MUSL_LIBC_AARCH64,
# tools/nix/shell.nix), or a Debian host musl-tools for x86_64. Each writes
# /lib/ld-musl-<arch>.so.1 as the interpreter of a dynamic program, where the
# ldmusl guest serves the loader.
MUSL_CC := $(if $(NONOS_ZIG),$(NONOS_ZIG) cc -target $(LINUX_GUESTS_ARCH)-linux-musl,$(or $(NONOS_LINUX_MUSL_CC),musl-gcc))
MUSL_LIBC := $(if $(filter aarch64,$(LINUX_GUESTS_ARCH)),$(NONOS_LINUX_MUSL_LIBC_AARCH64),$(or $(NONOS_LINUX_MUSL_LIBC),/usr/lib/x86_64-linux-musl/libc.so))
$(LINUX_GUESTS_C)/libprobe.so: $(LINUX_GUESTS_DIR)/c/probe_lib.c
	@mkdir -p $(@D) && $(MUSL_CC) -shared -fPIC -O2 -Wl,-soname,libprobe.so -o $@ $<
$(LINUX_GUESTS_C)/dyn: $(LINUX_GUESTS_DIR)/c/dyn.c $(LINUX_GUESTS_C)/libprobe.so
	@$(MUSL_CC) -O2 -o $@ $< -L$(LINUX_GUESTS_C) -lprobe
$(eval $(call LINUX_GUEST,dyn,4958,4959,$(LINUX_GUESTS_C)/dyn))
$(eval $(call LINUX_GUEST,libprobe,5034,5035,$(LINUX_GUESTS_C)/libprobe.so,/lib/libprobe.so))
$(eval $(call LINUX_GUEST,ldmusl,4962,4963,$(MUSL_LIBC),/lib/ld-musl-$(LINUX_GUESTS_ARCH).so.1))

# Tier 1: static Go binaries, the cheapest guests: no cgo, no loader, no libc.
# Built with the pinned Go of the dev shell (NONOS_GO, tools/nix/shell.nix), or a
# host at /usr/local/go off the shell. A tool that comes up at all proves
# the runtime threads, memory and signals under the personality.
GO := $(or $(NONOS_GO),/usr/local/go/bin/go)
GO_OUT := $(TARGET_DIR)/linux-guests/go
$(GO_OUT)/%: $(LINUX_GUESTS_DIR)/go/%/main.go
	@mkdir -p $(@D) && cd $(LINUX_GUESTS_DIR)/go/$* && \
		CGO_ENABLED=0 GOOS=linux GOARCH=amd64 GOFLAGS=-trimpath \
		GOCACHE=$(abspath $(GO_OUT))/cache GOPATH=$(abspath $(GO_OUT))/path \
		$(GO) build -ldflags '-s -w' -o $(abspath $@) .
$(eval $(call LINUX_GUEST,gohello,4968,4969,$(GO_OUT)/hello))
$(eval $(call LINUX_GUEST,goconc,4970,4971,$(GO_OUT)/conc))
# The network poller of Go: the epoll of a timer wait and its eventfd wake, and a pipe
# read through the poller to end of file.
$(eval $(call LINUX_GUEST,gopoll,4976,4977,$(GO_OUT)/poll))
# A goroutine spinning with no call, which only a signal to its running
# thread can move off the one CPU the guest has.
$(eval $(call LINUX_GUEST,gopreempt,4944,4945,$(GO_OUT)/preempt))
# net/http inside one guest: a server on 127.0.0.1:0 and its client, twenty
# GETs over one kept-alive connection.
$(eval $(call LINUX_GUEST,gohttp,5002,5003,$(GO_OUT)/http))

# threadfault, cthreads, cwait and cpreempt live in CGuests.mk, included
# below; a merge had left a second, older copy of each here.

# Process lifecycle and signals, each against Linux; see LifeGuests.mk.
include $(LINUX_GUESTS_DIR)/LifeGuests.mk
# Qwen, pinned by the personality, checked token for token; see QwenGuest.mk.
include $(LINUX_GUESTS_DIR)/QwenGuest.mk
# Sockets as Linux has them, on the loopback of the family: socketpair, a
# listener with the flags of the accept4, a non-blocking connect, a refused port,
# half-close, epoll on a listener, end of file, EAGAIN, MSG_PEEK, EPIPE, an
# accept and a receive that wait, the options a server sets, and fork.
$(LINUX_GUESTS_C)/csock: $(LINUX_GUESTS_DIR)/c/csock.c $(wildcard $(LINUX_GUESTS_DIR)/c/csock_*.h)
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,csock,5000,5001,$(LINUX_GUESTS_C)/csock))

# Datagrams on the loopback of the family: an echo, a connected socket, MSG_TRUNC,
# a refused port, sendmmsg and recvmmsg, and no peer at all.
$(LINUX_GUESTS_C)/cudp: $(LINUX_GUESTS_DIR)/c/cudp.c $(wildcard $(LINUX_GUESTS_DIR)/c/cudp_*.h)
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cudp,5004,5005,$(LINUX_GUESTS_C)/cudp))

# What the sockets of a guest may reach, and what a descriptor number alone gets.
$(LINUX_GUESTS_C)/cpolicy: $(LINUX_GUESTS_DIR)/c/cpolicy.c $(wildcard $(LINUX_GUESTS_DIR)/c/cpolicy_*.h)
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cpolicy,5006,5007,$(LINUX_GUESTS_C)/cpolicy))

# A guest blocked in accept with nothing happening, for the wakeups of the loop.
$(LINUX_GUESTS_C)/cidle: $(LINUX_GUESTS_DIR)/c/cidle.c $(wildcard $(LINUX_GUESTS_DIR)/c/cidle_*.h)
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cidle,5008,5009,$(LINUX_GUESTS_C)/cidle))

# Unix sockets with names: a path, what it leaves behind, abstract names,
# a connected datagram socket, autobind, and a connection across fork.
$(LINUX_GUESTS_C)/cunix: $(LINUX_GUESTS_DIR)/c/cunix.c $(wildcard $(LINUX_GUESTS_DIR)/c/cunix_*.h)
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cunix,5010,5011,$(LINUX_GUESTS_C)/cunix))
# The memory proofs, one program whose first argument names the proof, so the
# store carries one binary and one set of proofs for all five:
#   guardpage  a pthread recursing into its guard page ends on SIGSEGV, 139
#   protnone   PROT_NONE means no access, and bytes survive a close and reopen
#   protfork   a fork after mprotect gives the child the protection set now
#   touchfork  bytes written into a reservation survive a fork; MAP_FIXED
#              over a written page replaces it with zeroes
#   memcalls   mmap placement, brk, alignment, mremap, and mlock, msync and
#              mincore, each against Linux answer
MEMPROOF_PARTS := guardpage protnone protfork touchfork memcalls escape
# Files the proofs share, built as they are: no main of their own.
MEMPROOF_SHARED := memproof_run memcalls_map memcalls_remap memcalls_lock escape_map escape_exec
MEMPROOF_SRCS := $(foreach p,memproof $(MEMPROOF_PARTS) $(MEMPROOF_SHARED),\
	$(LINUX_GUESTS_DIR)/c/$(p).c) $(LINUX_GUESTS_DIR)/c/memproof.h $(LINUX_GUESTS_DIR)/c/memcalls.h $(LINUX_GUESTS_DIR)/c/escape.h
$(LINUX_GUESTS_C)/memproof: $(MEMPROOF_SRCS)
	@mkdir -p $(@D)/memproof.o
	@for p in $(MEMPROOF_PARTS); do \
		$(MUSL_CC) -O2 -c -Dmain=$${p}_main -o $(@D)/memproof.o/$$p.o $(LINUX_GUESTS_DIR)/c/$$p.c || exit 1; \
	done
	@for p in $(MEMPROOF_SHARED); do \
		$(MUSL_CC) -O2 -c -o $(@D)/memproof.o/$$p.o $(LINUX_GUESTS_DIR)/c/$$p.c || exit 1; \
	done
	@$(MUSL_CC) -O2 -static -o $@ $(LINUX_GUESTS_DIR)/c/memproof.c \
		$(foreach p,$(MEMPROOF_PARTS) $(MEMPROOF_SHARED),$(@D)/memproof.o/$(p).o)
$(eval $(call LINUX_GUEST,memproof,4980,4981,$(LINUX_GUESTS_C)/memproof))
# the standard-library tests of Go as guests, opt in (GoSuite.mk).
include $(LINUX_GUESTS_DIR)/GoSuite.mk
include $(LINUX_GUESTS_DIR)/CGuests.mk

# The Linux-guest test store is about guests, not the desktop media and demo
# capsules. Drop both so the signed guest set fits the vfs load budget; the
# normal image, which does not set NONOS_LINUX_GUESTS, still ships them.
override NONOS_STORE_MEDIA_ENTRIES :=
override NONOS_STORE_DEMO_ENTRIES :=

include $(LINUX_GUESTS_DIR)/GuestFiles.mk

include $(LINUX_GUESTS_DIR)/Outside.mk
include $(LINUX_GUESTS_DIR)/GuestProofs.mk
include $(LINUX_GUESTS_DIR)/GuestOnly.mk
# Last: the box every guest above runs in, bound in the personality.
include $(LINUX_GUESTS_DIR)/GuestPolicies.mk
