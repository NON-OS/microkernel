# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The inspector on files made here byte by byte: an ELF64 with a gate and
its callers, one with a syscall of its own, wrong and cut files; the calls
read from a listing; the rights set against a manifest; and the command
with the llvm-objdump of the pinned toolchain, or the words that say it is
missing."""

import io
import json
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_inspect import __main__ as cli
from nonos_inspect import calls, disasm, elf, rights

ROOT = Path(__file__).resolve().parents[2]
BASE = 0x1000
MMAP, MDBG, MSVL = 0x50414D4D, 0x4742444D, 0x4C56534D


def call(at, target):
    return b"\xe8" + struct.pack("<i", target - (at + 5))


def code():
    """A gate at BASE (mov rax, rdi; syscall; ret) and its callers at BASE+0x10:
    MMAP and MDBG as immediates, one tag from esi; then a syscall of its own
    with MSVL in eax."""
    out = bytearray(b"\x48\x89\xf8\x0f\x05\xc3")
    out += b"\xcc" * (0x10 - len(out))
    for load in (b"\xbf" + struct.pack("<I", MMAP), b"\xbf" + struct.pack("<I", MDBG), b"\x89\xf7"):
        out += load
        out += call(BASE + len(out), BASE)
    out += b"\xb8" + struct.pack("<I", MSVL) + b"\x0f\x05\xc3"
    return bytes(out)


def image(text=None, flags=5, relro=False, now=False, machine=62):
    """An ELF64 shared object with one loaded segment holding .text at BASE."""
    text = code() if text is None else text
    shstr = b"\0.text\0.shstrtab\0.dynamic\0"
    dyn = struct.pack("<qQ", 30, 8) + struct.pack("<qQ", 0, 0) if now else b""
    phnum = 1 + bool(relro) + bool(dyn)
    head = 64 + 56 * phnum
    text_off = 0x100
    dyn_off = text_off + len(text)
    str_off = dyn_off + len(dyn)
    sh_off = (str_off + len(shstr) + 7) & ~7
    shnum = 3 + bool(dyn)
    out = bytearray(b"\x7fELF\x02\x01\x01" + b"\0" * 9)
    out += struct.pack("<HHIQQQIHHHHHH", 3, machine, 1, BASE, 64, sh_off, 0, 64, 56, phnum, 64, shnum, 2)
    out += struct.pack("<IIQQQQQQ", 1, flags, text_off, BASE, BASE, len(text) + len(dyn), len(text) + len(dyn), 0x1000)
    if relro:
        out += struct.pack("<IIQQQQQQ", 0x6474E552, 4, text_off, BASE, BASE, len(text), len(text), 1)
    if dyn:
        out += struct.pack("<IIQQQQQQ", 2, 6, dyn_off, BASE + len(text), BASE + len(text), len(dyn), len(dyn), 8)
    assert len(out) == head
    out += b"\0" * (text_off - len(out)) + text + dyn + shstr
    out += b"\0" * (sh_off - len(out))
    out += b"\0" * 64
    out += struct.pack("<IIQQQQIIQQ", 1, 1, 6, BASE, text_off, len(text), 0, 0, 16, 0)
    out += struct.pack("<IIQQQQIIQQ", 7, 3, 0, 0, str_off, len(shstr), 0, 0, 1, 0)
    if dyn:
        out += struct.pack("<IIQQQQIIQQ", 17, 6, 3, BASE + len(text), dyn_off, len(dyn), 0, 0, 8, 16)
    return bytes(out)


# The listing llvm-objdump -d -M intel prints for code(), written out by hand.
LISTING = """
    1000: 48 89 f8                     \tmov\trax, rdi
    1003: 0f 05                        \tsyscall
    1005: c3                           \tret
    1006: cc                           \tint3
    1010: bf 4d 4d 41 50               \tmov\tedi, 0x50414d4d
    1015: e8 e6 ff ff ff               \tcall\t0x1000 <.text>
    101a: bf 4d 44 42 47               \tmov\tedi, 0x4742444d
    101f: e8 dc ff ff ff               \tcall\t0x1000 <.text>
    1024: 89 f7                        \tmov\tedi, esi
    1026: e8 d5 ff ff ff               \tcall\t0x1000 <.text>
    102b: b8 4d 53 56 4c               \tmov\teax, 0x4c56534d
    1030: 0f 05                        \tsyscall
    1032: c3                           \tret
