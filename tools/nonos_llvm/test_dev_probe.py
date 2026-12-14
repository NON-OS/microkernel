# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development probe in the tree (dev_probe_rules.py): exactly one --dev
call, on the cc-test line, and the probe named by the dev list alone, never
by a release list. Each rule is run on the tree and on the tree with a
planted change it must refuse."""

import json
import unittest

from nonos_llvm import dev_probe_rules as rules

# Release lists a probe must never reach: the shipped image, the unsealed
# baseline, the sysroot install of the C library, the capsule catalogue.
RELEASE = ("tools/nix/image.nix", "scripts/release_trust_lists.py", "userland/nonos_musl/build.sh",
           "tools/nix/capsules.json")


class DevProbe(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files = rules.tree(RELEASE + ("userland/nonos_wasm/build.sh",))

    def planted(self, path, text):
        return {**self.files, path: self.files.get(path, "") + text}

    def test_one_dev_call_on_the_cc_test_line(self):
        self.assertEqual(rules.call_problems(self.files), [])
        (path, line), = rules.dev_calls(self.files)
        self.assertEqual(path, rules.BUILD)
        self.assertIn('program x86_64 "$B/bin/cc-test" "$MUSL" --dev', line)

    def test_a_second_dev_call_is_refused(self):
        clang = 'bash "$CHECK" program x86_64 "$B/bin/clang" "$MUSL" --dev\n'
        self.assertTrue(rules.call_problems(self.planted(rules.BUILD, clang)))
        other = 'bash tools/nonos-native-check program x86_64 out/x target/nonos_musl --dev\n'
        self.assertTrue(rules.call_problems(self.planted("userland/nonos_wasm/build.sh", other)))

    def test_the_cc_test_line_without_dev_is_refused(self):
        text = self.files[rules.BUILD].replace('"$MUSL" --dev', '"$MUSL"')
        self.assertNotEqual(text, self.files[rules.BUILD])
        self.assertTrue(rules.call_problems({**self.files, rules.BUILD: text}))

    def test_only_the_dev_list_names_the_probe(self):
        self.assertEqual(rules.list_problems(self.files), [])
        for path in rules.DEV:
            self.assertIn(rules.PROBE, self.files.get(path, ""), f"{path} is in the dev list and names no probe")

    def test_the_probe_in_a_release_list_is_refused(self):
        texts = ("  # nonos_dev_probe.o\n", "# nonos_dev_probe\n", 'cp dev/nonos_dev_probe.o "$SYSROOT/lib"\n',
                 ' "nonos_dev_probe" ')
        for path, text in zip(RELEASE, texts):
            self.assertIn(path, self.files)
            self.assertTrue(rules.list_problems(self.planted(path, text)), path)

    def test_the_one_program_that_links_it_is_development_only(self):
        entries = json.loads(self.files["tools/nix/capsules.json"])
        self.assertEqual([e.get("dev_only") for e in entries if e["slug"] == "cc-test"], [True])
        links = [p for p, t in self.files.items() if "nonos_dev_probe.o" in t and p.endswith("CMakeLists.txt")]
        self.assertEqual(links, ["userland/nonos_llvm/cc/CMakeLists.txt"])


if __name__ == "__main__":
    unittest.main()
