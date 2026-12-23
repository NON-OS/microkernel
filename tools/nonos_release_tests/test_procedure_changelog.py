# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""REL-3 passes the changelog only when it is the one of the version in
VERSION, titled for it, with its sections known and in order, something
added and the gaps said, and every link opening a file of the tree."""

import os
import random
import sys
import tempfile
import unittest
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "nonos-ci"))

from release_procedure import checks_changelog as cl, plan  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.step import BLOCKED, CHECK, FAILED, PASSED  # noqa: E402

GOOD = """# NØNOS 1.2.3

What this release is, in a paragraph; the details are in
[what is new](docs/new.md#top).

## Added

- **A thing.** It does this. [More](docs/thing.md)

## Changed

- Another thing, see <https://example.org/x> and [the site](https://example.org).

```
## Not a section: inside a fence
```

## Known gaps

- What is still missing.
"""
FILES = {"docs/new.md", "docs/thing.md"}


def faults(text, version="1.2.3", files=FILES):
    return cl.faults(text, version, lambda rel: rel in files)


class Faults(unittest.TestCase):
    def test_a_good_changelog_has_none(self):
        self.assertEqual(faults(GOOD), [])

    def test_the_title_names_the_version(self):
        self.assertEqual(faults(GOOD, version="1.2.4"), ["the first line is not '# NØNOS 1.2.4'"])
        self.assertEqual(faults(GOOD.replace("NØNOS", "NONOS")), [])
        self.assertIn("the first line is not '# NØNOS 1.2.3'", faults("\n" + GOOD))
        self.assertIn("the first line is not '# NØNOS 1.2.3'", faults(""))

    def test_an_unknown_section_is_named(self):
        self.assertEqual(faults(GOOD.replace("## Changed", "## Misc")),
                         ["section 'Misc' is not one of Added, Changed, Fixed, Removed, Known gaps"])

    def test_sections_out_of_order_or_twice(self):
        swapped = GOOD.replace("## Added", "## TMP").replace("## Changed", "## Added").replace("## TMP", "## Changed")
        self.assertEqual(faults(swapped), ["the sections are not in the order Added, Changed, Fixed, Removed, Known gaps"])
        self.assertEqual(faults(GOOD.replace("## Changed", "## Added")), ["a section comes twice"])

    def test_added_and_known_gaps_need_a_line(self):
        self.assertEqual(faults(GOOD.replace("- What is still missing.\n", "")), ["no line under 'Known gaps'"])
        no_added = GOOD.replace("## Added\n\n- **A thing.** It does this. [More](docs/thing.md)\n", "")
        self.assertEqual(faults(no_added), ["no line under 'Added'"])

    def test_a_link_that_opens_nothing_is_named(self):
        self.assertEqual(faults(GOOD, files={"docs/new.md"}), ["the link 'docs/thing.md' opens no file of the tree"])
        for bad in ("../x.md", "/etc/passwd", "docs/../docs/new.md"):
            self.assertEqual(faults(GOOD.replace("docs/thing.md", bad), files=FILES | {bad}),
                             [f"the link {bad!r} opens no file of the tree"])

    def test_web_links_and_anchors_are_not_files(self):
        self.assertEqual(cl.links(GOOD), ["docs/new.md", "docs/thing.md"])
        self.assertEqual(cl.links("[a](#here) [b](mailto:x) [c](https://e.org/a)"), [])

    def test_titled_and_reference_links_are_read(self):
        text = ('[a](docs/a.md "the a page") [b](<docs/b.md>) ![c](docs/c.png \'c\')\n'
                "[d][dee] [Dee Two][]\n\n[dee]: docs/d.md \"d\"\n[dee two]: <docs/e.md>\n")
        self.assertEqual(cl.links(text), ["docs/a.md", "docs/b.md", "docs/c.png", "docs/d.md", "docs/e.md"])
        self.assertEqual(cl.undefined(text), [])
        self.assertEqual(cl.undefined("[x][nowhere] [Gone][]"), ["nowhere", "Gone"])
        found = cl.faults(GOOD + "\n- see [it][gone] and [t](docs/none.md \"t\")\n", "0.9.4", lambda r: r != "docs/none.md")
        self.assertIn("the reference [gone] has no definition", found)
        self.assertIn("the link 'docs/none.md' opens no file of the tree", found)

    def test_a_link_that_cannot_be_read_is_a_fault(self):
        for bad in ("[a](no file.md)", "[a](<no file.md>)", '[a](docs/new.md "t \\" u")', "[a]()", "[a]( )"):
            found = faults(GOOD + f"\n- see {bad}\n")
            self.assertEqual(found, [f"the link {bad[3:]!r} cannot be read"], bad)
        self.assertEqual(cl.unread("[a](docs/new.md\n 'wrapped title') `[b]()`"), [])

    def test_html_links_and_images_are_read(self):
        text = '<a class="x" href="docs/a.md#top">a</a> <IMG src=docs/b.png> <a href=\'https://e.org/\'>e</a>'
        self.assertEqual(cl.links(text), ["docs/a.md", "docs/b.png"])
        self.assertEqual(faults(GOOD + '\n- <a href="docs/gone.md">g</a>\n'),
                         ["the link 'docs/gone.md' opens no file of the tree"])

    def test_code_spans_and_fences_show_links_and_are_none(self):
        text = ("`[a](docs/none.md)` and ``[b][x] `[c](y)` `` [real](docs/r.md)\n"
                "```\n[d](docs/none.md)\n[x]: docs/none.md\n```\n   ~~~md\n[e](z)\n   ~~~\n")
        self.assertEqual(cl.links(text), ["docs/r.md"])
        self.assertEqual(cl.undefined(text), [])

    def test_empty_failed_and_dead_changelogs_have_faults(self):
        self.assertTrue(cl.faults("", "0.9.4", lambda r: True))
        self.assertTrue(cl.faults("# NØNOS 0.9.4\n## Added\n## Known gaps\n", "0.9.4", lambda r: True))
        self.assertTrue(cl.faults(GOOD, "0.9.4", lambda r: False) or not cl.links(GOOD))

    def test_the_changelogs_of_this_tree_hold(self):
        for v in ("0.9.3", "0.9.4"):
            with open(os.path.join(ROOT, cl.name(v)), encoding="utf-8") as f:
                text = f.read()
            self.assertEqual(cl.faults(text, v, lambda rel: os.path.exists(os.path.join(ROOT, rel))), [], v)

    def test_fuzzed_text_gives_faults_never_an_error(self):
        rnd = random.Random(3)
        alphabet = list("#-[]()\n `~/.") + ["## ", "](", "```\n", "Added", "Known gaps", "docs/new.md"]
        for _ in range(3000):
            t = list(GOOD)
            for _ in range(rnd.randrange(1, 8)):
                t.insert(rnd.randrange(len(t) + 1), rnd.choice(alphabet))
            got = faults("".join(t))
            self.assertIsInstance(got, list)
            self.assertTrue(all(isinstance(l, str) for l in got))


class Step(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        for rel in FILES:
            os.makedirs(os.path.dirname(os.path.join(self.root, rel)), exist_ok=True)
            open(os.path.join(self.root, rel), "w").close()

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel, text):
        with open(os.path.join(self.root, rel), "w", encoding="utf-8") as f:
            f.write(text)

    def result(self):
        return cl.changelog(Ctx(self.root, self.root, SimpleNamespace()))

    def test_the_changelog_of_the_version_passes(self):
        self.write("VERSION", "1.2.3\n")
        self.write(cl.name("1.2.3"), GOOD)
        self.assertEqual(self.result().verdict, PASSED)

    def test_a_version_with_no_changelog_is_blocked(self):
        self.write("VERSION", "1.2.4\n")
        self.write(cl.name("1.2.3"), GOOD)
        r = self.result()
        self.assertEqual((r.verdict, r.lines), (BLOCKED, ["no CHANGELOG-1.2.4.md for the version in VERSION"]))

    def test_a_changelog_with_faults_fails(self):
        self.write("VERSION", "1.2.3\n")
        self.write(cl.name("1.2.3"), GOOD.replace("docs/thing.md", "docs/gone.md"))
        r = self.result()
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("docs/gone.md", r.lines[0])

    def test_a_version_that_is_not_one_fails(self):
        self.write("VERSION", "1.2.3/../../x\n")
        self.assertEqual(self.result().verdict, FAILED)
        os.remove(os.path.join(self.root, "VERSION"))
        self.assertEqual(self.result().verdict, FAILED)

    def test_the_step_serves_rel3_after_the_notes(self):
        ids = plan.ids()
        step = plan.STEPS[ids.index("changelog")]
        self.assertEqual((step.rows, step.kind), ("REL-3", CHECK))
        self.assertEqual(ids.index("changelog"), ids.index("notes") + 1)


if __name__ == "__main__":
    unittest.main()
