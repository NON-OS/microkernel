# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development probe in the tree (dev_probe_rules.py): exactly one --dev
call, on the cc-test line, and the probe and its directory named by the dev
list alone, never by a release list. Each rule is run on the tree and on the
tree with a planted change it must refuse."""

import json
import unittest

from nonos_llvm import dev_probe_calls as calls
from nonos_llvm import dev_probe_rules as rules

# Release lists a probe must never reach: the shipped image, the unsealed
# baseline, the sysroot install of the C library, the capsule catalogue.
RELEASE = ("tools/nix/image.nix", "scripts/release_trust_lists.py", "userland/nonos_musl/build.sh",
           "tools/nix/capsules.json")
WASM = "userland/nonos_wasm/build.sh"
CC_TEST = 'bash "$CHECK" program x86_64 "$B/bin/cc-test" "$MUSL" --dev'
# A second call, each in a form of the shell: a plain line, a test, a
# negation, a variable set for the call, a continued line, the check under
# another name, --dev from a variable, a run from Python.
SECOND = (
    'bash "$CHECK" program x86_64 "$B/bin/clang" "$MUSL" --dev\n',
    'bash tools/nonos-native-check program x86_64 out/x target/nonos_musl --dev\n',
    'if bash "$CHECK" program x86_64 out/x m --dev; then :; fi\n',
    '! bash "$CHECK" program x86_64 out/x m --dev\n',
    'x=1 bash "$CHECK" program x86_64 out/x m --dev\n',
    'bash "$CHECK" program x86_64 "$B/bin/clang" \\\n\t"$MUSL" --dev\n',
    'NC=tools/nonos-native-check; bash "$NC" program x86_64 out/x m --dev\n',
    'DEV=--dev\nbash "$CHECK" program x86_64 out/x m $DEV\n',
    'run(["bash", CHECK, "program", "x86_64", exe, musl,\n     "--dev"])\n',
)


class DevProbe(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files = rules.tree(RELEASE + (WASM,))

    def planted(self, path, text):
        return {**self.files, path: self.files.get(path, "") + text}

    def build(self, *changes):
        text = self.files[rules.BUILD]
        for old, new in changes:
            self.assertEqual(text.count(old), 1, old)
            text = text.replace(old, new)
        return {**self.files, rules.BUILD: text}

    def test_one_dev_call_on_the_cc_test_line(self):
        self.assertEqual(calls.call_problems(self.files), [])
        (path, line), = calls.dev_calls(self.files)
        self.assertEqual(path, rules.BUILD)
        self.assertTrue(line.startswith(CC_TEST + " "), line)

    def test_a_second_dev_call_is_refused_in_every_form(self):
        for text in SECOND:
            for path in (rules.BUILD, WASM, "tools/nonos_go/run_check.py"):
                self.assertTrue(calls.call_problems(self.planted(path, text)), f"{path}: {text}")

    def test_the_call_moved_off_the_cc_test_line_is_refused(self):
        self.assertTrue(calls.call_problems(self.build(('"$MUSL" --dev', '"$MUSL"'))))
        moved = self.build(('"$MUSL" --dev', '"$MUSL"'))
        moved[rules.BUILD] += 'bash "$CHECK" program x86_64 "$B/bin/clang" "$MUSL" --dev > "$OUT/clang.native"\n'
        self.assertEqual(len(calls.dev_calls(moved)), 1)
        self.assertTrue(calls.call_problems(moved))
        twice = self.build(('"$MUSL" --dev >', '"$MUSL" --dev --dev >'))
        self.assertTrue(calls.call_problems(twice))

    def test_the_call_to_another_check_is_refused(self):
        self.assertTrue(calls.call_problems(self.build((calls.CHECK_SET, 'CHECK="$ROOT/tools/other-check"'))))
        self.assertTrue(calls.call_problems(self.planted(rules.BUILD, "CHECK=true\n")))

    def test_another_tool_named_dev_is_held_to_its_line(self):
        for path, line in calls.OTHER:
            self.assertIn(line, self.files[path])
            files = {**self.files, path: self.files[path].replace(line, line.replace("--dev", "--dev --x", 1))}
            self.assertTrue(calls.call_problems(files), path)

    def test_only_the_dev_list_names_the_probe(self):
        self.assertEqual(rules.list_problems(self.files), [])
        for path in rules.DEV:
            text = self.files.get(path, "")
            self.assertTrue(rules.PROBE in text or "dev/" in text, f"{path} is in the dev list and names no probe")

    def test_the_probe_in_a_release_list_is_refused(self):
        texts = ("  # nonos_dev_probe.o\n", "# nonos_dev_probe\n", 'cp dev/nonos_dev_probe.o "$SYSROOT/lib"\n',
                 ' "nonos_dev_probe" ')
        for path, text in zip(RELEASE, texts):
            self.assertIn(path, self.files)
            self.assertTrue(rules.list_problems(self.planted(path, text)), path)

    def test_its_directory_in_a_release_list_is_refused(self):
        build = "userland/nonos_musl/build.sh"
        for text in ('cp "$OUT"/dev/*.o "$SYSROOT/lib/"\n', 'cp -R "$OUT/dev" "$SYSROOT/"\n',
                     'cp dev/*.o "$SYSROOT/lib/"\n', 'cp -R "$SRC/dev/." "$SYSROOT/include/"\n'):
            self.assertTrue(rules.list_problems(self.planted(build, text)), text)
        for path in ("tools/nix/image.nix", WASM):
            for text in ('  "${NONOS_MUSL}/dev"\n', 'cp "$MUSL"/dev/*.o lib/\n', "target/nonos_musl/dev/x.o\n"):
                self.assertTrue(rules.list_problems(self.planted(path, text)), f"{path}: {text}")

    def test_the_one_program_that_links_it_is_development_only(self):
        entries = json.loads(self.files["tools/nix/capsules.json"])
        self.assertEqual([e.get("dev_only") for e in entries if e["slug"] == "cc-test"], [True])
        links = [p for p, t in self.files.items() if "nonos_dev_probe.o" in t and p.endswith("CMakeLists.txt")]
        self.assertEqual(links, ["userland/nonos_llvm/cc/CMakeLists.txt"])


if __name__ == "__main__":
    unittest.main()
