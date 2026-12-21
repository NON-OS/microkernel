# The NONOS C library outside Nix, built once for every capsule that links
# against it. libc-test and CPython Capsule.mk both name its driver; when
# each ran userland/nonos_musl/build.sh itself, a parallel make ran it twice
# into the same directory, and one run `rm -rf src` met the other
# configure ("cannot remove target/nonos_musl/src: Is a directory").
NONOS_MUSL_DIR := target/nonos_musl
NONOS_MUSL_CC  := $(NONOS_MUSL_DIR)/nonos-cc

$(NONOS_MUSL_CC): userland/nonos_musl/build.sh userland/nonos_musl/dev_probe.sh userland/nonos_musl/nonos-cc.in \
		userland/nonos_musl/strptime.patch userland/nonos_musl/thread-name.patch \
		userland/nonos_musl/arc4random.patch \
		$(wildcard userland/nonos_musl/overlay/*/* userland/nonos_musl/overlay/*/*/* \
			userland/nonos_musl/overlay/*/*/*/*)
	userland/nonos_musl/build.sh $(NONOS_MUSL_DIR)

# The same library for another machine (aarch64), into a directory of its
# own: target/nonos_musl-<arch>. The capsules built for that machine name its
# nonos-cc, so the C library is still built here and nowhere else.
target/nonos_musl-%/nonos-cc: userland/nonos_musl/build.sh userland/nonos_musl/dev_probe.sh \
		userland/nonos_musl/nonos-cc.in \
		userland/nonos_musl/strptime.patch userland/nonos_musl/thread-name.patch \
		userland/nonos_musl/arc4random.patch \
		$(wildcard userland/nonos_musl/overlay/*/* userland/nonos_musl/overlay/*/*/* \
			userland/nonos_musl/overlay/*/*/*/*)
	userland/nonos_musl/build.sh target/nonos_musl-$* $*

# Every native runtime that is built, held to tools/nonos-native-check for
# both machines without running anything: first the check itself, which must
# refuse tools/nonos_native_check/traps.c, then the check script of each
# runtime over its out directory (@ stands for the suffix of the machine). A
# runtime not built for a machine is named and passed over. The C library is
# built only when it is missing: a runtime is held to the library it linked.
NONOS_NATIVE_CHECKS := userland/nonos_libcxx/test/check-native.sh:nonos_libcxx@
NONOS_NATIVE_CHECKS += userland/nonos_js/test/check-native.sh:nonos_js@
NONOS_NATIVE_CHECKS += userland/nonos_wasm/check-native.sh:nonos_wasm@
NONOS_NATIVE_CHECKS += userland/nonos_cpython/test/check-native.sh:nonos_cpython@
NONOS_NATIVE_CHECKS += userland/nonos_go/test/run.sh:nonos_go
.PHONY: nonos-mk-native-check
nonos-mk-native-check: | $(NONOS_MUSL_CC) target/nonos_musl-aarch64/nonos-cc
	@for arch in x86_64 aarch64; do suffix=; [ $$arch = x86_64 ] || suffix=-$$arch; \
		bash tools/nonos-native-check refuses $$arch target/nonos_musl$$suffix || exit 1; \
		for check in $(NONOS_NATIVE_CHECKS); do \
			out=target/$$(echo $${check#*:} | sed "s/@/$$suffix/"); \
			if [ -d $$out ]; then bash $${check%%:*} $$out $$arch || exit 1; \
			else echo "nonos-mk-native-check: $$out is not built, not checked"; fi; \
		done; \
	done
