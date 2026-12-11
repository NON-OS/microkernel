"""The CPython test suite as one zip: tests_zip.py LIB OUT.

Lib/test under LIB, without compiled files, each entry with one fixed time
and mode, so the same source gives the same zip. build.sh runs it with the
python of the build machine.
"""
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
