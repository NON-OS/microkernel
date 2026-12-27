# NONOS Operating System (AGPL-3.0-or-later)
"""nonos-ci/src_closure.py on small trees made for each case, and on this
tree with the cc-test list of 24 December put back."""

import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import src_closure  # noqa: E402

ROOT = os.path.dirname(HERE)
SH_HEAD = '#!/usr/bin/env bash\nHERE="$(cd "$(dirname "$0")" && pwd)"\nROOT="$(cd "$HERE/../.." && pwd)"\n'


def drv(name, paths, recipe):
    listed = " ".join(f'"{p}"' for p in paths)
    return f"""  {name} = pkgs.stdenv.mkDerivation {{
    name = "{name}";
    src = src.paths [ {listed} ];
    buildPhase = ''
{recipe}
    '';
  }};
"""


class Tree:
    def __init__(self, files):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        for path, text in files.items():
            full = os.path.join(self.root, path)
            os.makedirs(os.path.dirname(full), exist_ok=True)
            with open(full, "w") as f:
                f.write(text)

    def check(self):
        count, problems = src_closure.check(self.root)
        return problems

    def close(self):
        self.dir.cleanup()


class Case(unittest.TestCase):
    def tree(self, nix, **files):
        files = {k.replace("__", "/").replace("_DOT_", "."): v for k, v in files.items()}
        files["tools/nix/a.nix"] = "{ pkgs, src }:\n{\n" + nix + "}\n"
        t = Tree(files)
        self.addCleanup(t.close)
        return t

    def only(self, problems, *needles):
        self.assertEqual(len(problems), 1, problems)
        for n in needles:
            self.assertIn(n, problems[0])


class PythonImports(Case):
    FILES = {
        "userland/a/build.sh": SH_HEAD + '(cd "$ROOT/tools" && python3 -m pa "$1")\n',
        "tools/pa/__init__.py": "",
        "tools/pa/__main__.py": "import os\nfrom pb.x import y\nfrom . import own\n",
        "tools/pa/own.py": "",
        "tools/pb/__init__.py": "",
        "tools/pb/x.py": "y = 1\n",
    }

    def test_an_import_outside_the_list_is_named_with_its_importer(self):
        t = Tree({**self.FILES, "tools/nix/a.nix": "{\n" + drv("d-py", ["userland/a", "tools/pa"],
                                                              "bash userland/a/build.sh out") + "}\n"})
        self.addCleanup(t.close)
        problems = t.check()
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(all("d-py" in p and "tools/pa/__main__.py reaches it" in p for p in problems), problems)
        self.assertEqual({re.search(r": (\S+) is not in its src", p).group(1) for p in problems},
                         {"tools/pb/__init__.py", "tools/pb/x.py"})

    def test_the_whole_closure_listed_is_clean(self):
        t = Tree({**self.FILES, "tools/nix/a.nix": "{\n" + drv("d-py", ["userland/a", "tools/pa", "tools/pb"],
                                                              "bash userland/a/build.sh out") + "}\n"})
        self.addCleanup(t.close)
        self.assertEqual(t.check(), [])

    def test_a_function_that_wraps_python_m_is_followed(self):
        t = Tree({**self.FILES,
                  "userland/a/build.sh": SH_HEAD + 'py() { (cd "$ROOT/tools" && python3 -m "$@"); }\npy pa.own x\npy pb.x\n',
                  "tools/nix/a.nix": "{\n" + drv("d-wrap", ["userland/a", "tools/pa"], "bash userland/a/build.sh") + "}\n"})
        self.addCleanup(t.close)
        problems = t.check()
        self.assertIn("tools/pb/x.py", " ".join(problems))
        self.assertTrue(all("userland/a/build.sh reaches it" in p for p in problems), problems)


