#!/usr/bin/env bash
# Build CPython for NONOS against the NONOS C library (userland/nonos_musl):
# a static python with every extension module linked in, since NONOS has no
# dynamic loader. Cross-compiling CPython needs a python of the same version
# on the build machine (built here unless HOST_PYTHON names one), then the C
# libraries its modules link (zlib, OpenSSL, sqlite, libffi, xz, bzip2,
# zstd) built for NONOS, then CPython itself.
#
#   userland/nonos_cpython/build.sh [out-dir [arch]]  (default target/nonos_cpython, x86_64)
#
# It needs userland/nonos_musl/build.sh to have run for the same arch
# (target/nonos_musl, or target/nonos_musl-<arch> past x86_64), or NONOS_CC
# naming its nonos-cc. CPYTHON_TARBALL, ZLIB_TARBALL,
# OPENSSL_TARBALL, SQLITE_TARBALL, LIBFFI_TARBALL, XZ_TARBALL, BZIP2_TARBALL
# and ZSTD_TARBALL name the release tarballs instead of fetching them, and
# HOST_PYTHON a python of the same major.minor instead of building one (the
# Nix build gives them all).
# Output: $OUT/bin/cpython, stripped, $OUT/lib/python3XY.zip, the standard
# library as tools/nonos-python-stdlib-zip makes it, $OUT/lib/python3XY-tests.zip,
# the test suite, and $OUT/lib/nonos_regrtest.py, which runs it; pip wheel
# in $OUT/lib/python3.XY/wheels (for the packages drive), the .pth that puts
# it on the path, lib/python3.XY/nopkg and $OUT/pip.conf, which keeps it
# offline.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/target/nonos_cpython}"
# The machine: x86_64 (the default) or aarch64, as the C library is built.
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) MUSL_DIR=nonos_musl ;;
	aarch64) MUSL_DIR=nonos_musl-aarch64 ;;
	*) echo "build.sh: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
