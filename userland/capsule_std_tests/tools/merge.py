"""Merge library/std/tests (upstream) into one test crate root, tests/all.rs.

Each integration-test file becomes a module; crate-level #![feature] and
#![cfg_attr(..)] attributes move to the root, where Rust requires them; dir
tests (sync, floats, thread_local) keep their layout as mod.rs modules; and
`mod common;` points at the shared helpers. pipe_subprocess (harness = false,
its own main) is left out and run on its own.
usage: merge_std_tests.py <tests dir>
"""
import os, re, sys

T = sys.argv[1]
SKIP = {"pipe_subprocess.rs"}
root_attrs, mods = [], []

def take_inner(src):
    """Split crate-level feature/cfg_attr attributes from the rest."""
    out, i, kept = [], 0, []
    while True:
        m = re.search(r"^#!\[(feature|cfg_attr)\(", src[i:], re.M)
        if not m:
            break
        start = i + m.start()
        depth, j = 0, start + 2
        while True:
            c = src[j]
            if c == "[": depth += 1
            elif c == "]":
                depth -= 1
                if depth == 0: break
            j += 1
        attr = src[start:j + 1]
        line_end = src.find("\n", j)
        line_end = len(src) if line_end < 0 else line_end
        tail = src[j + 1:line_end]  # a trailing // comment
        out.append(attr)
        src = src[:start] + src[line_end:]
        i = start
    return out, src

# The ports, each the expectation of a test taught about NONOS or about the
# merged layout, never a change to what it checks:
# - path.rs: NONOS paths are '/'-separated, as unix and wasi are, so the
#   push and set_file_name expectations take NONOS (target_vendor "nonos")
#   beside wasi, as upstream lists each target whose paths use '/';
# - type-name-unsized.rs: the name of a type starts with its module path, which
#   in the merged crate is that of this module, not a crate named after the file.
PORTS = {
    "path.rs": [(r'cfg!\(target_os = "wasi"\)', 'cfg!(any(target_os = "wasi", target_vendor = "nonos"))')],
    "type-name-unsized.rs": [
        (r'"<type_name_unsized::([^"]*)"', r'concat!("<", module_path!(), "::\1")'),
        (r'"type_name_unsized::([^"]*)"', r'concat!(module_path!(), "::\1")'),
    ],
}


def port(name, src):
    for pattern, to in PORTS.get(name, []):
        src, n = re.subn(pattern, to, src)
        if n == 0:
            sys.exit(f"{name}: the port {pattern!r} matched nothing; the upstream test moved")
    return src


for name in sorted(os.listdir(T)):
    p = os.path.join(T, name)
    if name in SKIP or name == "all.rs" or name == "common":
        continue
    if os.path.isdir(p):
        lib = os.path.join(p, "lib.rs")
        if not os.path.exists(lib):
            continue
        os.rename(lib, os.path.join(p, "mod.rs"))
        target, path = os.path.join(p, "mod.rs"), f"{name}/mod.rs"
    elif name.endswith(".rs"):
        target, path = p, name
    else:
        continue
    src = open(target).read()
    attrs, src = take_inner(src)
    root_attrs += attrs
    src = re.sub(r"^mod common;", '#[path = "common/mod.rs"]\nmod common;', src, flags=re.M)
    src = port(name, src)
    open(target, "w").write(src)
    ident = re.sub(r"\W", "_", os.path.splitext(name)[0])
    mods.append(f'#[path = "{path}"]\nmod {ident};')

seen, uniq = set(), []
for a in root_attrs:
    if a not in seen:
        seen.add(a); uniq.append(a)
root = "\n".join(uniq + [
    "#![feature(sync_poison_mod)]",
    "#![feature(custom_test_frameworks, test)]",
    "#![test_runner(crate::runner)]",
    "#![allow(internal_features, stable_features, unused_features)]",
    "",
    "extern crate test;",
    "",
    "// The helpers the sync tests reach as crate::common.",
    '#[path = "common/mod.rs"]',
    "#[allow(dead_code)]",
    "mod common;",
    "",
    "// libtest's own runner, after the file store answers: init starts this",
    "// capsule before the file service, and every spawned test reads its",
    "// program from the store.",
    "fn runner(tests: &[&test::TestDescAndFn]) {",
    "    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);",
    "    while std::fs::metadata(\"/capsules\").is_err() && std::time::Instant::now() < deadline {",
    "        std::thread::sleep(std::time::Duration::from_millis(250));",
    "    }",
    "    // Built with panic=unwind: libtest catches each test's panic in this",
    "    // process, as on any unwinding platform, and the tests that unwind or",
    "    // catch a panic themselves run instead of being skipped.",
    "    test::test_main_static(tests);",
    "}",
    "",
] + mods) + "\n"
open(os.path.join(T, "all.rs"), "w").write(root)
print(f"{len(mods)} modules, {len(uniq)} root attributes")