"""


def mk(folder, required, optional=0):
    path = Path(folder) / "Capsule.mk"
    path.write_text(f"CAPSULE_BIN_NAME := made\nCAPSULE_REQUIRED_CAPS := {required:#x}\nCAPSULE_OPTIONAL_CAPS := {optional:#x}\n", encoding="utf-8")
    return path


class Elf(unittest.TestCase):
    def test_header_segments_sections_and_sum(self):
        data = image()
        e = elf.read(data)
        self.assertEqual((e.machine, e.kind, e.entry, e.size), ("x86_64", 3, BASE, len(data)))
        self.assertEqual([s.name for s in e.sections], ["", ".text", ".shstrtab"])
        self.assertEqual((e.section(".text").addr, e.section(".text").size, e.section(".text").mode), (BASE, len(code()), "r-x"))
        self.assertEqual([p.mode for p in e.segments], ["r-x"])
        self.assertEqual(len(e.sha256), 64)
        self.assertEqual(e.at(BASE + 0x12), (e.section(".text"), 0x12))
        self.assertEqual(e.file_offset(BASE + 2), 0x102)

    def test_wx_and_relro_are_read_from_the_segments_and_the_dynamic_flags(self):
        self.assertEqual((elf.read(image()).wx, elf.read(image()).relro), ([], "none"))
        self.assertEqual(len(elf.read(image(flags=7)).wx), 1)
        self.assertEqual(elf.read(image(relro=True)).relro, "partial")
        self.assertEqual(elf.read(image(relro=True, now=True)).relro, "full")

    def test_a_file_that_is_no_elf_this_reads_says_why(self):
        data = image()
        for bad, why in ((b"MZ" + data[2:], "magic"), (data[:4] + b"\x01" + data[5:], "64-bit"), (data[:5] + b"\x02" + data[6:], "little"),
                         (image(machine=3), "machine 3"), (b"", "magic")):
            with self.assertRaises(elf.ElfError) as e:
                elf.read(bad)
            self.assertIn(why, str(e.exception))

    def test_a_segment_longer_than_the_file_is_refused(self):
        data = bytearray(image())
        struct.pack_into("<Q", data, 64 + 32, len(data) * 2)        # filesz of the loaded segment
        with self.assertRaises(elf.ElfError) as e:
            elf.read(bytes(data))
        self.assertIn("segment 0", str(e.exception))

    def test_a_cut_file_is_refused_at_every_length(self):
        data = image()
        for n in range(len(data)):
            with self.assertRaises(elf.ElfError, msg=n):
                elf.read(data[:n])


class Calls(unittest.TestCase):
    def test_a_gate_its_callers_and_a_syscall_of_its_own(self):
        found = calls.find(disasm.parse(LISTING))
        self.assertEqual((found.syscalls, found.gates), ([0x1003, 0x1030], [0x1000]))
        self.assertEqual([(s.addr, s.tag, s.gate) for s in found.sites],
                         [(0x1015, MMAP, 0x1000), (0x101f, MDBG, 0x1000), (0x1026, None, 0x1000), (0x1030, MSVL, None)])
        self.assertEqual(found.unknown[0].why, "mov edi, esi")

    def test_a_load_behind_a_jump_target_is_not_taken_for_the_tag(self):
        text = LISTING.replace("\tmov\tedi, 0x4742444d", "\tmov\tedi, 0x4742444d") + "    1040: eb dd \tjmp\t0x101f <.text+0x1f>\n"
        found = calls.find(disasm.parse(text))
        site = next(s for s in found.sites if s.addr == 0x101F)
        self.assertEqual((site.tag, site.why), (None, "no load in its block"))

    def test_a_call_between_the_load_and_the_gate_ends_the_block(self):
        text = LISTING.replace("    101f: e8 dc ff ff ff               \tcall\t0x1000 <.text>",
                               "    101e: e8 00 01 00 00               \tcall\t0x1123 <.text+0x123>\n"
                               "    101f: e8 dc ff ff ff               \tcall\t0x1000 <.text>")
        site = next(s for s in calls.find(disasm.parse(text)).sites if s.addr == 0x101F)
        self.assertEqual((site.tag, site.why), (None, "no load in its block"))

    def test_xor_loads_nought_and_a_register_is_never_guessed(self):
        for load, tag in (("xor\tedi, edi", 0), ("mov\tedi, dword ptr [rip + 0x10]", None), ("lea\trdi, [rsp]", None)):
            text = LISTING.replace("mov\tedi, esi", load)
            self.assertEqual(calls.find(disasm.parse(text)).sites[2].tag, tag, load)

    def test_an_instruction_that_fills_the_byte_column_keeps_its_mnemonic(self):
        # Ten bytes leave no space before the tab, as llvm-objdump prints a movabs.
        text = LISTING.replace("    102b: b8 4d 53 56 4c               \tmov\teax, 0x4c56534d",
                               "    102b: 48 b8 4d 53 56 4c 00 00 00 00\tmovabs\trax, 0x4c56534d")
        insn = next(i for i in disasm.parse(text) if i.addr == 0x102b)
        self.assertEqual((insn.mnemonic, insn.operands, insn.size), ("movabs", "rax, 0x4c56534d", 10))
        self.assertEqual(calls.find(disasm.parse(text)).sites[-1].tag, MSVL)


def abi():
    return rights.Abi(names={MMAP: "MMAP", MDBG: "MDBG", MSVL: "MSVL"},
                      gates={"MMAP": (["Memory"], [], []), "MDBG": (["Debug"], [], []),
                             "MSVL": (["IPC"], [], []), "KEYS": ([], ["DeviceSecret", "Enrol"], [])},
                      bits={"IPC": 8, "MEMORY": 0x10, "DEBUG": 0x100, "DEVICE_SECRET": 1 << 40, "ENROL": 1 << 41, "ADMIN": 0x200})


class Rights(unittest.TestCase):
    def found(self, unknown=True):
        text = LISTING if unknown else LISTING.replace("mov\tedi, esi", "mov\tedi, 0x50414d4d")
        return calls.find(disasm.parse(text))

    def test_names_as_the_two_tables_write_them(self):
        self.assertEqual([rights.snake(w) for w in ("InputConsumer", "IPC", "AcpiOwner", "Memory")],
                         ["INPUT_CONSUMER", "IPC", "ACPI_OWNER", "MEMORY"])
        real = rights.abi(ROOT)
        self.assertEqual(real.names[MDBG], "MDBG")
        self.assertEqual(real.gates["MDBG"][0], ["Debug"])
        self.assertEqual(real.right("Debug"), 0x100)

    def test_rights_are_sorted_by_what_the_calls_need(self):
        v = rights.verdict(abi(), rights.Manifest(0x10 | 8 | 0x200 | 1 << 40, 0), self.found(unknown=False))
        self.assertEqual(v.granted_used, ["MEMORY", "IPC"])
        self.assertEqual(v.refused, [("MDBG", "DEBUG", False)])
        self.assertTrue(v.fails)
        self.assertEqual(v.unneeded, ["DEVICE_SECRET"])
        self.assertEqual(v.unseen, ["ADMIN"])

    def test_with_an_unknown_site_no_right_is_said_to_be_unneeded(self):
        v = rights.verdict(abi(), rights.Manifest(0x10 | 8, 0), self.found())
        self.assertFalse(v.complete)
        self.assertIsNone(v.unneeded)

    def test_an_optional_right_does_not_fail(self):
        v = rights.verdict(abi(), rights.Manifest(0x10 | 8, 0x100), self.found(unknown=False))
        self.assertEqual((v.refused, v.fails), ([("MDBG", "DEBUG", True)], False))

    def test_a_right_a_peer_asks_is_needed_and_without_the_peer_it_is_not(self):
        abi_ = rights.Abi(names={MMAP: "MMAP", 0x5446464D: "MFFT"},
                          gates={"MMAP": (["Memory"], [], []), "MFFT": (["Network"], [], [])},
                          bits={"MEMORY": 0x10, "NETWORK": 4, "KEYRING": 1 << 28})
        found = calls.find(disasm.parse(LISTING.replace("mov\tedi, esi", "mov\tedi, 0x50414d4d")))
        ipc = {"NETWORK": ["net.dns", "net.sockets"], "KEYRING": ["keyring"]}
        reached = rights.verdict(abi_, rights.Manifest(0x14, 0, peers=("app.*", "net.*")), found, ipc)
        self.assertEqual((reached.unneeded, reached.by_ipc), ([], [("NETWORK", "net.dns")]))
        alone = rights.verdict(abi_, rights.Manifest(0x14, 0, peers=("app.*",)), found, ipc)
        self.assertEqual((alone.unneeded, alone.by_ipc), (["NETWORK"], []))
        self.assertEqual(rights.verdict(abi_, rights.Manifest(0x14, 0, peers=("net.dns",)), found).unneeded, ["NETWORK"],
                         "with no policy read, nothing is asked by a peer")

    def test_the_kernel_policy_and_the_peers_are_read(self):
        with tempfile.TemporaryDirectory() as d:
            policy = Path(d) / rights.POLICY
            policy.parent.mkdir(parents=True)
            policy.write_text('const NETWORK_SERVICES: [&str; 2] = [\n    "net.ip",\n    "net.tcp",\n];\n'
                              'const KEY_SERVICES: [&str; 1] = ["keyring"];\nconst OTHER_SERVICES: [&str; 1] = ["x"];\n',
                              encoding="utf-8")
            self.assertEqual(rights.ipc_rights(d), {"NETWORK": ["net.ip", "net.tcp"], "KEYRING": ["keyring"]})
            self.assertEqual(rights.ipc_rights(Path(d) / "none"), {})
            mk_ = Path(d) / "Capsule.mk"
            mk_.write_text("CAPSULE_IPC_PEERS := app.* net.dns \\\n    keyring\nCAPSULE_LABEL := x\n", encoding="utf-8")
            self.assertEqual(rights.manifest(mk_).peers, ("app.*", "net.dns", "keyring"))
        self.assertIn("net.sockets", rights.ipc_rights(ROOT)["NETWORK"])

    def test_a_manifest_is_read_with_underscores_and_either_assignment(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "Capsule.mk"
            path.write_text("CAPSULE_REQUIRED_CAPS    := 0x10_0000_0018\nCAPSULE_OPTIONAL_CAPS = 0x100\n", encoding="utf-8")
            self.assertEqual(rights.manifest(path), rights.Manifest(0x1000000018, 0x100, str(path)))


class Command(unittest.TestCase):
    def run_main(self, *argv, env=None):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            status = cli.main(list(argv), env=env)
        return status, out.getvalue(), err.getvalue()

    def test_a_missing_disassembler_is_named_in_words(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(disasm.Missing) as e:
                disasm.find(ROOT, {"RUSTUP_HOME": d})
            self.assertIn("llvm-objdump of " + disasm.channel(ROOT), str(e.exception))
            with self.assertRaises(disasm.Missing) as e:
                disasm.find(ROOT, {"NONOS_OBJDUMP": d + "/none"})
            self.assertIn("does not run", str(e.exception))
            path = Path(d) / "made"
            path.write_bytes(image())
            status, _, err = self.run_main(str(path), "--manifest", str(mk(d, 0x18)), env={"RUSTUP_HOME": d})
            self.assertEqual(status, 2)
            self.assertIn("llvm-objdump", err)

    def test_the_status_says_whether_the_kernel_would_refuse_a_call(self):
        """With a disassembler that prints LISTING, so it runs where none is installed."""
        with tempfile.TemporaryDirectory() as d:
            tool, path = Path(d) / "objdump", Path(d) / "made"
            tool.write_text(f"#!{sys.executable}\nprint({LISTING!r})\n", encoding="utf-8")
            tool.chmod(0o755)
            path.write_bytes(image())
            env = {"NONOS_OBJDUMP": str(tool)}
            self.assertEqual(self.run_main(str(path), "--manifest", str(mk(d, 0x18)), env=env)[0], 1)
            self.assertEqual(self.run_main(str(path), "--manifest", str(mk(d, 0x18, 0x100)), env=env)[0], 0)

    def test_the_pinned_disassembler_reads_a_made_file(self):
        try:
            disasm.find(ROOT)
        except disasm.Missing as e:
            self.assertIn("llvm-tools-preview", str(e))
            return
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "made"
            path.write_bytes(image())
            status, out, _ = self.run_main(str(path), "--manifest", str(mk(d, 0x18)), "--json")
            f = json.loads(out)
            self.assertEqual(status, 1, "MDBG needs Debug, not granted")
            self.assertEqual((f["syscalls"], f["gates"]), ([0x1003, 0x1030], [0x1000]))
            self.assertEqual([s["name"] for s in f["sites"]], ["MMAP", "MDBG", None, "MSVL"])
            self.assertFalse(f["complete"])
            self.assertIsNone(f["rights"]["unneeded"])
            self.assertEqual(f["insns"], 22, "3 of the gate, 10 int3 between, 6 of the callers, 3 of the last syscall")
            status, out, _ = self.run_main(str(path), "--manifest", str(mk(d, 0x18, 0x100)))
            self.assertEqual(status, 0)
            self.assertIn("refused      MDBG needs DEBUG  optional", out)
            self.assertIn("? (unknown sites)", out)
            cut = Path(d) / "cut"
            cut.write_bytes(image()[:200])
            self.assertEqual(self.run_main(str(cut))[0], 2)

    def test_a_wrong_option_and_no_file(self):
        self.assertEqual(self.run_main("--nope", "x")[0], 64)
        self.assertEqual(self.run_main()[0], 64)


if __name__ == "__main__":
    unittest.main()
