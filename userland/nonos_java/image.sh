#!/usr/bin/env bash
# Pack the Java runtime image for NONOS:
#   userland/nonos_java/image.sh BUILD BOOT_JDK OUT
# BUILD is the OpenJDK build directory once build.sh has made the classes
# and the static launcher. Each module becomes a jmod of its classes, its
# configuration, its legal notices and the data files of its lib directory
# (no shared library is ever built), and jlink of the boot JDK links them
# into OUT/jdk, where the static launcher is bin/java, with the options of
# vm.options kept in the image for every run. The image targets of OpenJDK
# are not used: they link every native library as a shared object.
set -euo pipefail
[ $# -eq 3 ] || { echo "usage: image.sh BUILD BOOT_JDK OUT" >&2; exit 2; }
B="$1" BOOT="$2" OUT="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
OPTIONS="$(sed -e '/^#/d' -e '/^$/d' "$HERE/vm.options" | tr '\n' ' ')"
JAVA="$B/support/static-native/launcher/java"
[ -x "$JAVA" ] || { echo "image.sh: no static launcher at $JAVA" >&2; exit 1; }
VERSION="$(sed -n 's/^VERSION_NUMBER := //p' "$B/spec.gmk")"
[ -n "$VERSION" ] || { echo "image.sh: no VERSION_NUMBER in $B/spec.gmk" >&2; exit 1; }

rm -rf "$OUT/jmods" "$OUT/jdk"
mkdir -p "$OUT/jmods"
modules=""
for dir in "$B"/jdk/modules/*/; do
	m="$(basename "$dir")"
	[ -f "$dir/module-info.class" ] || continue
	args=(--class-path "$dir" --module-version "$VERSION")
	[ "$m" = java.base ] && args+=(--target-platform linux-amd64)
	[ -d "$B/support/modules_conf/$m" ] && args+=(--config "$B/support/modules_conf/$m")
	[ -d "$B/support/modules_libs/$m" ] && args+=(--libs "$B/support/modules_libs/$m")
	[ -d "$B/support/modules_legal/$m" ] && args+=(--legal-notices "$B/support/modules_legal/$m")
	case "$m" in jdk.incubator.*) args+=(--do-not-resolve-by-default --warn-if-resolved=incubating) ;; esac
	"$BOOT/bin/jmod" create "${args[@]}" --exclude '**{_the.*,_*.marker*,*.map,*.so,*.debuginfo}' "$OUT/jmods/$m.jmod"
	modules="$modules${modules:+,}$m"
done
[ -n "$modules" ] || { echo "image.sh: no compiled module under $B/jdk/modules" >&2; exit 1; }

"$BOOT/bin/jlink" --module-path "$OUT/jmods" --add-modules "$modules" --output "$OUT/jdk" \
	--add-options="${OPTIONS% }" --no-header-files --no-man-pages > "$OUT/jlink.log" 2>&1 || { tail -20 "$OUT/jlink.log"; exit 1; }
mkdir -p "$OUT/jdk/bin"
install -m 0755 "$JAVA" "$OUT/jdk/bin/java"
[ -f "$OUT/jdk/lib/modules" ] || { echo "image.sh: jlink made no lib/modules" >&2; exit 1; }
echo "image.sh: $OUT/jdk, $(echo "$modules" | tr ',' '\n' | wc -l) modules"