class Shell(Case):
    def test_a_script_run_and_one_sourced_from_beside_and_from_the_root(self):
        t = self.tree(drv("d-sh", ["userland/a"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'bash "$HERE/../b/run.sh" x\n. "$ROOT/lib/common.sh"\n',
            "userland__b__run_DOT_sh": "#!/bin/sh\n",
            "lib__common_DOT_sh": "true\n",
        })
        problems = t.check()
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("userland/b/run.sh is not in its src (userland/a/build.sh reaches it)", problems[1])
        self.assertIn("lib/common.sh is not in its src (userland/a/build.sh reaches it)", problems[0])

    def test_a_file_named_under_root_is_followed_through_scripts(self):
        t = self.tree(drv("d-root", ["userland/a", "userland/b"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'bash "$HERE/../b/run.sh"\n',
            "userland__b__run_DOT_sh": SH_HEAD + 'cp "$ROOT/conf/pins.txt" "$1"\n',
            "conf__pins_DOT_txt": "x\n",
        })
        self.only(t.check(), "d-root", "conf/pins.txt is not in its src (userland/b/run.sh reaches it)")

    def test_comments_writes_and_markdown_are_not_reads(self):
        t = self.tree(drv("d-quiet", ["userland/a"], "# bash userland/b/run.sh\nbash userland/a/build.sh > userland/c/out.txt"), **{
            "userland__a__build_DOT_sh": SH_HEAD + '# see "$ROOT/lib/common.sh"\necho x > "$ROOT/lib/common.sh"\n'
                                         'echo "read $ROOT/docs/x.md"\ncp "$HERE/build.sh" "$ROOT/lib/kept.sh"\n',
            "lib__kept_DOT_sh": "",
            "userland__b__run_DOT_sh": "", "userland__c__out_DOT_txt": "", "lib__common_DOT_sh": "", "docs__x_DOT_md": "",
        })
        self.assertEqual(t.check(), [])

    def test_a_file_a_script_names_from_the_root_but_not_a_directory(self):
        t = self.tree(drv("d-bare", ["userland/a"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'cd "$ROOT"\ncat userland/b/data.txt\n'
                                         'echo "build userland/c first" >&2\n',
            "userland__b__data_DOT_txt": "", "userland__c__x": "",
        })
        self.only(t.check(), "userland/b/data.txt is not in its src (userland/a/build.sh reaches it)")

    def test_a_path_a_variable_fills_needs_one_of_its_files(self):
        files = {"userland__a__build_DOT_sh": SH_HEAD + 'cat "$ROOT/conf/$ARCH.json"\n',
                 "conf__x86_64_DOT_json": "{}", "conf__aarch64_DOT_json": "{}"}
        one = self.tree(drv("d-one", ["userland/a", "conf/x86_64.json"], "bash userland/a/build.sh"), **files)
        self.assertEqual(one.check(), [])
        none = self.tree(drv("d-none", ["userland/a"], "bash userland/a/build.sh"), **files)
        self.only(none.check(), "d-none", "conf/*.json is not in its src")

    def test_a_loop_variable_names_no_file(self):
        t = self.tree(drv("d-loop", ["userland/a"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'for p in a.patch; do patch < "$HERE/$p"; done\n',
            "userland__a__a_DOT_patch": "", "userland__a__extra_DOT_sh": SH_HEAD + 'cat "$ROOT/conf/x"\n',
            "conf__x": "",
        })
        self.assertEqual(t.check(), [])


class CAndRust(Case):
    def test_a_relative_include_of_c(self):
        t = self.tree(drv("d-c", ["userland/a"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'cc -c "$HERE/m.c"\n',
            "userland__a__m_DOT_c": '#include <stdio.h>\n#include "../c/u.h"\n',
            "userland__c__u_DOT_h": "",
        })
        self.only(t.check(), "userland/c/u.h is not in its src (userland/a/m.c reaches it)")

    def test_include_str_path_and_path_dependencies_of_rust(self):
        t = self.tree(drv("d-rs", ["userland/a", "userland/k"], "bash userland/a/build.sh"), **{
            "userland__a__build_DOT_sh": SH_HEAD + 'cargo build --manifest-path "$ROOT/userland/k/Cargo.toml"\n'
                                         'rustc "$HERE/m.rs"\n',
            "userland__a__m_DOT_rs": 'const T: &str = include_str!("../data/t.txt");\n#[path = "../more/x.rs"]\nmod x;\n',
            "userland__data__t_DOT_txt": "", "userland__more__x_DOT_rs": "",
            "userland__k__Cargo_DOT_toml": '[package]\nname = "k"\nbuild = "../kb/build.rs"\n[dependencies]\nd = { path = "../dep" }\n',
            "userland__kb__build_DOT_rs": "fn main() {}\n",
            "userland__dep__Cargo_DOT_toml": '[package]\nname = "d"\n',
        })
        got = {re.search(r": (\S+) is not in its src", p).group(1) for p in t.check()}
        self.assertEqual(got, {"userland/data/t.txt", "userland/more/x.rs", "userland/kb/build.rs",
                               "userland/dep/Cargo.toml"})


class NixShapes(Case):
    def test_a_listed_path_the_tree_does_not_hold(self):
        t = self.tree(drv("d-gone", ["userland/a", "userland/gone"], "true"), userland__a__x="")
        self.only(t.check(), "d-gone", "lists userland/gone, which the tree does not hold")

    def test_an_inline_path_is_its_own_unit(self):
        nix = '  x = pkgs.runCommand "outer" { } \'\'\n    bash ${src.paths [ "tools/x.sh" ]}/tools/x.sh\n  \'\';\n'
        t = self.tree(nix, tools__x_DOT_sh=SH_HEAD.replace("../..", "..") + 'bash "$HERE/y.sh"\n', tools__y_DOT_sh="")
        self.only(t.check(), "outer (inline)", "tools/y.sh is not in its src (tools/x.sh reaches it)")

    def test_a_list_by_name_and_a_list_joined(self):
        nix = ('  paths = [ "userland/a" ];\n  start = \'\'\n    bash userland/a/build.sh\n  \'\';\n'
               '  one = pkgs.stdenv.mkDerivation {\n    name = "d-one";\n    src = src.paths paths;\n'
               '    buildPhase = start;\n  };\n'
               '  two = pkgs.stdenv.mkDerivation {\n    name = "d-two";\n    src = src.paths (paths ++ [ "userland/b" ]);\n'
               '    buildPhase = start + \'\'\n      true\n    \'\';\n  };\n')
        t = self.tree(nix, userland__a__build_DOT_sh=SH_HEAD + 'bash "$HERE/../b/run.sh"\n', userland__b__run_DOT_sh="")
        self.only(t.check(), "d-one", "userland/b/run.sh")

    def test_a_let_bound_list_is_held_to_the_recipe_that_copies_it(self):
        nix = ('  link = let\n      tree = src.paths ([ "tools/l.sh" ]);\n    in\n'
               '    pkgs.runCommand "d-let" { } \'\'\n      cp -r ${tree} t && cd t\n      bash tools/l.sh\n    \'\';\n')
        t = self.tree(nix, tools__l_DOT_sh=SH_HEAD.replace("../..", "..") + 'cat "$ROOT/conf/k"\n', conf__k="")
        self.only(t.check(), "d-let", "conf/k is not in its src (tools/l.sh reaches it)")

    def test_an_excused_file_is_excused_for_its_derivations_alone(self):
        files = {"userland__a__build_DOT_sh": SH_HEAD + 'x --target "$ROOT/userland/aarch64-nonos-user.json"\n',
                 "userland__aarch64-nonos-user_DOT_json": "{}"}
        self.assertEqual(self.tree(drv("nonos-upstream-x", ["userland/a"], "bash userland/a/build.sh"), **files).check(), [])
        self.only(self.tree(drv("other", ["userland/a"], "bash userland/a/build.sh"), **files).check(),
                  "userland/aarch64-nonos-user.json")


SRC_NIX = """{ lib }:
let
  set = name: files: files;
in
{
  kit = set "kit" (fs.unions [
    (at "tools/kit-build")
    (at "conf/kit.config")
  ]);
  userlandScripts = name: files: set "linux-${name}" (fs.unions ([
    (at "tools/drive")
    (at "tools/progs/${name}.sh")
  ] ++ map at files));
}
"""
USERLAND_NIX = """{ pkgs, src }:
let
  crate = name: pin: lock: {
    pins = [ pin ];
    files = [ "tools/progs/lib/crate.sh" "tools/nix/locks/${baseNameOf lock}" ];
  };
  recipes = {
    lua.pins = [ "lua" ];
    nano = {
      pins = [ "nano" ];
      files = [ "tools/progs/lib/term.sh" ];
    };
    rg = crate "rg" "ripgrep" ./locks/rg.lock;
  };
  program =
    name:
    pkgs.stdenv.mkDerivation {
      name = "nonos-linux-${name}";
      src = src.userlandScripts name r.files;
      buildPhase = ''
        cp ${pins} tools/nix/sources.txt
        sh tools/drive ${name} $out
      '';
    };
  kit = pkgs.stdenv.mkDerivation {
    name = "nonos-kit";
    src = src.kit;
    buildPhase = ''
      bash tools/kit-build
    '';
  };
in { }
"""
DRIVE = '#!/bin/sh\nroot=$(cd "$(dirname "$0")/.." && pwd)\ncat "$root/tools/nix/sources.txt"\n. "$root/tools/progs/$1.sh"\n'


class SrcHelpers(unittest.TestCase):
    def make(self, **extra):
        files = {
            "tools/nix/src.nix": SRC_NIX, "tools/nix/userland.nix": USERLAND_NIX,
            "tools/nix/sources.txt": "", "tools/drive": DRIVE,
            "tools/progs/lua.sh": "true\n",
            "tools/progs/nano.sh": '. "$root/tools/progs/lib/term.sh"\n',
            "tools/progs/rg.sh": '. "$root/tools/progs/lib/crate.sh"\ncat "$root/tools/nix/locks/rg.lock"\n',
            "tools/progs/lib/term.sh": "", "tools/progs/lib/crate.sh": "", "tools/nix/locks/rg.lock": "",
            "tools/kit-build": SH_HEAD.replace("../..", "..") + 'cp "$ROOT/conf/kit.config" .config\n',
            "conf/kit.config": "",
        }
        files.update(extra)
        t = Tree(files)
        self.addCleanup(t.close)
        return t

    def test_each_program_and_the_fixed_list_see_what_they_run(self):
        t = self.make()
        count, problems = src_closure.check(t.root)
        self.assertEqual(problems, [])
        self.assertEqual(count, 4)

    def test_a_program_whose_recipe_lost_a_file(self):
        t = self.make(**{"tools/nix/userland.nix": USERLAND_NIX.replace('files = [ "tools/progs/lib/term.sh" ];', "")})
        self.assertEqual(t.check(), [
            "tools/nix/userland.nix:19 nonos-linux-nano: tools/progs/lib/term.sh is not in its src "
            "(tools/progs/nano.sh reaches it)"])

    def test_a_fixed_list_short_of_a_file(self):
        t = self.make(**{"tools/nix/src.nix": SRC_NIX.replace('    (at "conf/kit.config")\n', "")})
        problems = t.check()
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("nonos-kit: conf/kit.config is not in its src (tools/kit-build reaches it)", problems[0])

    def test_a_file_the_recipe_writes_is_there_for_the_run(self):
        t = self.make(**{"tools/nix/userland.nix": USERLAND_NIX.replace("        cp ${pins} tools/nix/sources.txt\n", "")})
        problems = t.check()
        self.assertEqual(len(problems), 3, problems)
        self.assertTrue(all("tools/nix/sources.txt is not in its src (tools/drive reaches it)" in p for p in problems))


class ThisTree(unittest.TestCase):
    def test_this_tree_is_clean(self):
        count, problems = src_closure.check(ROOT)
        self.assertEqual(problems, [])
        self.assertGreater(count, 30)

    def test_a_userland_program_short_of_its_library_is_caught(self):
        nix = "tools/nix/userland.nix"
        with open(os.path.join(ROOT, nix)) as f:
            text = f.read()
        nano = text.index("    nano = {")
        cut = text[:nano] + text[nano:].replace('files = [ "tools/linux-userland/lib/terminal.sh" ];', "", 1)
        self.assertNotEqual(cut, text)
        _, problems = src_closure.check(ROOT, {nix: cut})
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("nonos-linux-nano: tools/linux-userland/lib/terminal.sh is not in its src", problems[0])

    def test_a_cc_test_list_without_nonos_rustc_is_caught(self):
        nix = "tools/nix/capsules.nix"
        with open(os.path.join(ROOT, nix)) as f:
            text = f.read()
        old = text.replace('"tools/nonos_rustc" "tools/nonos-native-check"', '"tools/nonos-native-check"', 1)
        self.assertNotEqual(old, text)
        _, problems = src_closure.check(ROOT, {nix: old})
        self.assertTrue(problems)
        self.assertTrue(all("nonos-upstream-cc-test" in p for p in problems), problems)
        self.assertIn("tools/nonos_rustc/prune.py is not in its src (tools/nonos_llvm/pack.py reaches it)",
                      "\n".join(problems))


if __name__ == "__main__":
    unittest.main()