TRIPLE="$ARCH-unknown-linux-musl"
CC_NONOS="${NONOS_CC:-$ROOT/target/$MUSL_DIR/nonos-cc}"
# Both made absolute: the steps below run from inside the trees they build.
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
case "$CC_NONOS" in /*) ;; *) CC_NONOS="$PWD/$CC_NONOS" ;; esac
JOBS="${JOBS:-2}"

# CPython 3.14.10. Python releases are signed with Sigstore, not GPG: the
# the bundle of tarball (Python-$PY.tar.xz.sigstore) verifies against the 3.14
# release manager, identity hugo@python.org, issuer
# https://github.com/login/oauth. The sha256 below is the tarball that
# verified.
PY=3.14.10
PY_SHA=de414a57119abef52784d8993e341d53aed635fc2b05c2607d9f98a2c5b72032
# zlib 1.3.1, the published sha256 of the release tarball.
ZLIB=1.3.1
ZLIB_SHA=9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23
# The libraries ssl, hashlib, sqlite3, ctypes, lzma, bz2 and zstd link. The
# OpenSSL and zstd sums are the ones their releases publish beside the
# tarball; bzip2 is the one sourceware.org lists. sqlite, libffi and xz
# publish no sum file: theirs are the tarballs as their release pages served
# them over HTTPS, pinned from then on.
OPENSSL=3.5.4
OPENSSL_SHA=967311f84955316969bdb1d8d4b983718ef42338639c621ec4c34fddef355e99
SQLITE=3500400
SQLITE_SHA=a3db587a1b92ee5ddac2f66b3edb41b26f9c867275782d46c3a088977d6a5b18
LIBFFI=3.5.2
LIBFFI_SHA=f3a3082a23b37c293a4fcd1053147b371f2ff91fa7ea1b2a52e335676bac82dc
XZ=5.8.1
XZ_SHA=507825b599356c10dca1cd720c9d0d0c9d5400b9de300af00e4d1ea150795543
BZIP2=1.0.8
BZIP2_SHA=ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269
ZSTD=1.5.7
ZSTD_SHA=eb33e51f49a15e023950cd7825ca74a4a2b43db8354825ac24fc1b7ee09e6fa3

# Runs a step with its output in LOG, and on failure shows the end of it.
step() { # LOG COMMAND...
	local log="$1"; shift
	if ! "$@" > "$log" 2>&1; then
		echo "build.sh: failed: $*" >&2
		tail -n 40 "$log" >&2
		exit 1
	fi
}

fetch() { # URL FILE SHA256
	[ -f "$2" ] || { curl -fsSL -o "$2.part" "$1"; mv "$2.part" "$2"; }
	echo "$3  $2" | sha256sum -c --quiet -
}

[ -x "$CC_NONOS" ] || { echo "build.sh: no $CC_NONOS; run userland/nonos_musl/build.sh first" >&2; exit 1; }
mkdir -p "$OUT/dl"
PY_TAR="${CPYTHON_TARBALL:-$OUT/dl/Python-$PY.tar.xz}"
ZLIB_TAR="${ZLIB_TARBALL:-$OUT/dl/zlib-$ZLIB.tar.gz}"
fetch "https://www.python.org/ftp/python/$PY/Python-$PY.tar.xz" "$PY_TAR" "$PY_SHA"
fetch "https://github.com/madler/zlib/releases/download/v$ZLIB/zlib-$ZLIB.tar.gz" "$ZLIB_TAR" "$ZLIB_SHA"
OPENSSL_TAR="${OPENSSL_TARBALL:-$OUT/dl/openssl-$OPENSSL.tar.gz}"
SQLITE_TAR="${SQLITE_TARBALL:-$OUT/dl/sqlite-autoconf-$SQLITE.tar.gz}"
LIBFFI_TAR="${LIBFFI_TARBALL:-$OUT/dl/libffi-$LIBFFI.tar.gz}"
XZ_TAR="${XZ_TARBALL:-$OUT/dl/xz-$XZ.tar.gz}"
BZIP2_TAR="${BZIP2_TARBALL:-$OUT/dl/bzip2-$BZIP2.tar.gz}"
ZSTD_TAR="${ZSTD_TARBALL:-$OUT/dl/zstd-$ZSTD.tar.gz}"
fetch "https://github.com/openssl/openssl/releases/download/openssl-$OPENSSL/openssl-$OPENSSL.tar.gz" "$OPENSSL_TAR" "$OPENSSL_SHA"
fetch "https://www.sqlite.org/2025/sqlite-autoconf-$SQLITE.tar.gz" "$SQLITE_TAR" "$SQLITE_SHA"
fetch "https://github.com/libffi/libffi/releases/download/v$LIBFFI/libffi-$LIBFFI.tar.gz" "$LIBFFI_TAR" "$LIBFFI_SHA"
fetch "https://github.com/tukaani-project/xz/releases/download/v$XZ/xz-$XZ.tar.gz" "$XZ_TAR" "$XZ_SHA"
fetch "https://sourceware.org/pub/bzip2/bzip2-$BZIP2.tar.gz" "$BZIP2_TAR" "$BZIP2_SHA"
fetch "https://github.com/facebook/zstd/releases/download/v$ZSTD/zstd-$ZSTD.tar.gz" "$ZSTD_TAR" "$ZSTD_SHA"

SRC="$OUT/src/Python-$PY"
# The source is unpacked and patched beside its place, then moved there whole
# with a mark that it is done: a run stopped part-way (a make lane killed with
# its siblings) once left a directory without configure, which every later
# run took for the unpacked source.
if [ ! -f "$SRC/.nonos-unpacked" ]; then
	rm -rf "$SRC" "$SRC.part"
	mkdir -p "$SRC.part"
	tar -xJf "$PY_TAR" -C "$SRC.part" --strip-components=1
	# What NONOS needs changed in CPython itself, each patch saying why.
	# Each takes effect only under __NONOS__ (CPPFLAGS below), so the build
	# the python of the machine, built from the same tree, is unchanged.
	for p in "$HERE"/patches/*.patch; do
		patch -d "$SRC.part" -p1 --forward --quiet < "$p"
	done
	touch "$SRC.part/.nonos-unpacked"
	mv "$SRC.part" "$SRC"
fi

# The standard library landmarks under $OUT/lib (os.py, lib-dynload) are
# found by the python of the build machine when it lives under $OUT, as the one
# built here does, and taken for its own prefix. So none is left from an
# earlier run before that python first runs, and this run places them last,
# after every step that runs it.
rm -rf "$OUT/lib"
# The python of the build machine, the same major.minor.
HOSTPY="${HOST_PYTHON:-$OUT/host/inst/bin/python${PY%.*}}"
if [ ! -x "$HOSTPY" ]; then
	mkdir -p "$OUT/host"
	cd "$OUT/host"
	step configure.log "$SRC/configure" --prefix="$OUT/host/inst"
	step make.log make -j"$JOBS"
	step install.log make install
fi

# zlib for NONOS, into the prefix the configure of CPython is pointed at.
DEPS="$OUT/deps"
if [ ! -f "$DEPS/lib/libz.a" ]; then
	rm -rf "$OUT/src/zlib-$ZLIB"
	tar -xzf "$ZLIB_TAR" -C "$OUT/src"
	cd "$OUT/src/zlib-$ZLIB"
	step configure.log env CC="$CC_NONOS" AR=llvm-ar RANLIB=llvm-ranlib \
		CHOST="$TRIPLE" ./configure --static --prefix="$DEPS"
	step make.log make -j"$JOBS" libz.a
	step install.log make install
fi
# Every tool named: configure would otherwise look for the host triple
# prefixed ones ($TRIPLE-ld and the like), which no
# toolchain here provides.
NONOS_HOST=(--host="$TRIPLE" CC="$CC_NONOS" AR=llvm-ar RANLIB=llvm-ranlib
	LD=ld.lld NM=llvm-nm STRIP=llvm-strip OBJDUMP=llvm-objdump)
# One autoconf library for NONOS into $DEPS, static only. It is built once:
# its archive in $DEPS/lib says it is there.
autolib() { # TARBALL DIR ARCHIVE CONFIGURE-ARGS...
	local tar="$1" dir="$2" lib="$3"; shift 3
	[ -f "$DEPS/lib/$lib" ] && return
	rm -rf "$OUT/src/$dir"
	tar -xzf "$tar" -C "$OUT/src"
	cd "$OUT/src/$dir"
	step configure.log ./configure "${NONOS_HOST[@]}" --prefix="$DEPS" --disable-shared --enable-static "$@"
	step make.log make -j"$JOBS"
	step install.log make install
}
# The C library has no readline: the shell of sqlite, which would use it, is not
# built (only the library is installed). sqlite write-ahead log keeps its
# index in the "-shm" file mapped shared into the memory of every connection,
# and the C library maps no files (mmap of a file is ENODEV), so a database
# put in WAL mode failed every statement with "disk I/O error" (dbm.sqlite3
# asks for WAL on every open). Built without WAL, "PRAGMA journal_mode=wal"
# answers the mode it keeps, "delete", as sqlite documents for a database
# that cannot use WAL, and the rollback journal needs only reads, writes and
# the advisory locks the C library keeps.
autolib "$SQLITE_TAR" "sqlite-autoconf-$SQLITE" libsqlite3.a --disable-readline \
	CFLAGS="-O2 -DSQLITE_OMIT_WAL"
# the static trampolines of libffi map their code page through Linux
# /proc/self and kernel headers, which NONOS has neither of. Its other
# closure allocator needs memory both writable and executable, which the
# kernel refuses, so ctypes makes no C callbacks on NONOS
# (patches/ctypes-no-exec-memory.patch); the rest of libffi is used.
autolib "$LIBFFI_TAR" "libffi-$LIBFFI" libffi.a --disable-docs --disable-multi-os-directory \
	--disable-exec-static-tramp
autolib "$XZ_TAR" "xz-$XZ" liblzma.a --disable-xz --disable-xzdec --disable-lzmadec \
	--disable-lzmainfo --disable-scripts --disable-doc --disable-nls
if [ ! -f "$DEPS/lib/libbz2.a" ]; then
	rm -rf "$OUT/src/bzip2-$BZIP2"
	tar -xzf "$BZIP2_TAR" -C "$OUT/src"
	cd "$OUT/src/bzip2-$BZIP2"
	step make.log make CC="$CC_NONOS" AR=llvm-ar RANLIB=llvm-ranlib \
		CFLAGS="-O2 -D_FILE_OFFSET_BITS=64" libbz2.a
	mkdir -p "$DEPS/lib" "$DEPS/include"
	cp libbz2.a "$DEPS/lib/"
	cp bzlib.h "$DEPS/include/"
fi
if [ ! -f "$DEPS/lib/libzstd.a" ]; then
	rm -rf "$OUT/src/zstd-$ZSTD"
	tar -xzf "$ZSTD_TAR" -C "$OUT/src"
	cd "$OUT/src/zstd-$ZSTD/lib"
	step make.log make -j"$JOBS" CC="$CC_NONOS" AR=llvm-ar libzstd.a
	cp libzstd.a "$DEPS/lib/"
	cp zstd.h zdict.h zstd_errors.h "$DEPS/include/"
fi
# OpenSSL: the libraries only (no apps, docs or tests). Its secure heap
# locks pages with mlock through the headers of Linux, and its async jobs swap
# stacks with makecontext; NONOS has neither, so both are left out
# (no-secure-memory, no-async). No engines or loadable modules: NONOS loads
# no shared objects.
if [ ! -f "$DEPS/lib/libssl.a" ]; then
	rm -rf "$OUT/src/openssl-$OPENSSL"
	tar -xzf "$OPENSSL_TAR" -C "$OUT/src"
	cd "$OUT/src/openssl-$OPENSSL"
	# Through perl itself: Configure #! names /usr/bin/env, which a Nix
	# build sandbox has none of.
	step configure.log env CC="$CC_NONOS" AR=llvm-ar RANLIB=llvm-ranlib perl ./Configure "linux-$ARCH" \
		no-shared no-dso no-async no-engine no-afalgeng no-tests no-docs no-apps \
		no-secure-memory --prefix="$DEPS" --libdir=lib
	step make.log make -j"$JOBS" build_libs
	step install.log make install_dev
fi

# CPython for NONOS. MODULE_BUILDTYPE=static links every extension module
# into python. pkg-config sees only the NONOS prefix, so a library on the
# build machine is never taken for one NONOS has.
B="$OUT/build"
rm -rf "$B"
mkdir -p "$B"
cd "$B"
step configure.log env PKG_CONFIG_LIBDIR="$DEPS/lib/pkgconfig" PKG_CONFIG_PATH= \
	CPPFLAGS="-I$DEPS/include -D__NONOS__" LDFLAGS="-L$DEPS/lib" \
	CONFIG_SITE="$HERE/config.site" MODULE_BUILDTYPE=static \
	CC="$CC_NONOS" AR=llvm-ar RANLIB=llvm-ranlib READELF=llvm-readelf \
	"$SRC/configure" --host="$TRIPLE" --build="$("$SRC/config.guess")" \
	--with-build-python="$HOSTPY" --prefix=/usr --disable-shared --without-ensurepip \
	--enable-ipv6 --with-openssl="$DEPS"
step make.log make -j"$JOBS"

mkdir -p "$OUT/bin" "$OUT/lib"
# The interpreter is python.exe where the build tree sits on a filesystem
# that ignores case (macOS, where "python" is the object directory the
# Python/*.c sources compile into), and python where it does not (Linux, Nix).
EXE="$B/python.exe"
[ -f "$EXE" ] || EXE="$B/python"
llvm-strip -o "$OUT/bin/cpython" "$EXE"
V="$("$HOSTPY" -c 'import sys; print("%d%d" % sys.version_info[:2])')"
"$HOSTPY" -I "$ROOT/tools/nonos-python-stdlib-zip" "$SRC" "$B" "$ROOT" "$OUT/lib/python$V.zip" "$B"
# The test suite, as one zip the store can carry (it holds at most 512
# entries, and Lib/test is some 1700 files), and nonos_regrtest.py, which
# unpacks it under /tmp on its first run and runs it.
"$HOSTPY" -I - "$SRC/Lib" "$OUT/lib/python$V-tests.zip" <<'EOF'
import os, sys, zipfile
lib, out = sys.argv[1], sys.argv[2]
names = []
for root, dirs, files in os.walk(os.path.join(lib, "test")):
    dirs[:] = sorted(d for d in dirs if d != "__pycache__")
    names += [os.path.join(root, f) for f in sorted(files) if not f.endswith(".pyc")]
with zipfile.ZipFile(out + ".part", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for path in names:
        info = zipfile.ZipInfo(os.path.relpath(path, lib), (2026, 9, 30, 0, 0, 0))
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o644 << 16
        z.writestr(info, open(path, "rb").read())
os.replace(out + ".part", out)
print(f"{out}: {len(names)} files")
EOF
cp "$HERE/nonos_regrtest.py" "$OUT/lib/nonos_regrtest.py"
# The directory of the suite on the path of every interpreter as it starts,
# subinterpreters included: those take their path from the start-up
# configuration, not from the sys.path nonos_regrtest.py extends, and the
# Terminal passes no PYTHONPATH. site reads this from site-packages and adds
# the directory once it exists, so it changes nothing until the suite is
# unpacked. It must name the UNPACKED of nonos_regrtest.py.
printf '%s\n' /tmp/p > "$OUT/lib/nonos-regrtest.pth"
# What the build was (PEP 739), which sysconfig and tools read where an
# install puts it, beside the standard library. The generator of CPython takes
# the version from the python running it, the build machine (nixpkgs'
# 3.14 is an older micro release than this tree), and the platform from the
# cross the host triple of build; both are put right here, from this tree
# patchlevel.h and from what sysconfig.get_platform() answers on NONOS
# (patches/sysconfig-platform.patch). NONOS installs no C headers, no
# libpython and no interpreter file (the interpreter is the tool.cpython
# capsule), so the entries naming them go.
mkdir -p "$OUT/lib/python${PY%.*}"
"$HOSTPY" -I - "$SRC/Include/patchlevel.h" "$B/$(cat "$B/pybuilddir.txt")/build-details.json" \
	"$OUT/lib/python${PY%.*}/build-details.json" "$ARCH" <<'EOF'
import json, re, sys
header, src, dst, arch = sys.argv[1:]
h = open(header, encoding="utf-8").read()
def define(name):
    return re.search(r"#define\s+%s\s+(\S+)" % name, h).group(1)
major, minor, micro = (int(define("PY_%s_VERSION" % k)) for k in ("MAJOR", "MINOR", "MICRO"))
level = define("PY_RELEASE_LEVEL").replace("PY_RELEASE_LEVEL_", "")
serial = int(define("PY_RELEASE_SERIAL"))
names = {"ALPHA": ("alpha", 0xA), "BETA": ("beta", 0xB), "GAMMA": ("candidate", 0xC), "FINAL": ("final", 0xF)}
releaselevel, levelnum = names[level]
info = {"major": major, "minor": minor, "micro": micro, "releaselevel": releaselevel, "serial": serial}
d = json.load(open(src, encoding="utf-8"))
d["platform"] = "nonos-" + arch
d["language"]["version"] = "%d.%d" % (major, minor)
d["language"]["version_info"] = info
d["implementation"]["version"] = dict(info)
d["implementation"]["hexversion"] = major << 24 | minor << 16 | micro << 8 | levelnum << 4 | serial
for gone in ("base_interpreter", "c_api", "libpython"):
    d.pop(gone, None)
with open(dst, "w", encoding="utf-8") as f:
    json.dump(d, f, indent=2)
    f.write("\n")
EOF
# The two files getpath looks for under its /usr prefix: os.py says the
# standard library is there (the zip, earlier on sys.path, is what imports),
# and lib-dynload says exec_prefix is; without them every start warns.
mkdir -p "$OUT/lib/python${PY%.*}/lib-dynload"
cp "$SRC/Lib/os.py" "$OUT/lib/python${PY%.*}/os.py"
cp "$HERE/lib-dynload.txt" "$OUT/lib/python${PY%.*}/lib-dynload/README"
# pip, offline: the wheel this release bundles for ensurepip (the standard
# library zip leaves ensurepip out) in the wheelhouse of $OUT, which the packages
# drive carries at /pkg/python/wheels, not the store. pip.pth puts that wheel
# on the path of every interpreter when the drive is mounted, so `cpython -m pip`
# runs from it as pip runs from its own wheel, and otherwise lib/nopkg, whose
# pip says in words that no drive is mounted. pip.conf at the prefix keeps
# pip to that wheelhouse and off every index.
WHEELS="$OUT/lib/python${PY%.*}/wheels"
rm -rf "$WHEELS" "$OUT/lib/python${PY%.*}/nopkg"
mkdir -p "$WHEELS" "$OUT/lib/python${PY%.*}/site-packages"
PIP_WHEEL="$(cd "$SRC/Lib/ensurepip/_bundled" && ls pip-*-py3-none-any.whl)"
cp "$SRC/Lib/ensurepip/_bundled/$PIP_WHEEL" "$WHEELS/"
cp -r "$HERE/nopkg" "$OUT/lib/python${PY%.*}/nopkg"
printf "import os, sys; w = '%s'; sys.path.append(w if os.path.isfile(w) else '%s')\n" \
	"/pkg/python/wheels/$PIP_WHEEL" "/usr/lib/python${PY%.*}/nopkg" > "$OUT/lib/python${PY%.*}/site-packages/pip.pth"
cp "$HERE/pip.conf" "$OUT/pip.conf"
echo "nonos_cpython: $OUT/bin/cpython, $OUT/lib/python$V.zip, $OUT/lib/python$V-tests.zip, $PIP_WHEEL"
