#!/usr/bin/env bash
# pip as NONOS ships it, run on this host: from the wheel CPython bundles,
# under the pip.conf the image carries, with no network. With the shipped
# configuration pip asks no index, so a package no wheelhouse holds fails
# (the wheelhouse of the image is on the packages drive, at /pkg/python/wheels)
# at once; one in a wheelhouse --find-links names installs, and a pure-Python
# sdist builds with the setuptools of the wheelhouse. The device
# own run is the gate of the booted image (test/cpython-smoke.steps).
#   userland/nonos_cpython/test/pip_offline.sh OUT  (an OUT build.sh wrote)
set -euo pipefail

HERE="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$(cd "${1:?an OUT build.sh wrote}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
PIP="$(ls "$OUT"/lib/python3.*/wheels/pip-*-py3-none-any.whl)"
cmp -s "$HERE/pip.conf" "$OUT/pip.conf" || { echo "pip_offline: OUT/pip.conf is not pip.conf" >&2; exit 1; }
# pip.pth, run as site runs it, with the drive wheel present and absent:
# the wheel goes on the path when /pkg holds it, nopkg when it does not.
NOPKG="$(echo "$OUT"/lib/python3.*/nopkg)"
python3 -I - "$OUT"/lib/python3.*/site-packages/pip.pth "$PIP" "$NOPKG" <<'PY' ||
import os, sys
line, wheel, nopkg = open(sys.argv[1]).read().strip(), sys.argv[2], sys.argv[3]
on_drive = "/pkg/python/wheels/" + os.path.basename(wheel)
here = "/usr/lib/" + os.path.relpath(nopkg, os.path.dirname(os.path.dirname(nopkg)))
assert line.startswith("import ") and on_drive in line and here in line, line
for present, want in ((True, wheel), (False, nopkg)):
    path = []
    fake = type("os", (), {"path": type("p", (), {"isfile": staticmethod(lambda w: present and w == wheel)})})
    exec(line.replace(on_drive, wheel).replace(here, nopkg).replace("import os, sys; ", ""),
         {"os": fake, "sys": type("s", (), {"path": path})})
    assert path == [want], (present, path)
PY
	{ echo "pip_offline: pip.pth does not put the drive's wheel, or nopkg, on the path" >&2; exit 1; }
# With no drive, the pip of nopkg says so in words and fails.
if python3 -I -c 'import runpy, sys; sys.path.insert(0, sys.argv[1]); runpy.run_module("pip", run_name="__main__")' \
	"$NOPKG" > "$WORK/nopkg.log" 2>&1; then
	echo "pip_offline: nopkg's pip ran" >&2; exit 1
fi
grep -q "no packages drive is mounted at /pkg" "$WORK/nopkg.log" || { cat "$WORK/nopkg.log" >&2; exit 1; }

# A wheel of one module, made here, in a wheelhouse of its own.
mkdir -p "$WORK/house"
python3 -I - "$WORK/house/nonos_demo-1.0-py3-none-any.whl" <<'PY'
import base64, hashlib, sys, zipfile
files = {"nonos_demo.py": b"VALUE = 42\n",
         "nonos_demo-1.0.dist-info/METADATA": b"Metadata-Version: 2.1\nName: nonos-demo\nVersion: 1.0\n",
         "nonos_demo-1.0.dist-info/WHEEL": b"Wheel-Version: 1.0\nGenerator: hand\nRoot-Is-Purelib: true\nTag: py3-none-any\n"}
def digest(b):
    return "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(b).digest()).rstrip(b"=").decode()
record = "".join(f"{n},{digest(b)},{len(b)}\n" for n, b in files.items()) + "nonos_demo-1.0.dist-info/RECORD,,\n"
with zipfile.ZipFile(sys.argv[1], "w") as z:
    for n, b in files.items():
        z.writestr(n, b)
    z.writestr("nonos_demo-1.0.dist-info/RECORD", record)
PY

run() { PIP_CONFIG_FILE="$OUT/pip.conf" python3 -I "$PIP/pip" "$@"; }
# No index, no wheel: refused, and said so without a network attempt.
if run install --target "$WORK/t1" nonos-demo > "$WORK/none.log" 2>&1; then
	echo "pip_offline: installed with no wheel to install" >&2; exit 1
fi
grep -q "No matching distribution" "$WORK/none.log" || { cat "$WORK/none.log" >&2; exit 1; }
if grep -qiE "https?://" "$WORK/none.log"; then
	echo "pip_offline: pip named an index" >&2; exit 1
fi
run install --target "$WORK/t2" --find-links "$WORK/house" nonos-demo > "$WORK/one.log" 2>&1 ||
	{ cat "$WORK/one.log" >&2; exit 1; }
[ "$(PYTHONPATH="$WORK/t2" python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import nonos_demo; print(nonos_demo.VALUE)' "$WORK/t2")" = 42 ]
# A pure-Python sdist, built by the setuptools of the wheelhouse of OUT in
# the isolated build environment pip makes, still with no index.
mkdir -p "$WORK/sd/nonos_sdist-1.0/nonos_sdist"
printf '[build-system]\nrequires = ["setuptools"]\nbuild-backend = "setuptools.build_meta"\n[project]\nname = "nonos-sdist"\nversion = "1.0"\n' \
	> "$WORK/sd/nonos_sdist-1.0/pyproject.toml"
echo 'VALUE = 7' > "$WORK/sd/nonos_sdist-1.0/nonos_sdist/__init__.py"
tar -czf "$WORK/nonos_sdist-1.0.tar.gz" -C "$WORK/sd" nonos_sdist-1.0
run install --target "$WORK/t3" --find-links "$(dirname "$PIP")" "$WORK/nonos_sdist-1.0.tar.gz" > "$WORK/sdist.log" 2>&1 ||
	{ cat "$WORK/sdist.log" >&2; echo "pip_offline: the sdist did not build from the wheelhouse" >&2; exit 1; }
[ "$(python3 -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import nonos_sdist; print(nonos_sdist.VALUE)' "$WORK/t3")" = 7 ]
echo "pip_offline: $(basename "$PIP") offline: no index asked, a wheelhouse installs, an sdist builds"
