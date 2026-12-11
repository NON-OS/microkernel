"""build-details.json (PEP 739) for NONOS: build_details.py HEADER SRC DST ARCH.

SRC is the file the CPython build wrote, HEADER the patchlevel.h of the tree
built. The version comes from HEADER, not from the python running the
generator, the platform is nonos-ARCH, and the entries naming what NONOS
does not install go. build.sh says why.
"""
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
