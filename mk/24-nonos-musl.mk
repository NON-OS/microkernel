# The NONOS C library outside Nix, built once for every capsule that links
# against it. libc-test and CPython Capsule.mk both name its driver; when
# each ran userland/nonos_musl/build.sh itself, a parallel make ran it twice
# into the same directory, and one run `rm -rf src` met the other
# configure ("cannot remove target/nonos_musl/src: Is a directory").
NONOS_MUSL_DIR := target/nonos_musl
NONOS_MUSL_CC  := $(NONOS_MUSL_DIR)/nonos-cc

$(NONOS_MUSL_CC): userland/nonos_musl/build.sh userland/nonos_musl/nonos-cc.in \
		userland/nonos_musl/strptime.patch \
		$(wildcard userland/nonos_musl/overlay/*/* userland/nonos_musl/overlay/*/*/* \
			userland/nonos_musl/overlay/*/*/*/*)
	userland/nonos_musl/build.sh $(NONOS_MUSL_DIR)

# The same library for another machine (aarch64), into a directory of its
# own: target/nonos_musl-<arch>. The capsules built for that machine name its
# nonos-cc, so the C library is still built here and nowhere else.
target/nonos_musl-%/nonos-cc: userland/nonos_musl/build.sh userland/nonos_musl/nonos-cc.in \
		userland/nonos_musl/strptime.patch \
		$(wildcard userland/nonos_musl/overlay/*/* userland/nonos_musl/overlay/*/*/* \
			userland/nonos_musl/overlay/*/*/*/*)
	userland/nonos_musl/build.sh target/nonos_musl-$* $*
