# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Whether each line a row waits for or forbids is one the test image can
print: a string of its sources, read with every placeholder of a format
(`{}`, `%d`, `#{x}`, `~p`) standing for any text, of which the line is a
part. A line printed nowhere makes a row wait out its whole bound, and a
line forbidden that nothing prints forbids nothing.

The sources are those of the kernel and userland, the proof crates, the
tests and scripts of the host left out, and the capsules the test image
does not carry (its profile's twin and the features its rows name): a
line only a proof, or a capsule left out, prints is no line of a boot. A
program a row types is a source too. A line made of up to FRAGMENTS
strings one after the other is printed (a `[AREA] ` tag of the log costs
none of them); a value only a run computes, a line of a program built from
upstream sources, or one of more strings, is named in BUILT with the
pieces that give it, which are read for each time."""

import bisect
import json
import os
import re
import tomllib
from pathlib import Path

from . import rows as rows_

ROOTS = ("src", "userland", "nonos-bootloader")
# What the image runs; scripts of the host (.py, .sh) build or check it.
SUFFIXES = (".rs", ".c", ".h", ".cc", ".cpp", ".go", ".zig", ".swift", ".lua", ".ml", ".hs", ".kt", ".java", ".pl",
            ".php", ".ex", ".exs", ".erl", ".rb", ".R", ".r", ".js")
# What the Linux personality says in a run the Terminal starts, and what
# its guests print, goes to the run's own inbox and never to serial
# (is_private_run, src/syscall/microkernel/debug.rs, which names the
# Terminal's and the store's run roles): a program a row types after
# `linux` prints no line of the log, and no source of the personality does
# for a row that starts it only so. A row that installs a Linux app starts
# it in the install role, whose lines the log has. Only the Terminal writes
# a boxed run's report there.
PRIVATE = ("userland/capsule_linux/",)
LINUX_RUN = re.compile(r"\s*type:linux\b")
LINUX_INSTALL = re.compile(r"\s*type:market install linux\.")


def private_run(r):
    """Whether row `r` starts the Linux personality only from the Terminal."""
    steps = r.prelude + r.body
    return any(LINUX_RUN.match(s) for s in steps) and not any(LINUX_INSTALL.match(s) for s in steps)
# Host tests and proofs: what they print is no line of a boot.
NOT_IMAGE = re.compile(r"(^|/)([\w.-]*_proofs|tests|fake|evidence)(/|$)|_tests?\.rs$")
WAITS = ("then", "until", "expect", "after", "logged", "none", "upto", "ends", "rounds", "within")
STRING = re.compile(r'"((?:[^"\\\n]|\\\n|\\.)*)"' r"|'((?:[^'\\\n]|\\.){2,})'")
PLACE = re.compile(r"\{\{|\}\}|\{[^{}]*\}|#\{[^}]*\}|%%"
                   r"|%[-+ #0]*(?:\d+|\*)?(?:\.\d+)?(?:hh|h|ll|l|z|j|t|L)?[diouxXeEfgGcspvqT]"
                   r"|~[0-9]*[pswaPWB]")
ESCAPES = {"n": "\n", "t": "\t", "r": "\r", "\\": "\\", '"': '"', "'": "'", "0": "\0"}
WILD = object()

# Lines forbidden that nothing prints, kept so a wording a change took
# away stays away: the line, and the (file, text) of the wording now.
GUARDS = {
    "power events to NONOS": [("userland/capsule_acpi/src/boot/plain_words.rs", "power events to N\\xC3\\x98NOS")],
    "USB Wi-Fi": [("userland/capsule_settings/src/settings/ui/live_no_driver.rs", "use Ethernet or USB tethering")],
}

CENSUS = "src/hardware/boot_census/rule_render.rs", "src/hardware/boot_census/rule_words.rs"


def census(cls, seen, why):
    """The pieces of a `[CENSUS]` line of class `cls`, `seen`, with `why`."""
    render, words = CENSUS
    return [(render, 'put(b"[CENSUS] ");'),
            (render, 'put(class_name(r.class).as_bytes());\n    put(b" ");\n    put(seen_word(r.seen).as_bytes());'),
            (render, 'put(b" expected=");'), (render, 'put(b" up=");'), (render, 'put(b" why=");'),
            (words, cls), (words, seen), (words, why)]


FIXTURE = "userland/capsule_acpi/test/firmware_unread_ssdt.py"
PRT = "userland/capsule_acpi/src/boot/report_prt.rs"
PRT_WORDS = "userland/capsule_acpi/src/boot/prt_words.rs"
VOLUME = "userland/capsule_desktop_shell/src/state/volume/notice.rs"
POWER = "userland/capsule_acpi/src/power/say.rs"
BOX = "userland/capsule_linux/src/linux/boxed/line.rs"
BOX_LOG = "userland/capsule_terminal/src/jobs/box_draw.rs"
XATTR = "userland/capsule_linux/test/xattr.steps"
LANG = "userland/capsule_terminal/src/command/builtin/language.rs"
LANG_STEPS = "userland/linux_userland/test/lang-{}.steps"


def term_lang(word, listing, program):
    """The [TERM-LANG] line the Terminal leaves as language word `word` ends
    with status 0, and the pieces of language.rs that give it."""
    return (f"[TERM-LANG] {listing}: {program} ended with status 0", [
        (LANG, f'(b"{word}", b"{listing}", b"{program}"),'),
        (LANG, 'let status = alloc::format!(" ended with status {status}\\n");'),
        (LANG, '[&b"[TERM-LANG] "[..], listing, b": ", program, status.as_bytes()].concat()')])


def lang_lines(row, said, steps):
    """The line cpython prints in row lang-`row` from the file a built
    program wrote, said to start with `said`, before its output and with
    it: each (text, the pieces of its steps file that give it)."""
    path = LANG_STEPS.format(row)
    head = [(path, piece) for piece in steps[:1]]
    out = {said: head}
    for text, pieces in steps[1:]:
        out[f"{said} {text}"] = head + [(path, piece) for piece in pieces]
    return out

# Lines no string holds: the line, and each (file, text) that gives it,
# read for there each time. A value a run computes, a line a program built
# from upstream sources prints (its in-tree check named), a line made of
# more strings than FRAGMENTS.
BUILT = {
    **{f" exit={code} source=capsule_linux": [
        (BOX_LOG, "if !hold.net_lines().into_iter().chain([l]).all(to_log) {"),
        (BOX, 'let _ = writeln!(s, " started={started} exit={} source=capsule_linux", e.exit);'),
        (XATTR, f"linux --box offline python3 -c"), (XATTR, f"sys.exit({code}")]
       for code in (41, 42)},
    "source=capsule_linux": [
        (BOX_LOG, "if !hold.net_lines().into_iter().chain([l]).all(to_log) {"),
        (BOX, 'let _ = writeln!(s, " started={started} exit={} source=capsule_linux", e.exit);'),
        ("tools/nonos_boot_lanes/coherence.steps", "type:linux --box offline perl -e")],
    "[TIDE-FIT] done": [
        ("userland/capsule_tide/Capsule.mk", "CAPSULE_DEV_CARGO_FEATURES := gate"),
        ("userland/capsule_tide/src/gate_fit.rs", 'note(b"[TIDE-FIT] done\\n");')],
    "SDIST 7": [
        ("userland/nonos_cpython/test/pip-sdist.steps", "write('VALUE = 7')"),
        ("userland/nonos_cpython/test/pip-sdist.steps", "print('SDIST', nonos_sdist.VALUE)")],
    "Result:": [("userland/nonos_js/test262/check-exclude.sh", 'want="Result: 0/2 errors, 1 excluded"')],
    "No matching distribution": [("userland/nonos_cpython/test/pip_offline.sh", 'grep -q "No matching distribution"')],
    "[ACPI] prt \\_SB_.PRT9 slot=0 pin=0 gsi=16": [
        (FIXTURE, "PRT_KEPT = (0x0000FFFF, 0, 0, 16)"),
        (FIXTURE, 'aml.device("PRT9"'), (FIXTURE, 'aml.scope(b"\\\\_SB_"'),
        (PRT, 'Line::new(b"prt ")'), (PRT, '.str(b" slot=")'),
        (PRT, 'l.str(b" pin=").dec(x.pin as u64).str(b" gsi=")')],
    "[ACPI] The PCI interrupt route at entry 1 of \\_SB_.PRT9's routing table (_PRT) was refused: its pin is past "
    "the fourth (INTD); the bridge's other routes are kept": [
        (FIXTURE, "PRT_REFUSED = (0x0001FFFF, 7, 0, 17)"),
        (FIXTURE, 'aml.package([prt_entry(PRT_KEPT), prt_entry(PRT_REFUSED)])'),
        (FIXTURE, 'aml.device("PRT9"'), (FIXTURE, 'aml.scope(b"\\\\_SB_"'),
        (PRT, "Line::new(HEAD).dec(n as u64).str(UNDER).str(at.as_bytes()).str(REFUSED);"),
        (PRT, "l.str(why).str(KEPT).end();"),
        (PRT_WORDS, 'HEAD: &[u8] = b"The PCI interrupt route at entry ";'),
        (PRT_WORDS, 'REFUSED: &[u8] = b"\'s routing table (_PRT) was refused: ";'),
        (PRT_WORDS, 'PrtWhy::NoSuchPin => b"its pin is past the fourth (INTD)"'),
        (PRT_WORDS, 'KEPT: &[u8] = b"; the bridge\'s other routes are kept";')],
    "[ANON] state Up": [("userland/capsule_net_anon/src/trace/write/line.rs", 'line.text(b"[ANON] ");'),
                        ("userland/capsule_net_anon/src/server/idle.rs", 'crate::trace::say(b"state Up")')],
    "[CENSUS] thermal held expected=1 up=0 why=zones declared; their temperatures are the ACPI capsule's own":
        census('Class::Thermal => "thermal"', 'Seen::Held => "held"',
               "Why::ZonesHeld => \"zones declared; their temperatures are the ACPI capsule's own\""),
    **{f"[LOG] [CENSUS] {name} absent expected=0 up=0 why=firmware declares none":
       [("src/log/backend/serial.rs", '.str(b"[LOG] ")')]
       + census(f'Class::{cls} => "{name}"', 'Seen::Absent => "absent"',
                'Why::NotDeclared => "firmware declares none"')
       for cls, name in (("Battery", "battery"), ("Ac", "ac"), ("Lid", "lid"), ("Thermal", "thermal"))},
    **{f"[CENSUS] {name} up expected=1 up=1"[:size]:
       census(f'Class::{cls} => "{name}"', 'Seen::Up => "up"', "")[:-1]
       for cls, name in (("Keyboard", "keyboard"), ("Pointer", "pointer"), ("Usb", "usb"))
       for size in (len(f"[CENSUS] {name} up"), len(f"[CENSUS] {name} up expected=1 up=1"))},
    "[ACPI] power battery=no charge=unknown ac=unknown": [
        ("userland/capsule_acpi/src/sys/log.rs", 'v.extend_from_slice(b"[ACPI] ");'),
        (POWER,
         'Line::new(b"power battery=").str(if w & BATTERY_PRESENT != 0 { b"yes" } else { b"no" });'),
        (POWER, 'UNKNOWN_PERCENT => l.str(b" charge=unknown"),'),
        (POWER, '_ => b"unknown",'),
        (POWER, 'l.str(b" ac=").str(ac).end();')],
    "[SHELL] volume key: Muted; said on screen": [
        (VOLUME, 'Heard::Playing(v) if v.muted => line.put(MUTED),'),
        (VOLUME, 'const MUTED: &[u8] = b"Muted";'),
        (VOLUME,
         "line.put(SAID_HEAD);\n    line.put(notice);\n    line.put(SAID_TAIL);"),
        (VOLUME, 'const SAID_HEAD: &[u8] = b"[SHELL] volume key: ";'),
        (VOLUME, 'const SAID_TAIL: &[u8] = b"; said on screen\\n";')],
    "[SHELL] volume key: No sound output: No sound device; said on screen": [
        (VOLUME, 'Heard::NoOutput(Some(code)) => {\n            line.put(NO_OUTPUT);\n            line.put(b": ");\n'
                 '            line.put(output_short(code).as_bytes());'),
        (VOLUME, 'const NO_OUTPUT: &[u8] = b"No sound output";'),
        ("userland/audio_proto/src/output.rs", 'pub const OUTPUT_NO_DEVICE: u32 = 1;'),
        ("userland/audio_proto/src/output.rs", '    "Working",\n    "No sound device",'),
        (VOLUME,
         "line.put(SAID_HEAD);\n    line.put(notice);\n    line.put(SAID_TAIL);"),
        (VOLUME, 'const SAID_HEAD: &[u8] = b"[SHELL] volume key: ";'),
        (VOLUME, 'const SAID_TAIL: &[u8] = b"; said on screen\\n";')],
    '{"1": 2} 2212294583 d4735e3a265e16eee03f59718b9b5d03019c07d8b6c51f90da3a666eec13ab35': [
        ("userland/nonos_cpython/test/cpython-smoke.steps",
         "print(json.dumps({1: 2}), zlib.crc32(b'1'), hashlib.sha256(b'2').hexdigest())")],
    **dict(term_lang(*w) for w in (
        ("cc", "linux.nonos-image-gcc", "cc"), ("make", "linux.nonos-image-gcc", "make"),
        ("cargo", "linux.nonos-image-rust", "cargo"), ("go", "linux.nonos-image-go", "go"),
        ("node", "linux.nonos-image-nodejs", "node"),
        ("python3", "linux.nonos-image-python3", "python3"))),
    **lang_lines("c", "lang-c built and ran:", [
        "print('lang-c'+' built and ran:', open('/home/lang-c.txt').read().strip())",
        ("hello from C", ["puts(\\042hello from C\\042)", "type:linux --in gcc ./hello > /home/lang-c.txt"])]),
    **lang_lines("c", "lang-make built and ran:", [
        "print('lang-make'+' built and ran:', open('/home/lang-make.txt').read().strip())",
        ("hello from C", ["puts(\\042hello from C\\042)", "again: hello.c\\n\\tcc -o again hello.c",
                          "type:linux --in gcc ./again > /home/lang-make.txt"])]),
    **lang_lines("rust", "lang-rust built and ran:", [
        "print('lang-rust'+' built and ran:', open('/home/lang-rust.txt').read().strip())",
        ("Hello, world!", ["type:cargo new --vcs none hi",
                           "type:linux --in rust hi/target/debug/hi > /home/lang-rust.txt"])]),
    **lang_lines("rust", "lang-rg found:", [
        "print('lang-rg'+' found:', open('/home/lang-rg.txt').read().strip(), '|', "
        "open('/home/lang-rgv.txt').readline().strip())"]),
    **lang_lines("go", "lang-go built and ran:", [
        "print('lang-go'+' built and ran:', open('/home/lang-go.txt').read().strip())",
        ("hello from Go 42", ["fmt.Println(\\042hello from Go\\042, 6*7)",
                              "type:linux --in go hi/hi > /home/lang-go.txt"])]),
    **lang_lines("go", "lang-go net/http built and ran:", [
        "print('lang-go'+' net/http built and ran:', open('/home/lang-goweb.txt').read().strip())",
        ("200 served by net/http /lang", ["fmt.Fprint(w, \\042served by net/http \\042, r.URL.Path)",
                                          "httptest.NewRequest(\\042GET\\042, \\042/lang\\042, nil)",
                                          "fmt.Println(rec.Code, rec.Body.String())",
                                          "type:linux --in go web/web > /home/lang-goweb.txt"])]),
    **lang_lines("node-python", "lang-node ran:", [
        "print('lang-node'+' ran:', open('/home/lang-node.txt').read().strip())",
        ("hello from node 42", ["console.log(\\042hello from node\\042, 6*7)",
                                "type:linux --in nodejs node hi.js > /home/lang-node.txt"])]),
    **lang_lines("node-python", "lang-python ran:", [
        "print('lang-python'+' ran:', open('/home/lang-python.txt').read().strip())",
        ("hello from python 42", ["print(\\042hello from python\\042, 6*7)",
                                  "type:linux --in python3 python3 hi.py > /home/lang-python.txt"])]),
    "[KEPT-FILE] keptmark1": [
        ("tools/nonos_test_image/kept/first.steps", "type:echo keptmark1 > /docs/kept-check"),
        ("tools/nonos_test_image/kept/second.steps", "print('[KEPT-FILE]', open(p).read().strip()")],
}


def unescape(s):
    """A source string as the text it prints: escapes read, a byte escape
    taken as a byte of UTF-8."""
    s = re.sub(r"\\\n[ \t]*", "", s)
    out = bytearray()
    for m in re.finditer(r"\\(u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|([^\\]+)", s, re.S):
        if m.group(2) is not None:
            out += m.group(2).encode()
        elif m.group(1)[:2] == "u{":
            out += chr(int(m.group(1)[2:-1], 16)).encode()
        elif len(m.group(1)) == 3 and m.group(1)[0] == "x":
            out.append(int(m.group(1)[1:], 16))
        else:
            out += ESCAPES.get(m.group(1), m.group(1)).encode()
    return out.decode("utf-8", errors="replace")


def pattern(literal):
    """A string of a source as tokens, one line each: its characters, and WILD for a placeholder."""
    line, at = [], 0
    for m in PLACE.finditer(literal):
        line += list(unescape(literal[at:m.start()]))
        tok = m.group(0)
        line += ["{"] if tok == "{{" else ["}"] if tok == "}}" else ["%"] if tok == "%%" else [WILD]
        at = m.end()
    line += list(unescape(literal[at:]))
    lines, cur = [], []
    for t in line:
        if t == "\n":
            lines.append(cur)
            cur = []
        else:
            cur.append(t)
    lines.append(cur)
    return [l for l in lines if l]


def image_features(root, rows):
    """The kernel features of the test image: those its profile's twin
    enables, EXTRA and every row's, with all they turn on in Cargo.toml."""
    from . import EXTRA, PROFILE
    return closure(root, profile_features(root, PROFILE) + list(EXTRA) + [f for r in rows for f in r.features])


def profile_features(root, profile):
    """The kernel features the development twin of `profile` enables."""
    return list(json.loads((Path(root) / "tools/nix/profiles.json").read_text())[profile]["dev"]["enabled"])


def closure(root, names):
    """The kernel features `names`, with all they turn on in Cargo.toml."""
    cargo = tomllib.loads((Path(root) / "Cargo.toml").read_text()).get("features", {})
    todo = list(names)
    out = set()
    while todo:
        name = todo.pop()
        if name not in out:
            out.add(name)
            todo += [d.split("?")[0] for d in cargo.get(name, ()) if "/" not in d and not d.startswith("dep:")]
    return out


def left_out(root, features):
    """The folders of the capsules the test image does not carry."""
    capsules = json.loads((Path(root) / "tools/nix/capsules.json").read_text())
    return {c["dir"] + "/" for c in capsules if c.get("feature") and c["feature"] not in features}


# The texts of each file read, by path, size and time of change: a file is
# read again only once it changes, so the many calls of a suite read the
# tree once.
READ = {}


def sources(root, skip=()):
    """{path: text} of the sources of the test image, but those under a
    folder of `skip`."""
    out = {}
    for top in ROOTS:
        start = Path(root) / top
        cut = len(str(start)) - len(top)
        for path in start.rglob("*"):
            rel = str(path)[cut:].replace(os.sep, "/")
            if path.suffix in SUFFIXES and not NOT_IMAGE.search(rel) and not any(rel.startswith(d) for d in skip):
                try:
                    st = path.stat()
                except OSError:
                    continue
                if not path.is_file():
                    continue
                key = (str(path), st.st_size, st.st_mtime_ns)
                if key not in READ:
                    try:
                        READ[key] = path.read_text(encoding="utf-8", errors="replace")
                    except OSError:
                        continue
                out[rel] = READ[key]
    return out


FRAGMENTS = 2
# Fewest characters a string gives a line it is a part of, but at its end.
LEAST = 3


def own_enough(text, own):
    """Whether `own` characters of `text` from strings, the rest from
    placeholders, are enough to say a source prints it."""
    return own * 2 >= len(text)


def worded(text):
    """For each character of `text`, whether it is in a word: a run of
    letters and digits with three letters, not all hex digits. A
    placeholder gives a word only where a whole string fills it."""
    out = [False] * len(text)
    for m in re.finditer(r"[A-Za-z0-9_]+", text):
        w = m.group(0)
        if sum(c.isalpha() for c in w) >= 3 and not re.fullmatch(r"[0-9A-Fa-f]+", w):
            out[m.start():m.end()] = [True] * len(w)
    return out


def run(text, i, tokens, start, fills=None, words=None):
    """[(j, own, whole)]: where in `text` a reading of `tokens` from `i` can
    stop, with the characters of `text[i:j]` the strings gave, and whether
    the string was read to its end. With `start` None the reading may begin
    at any token, else at token `start`. A placeholder takes any text but a
    word (`words`), or one whole string `fills[j]` names beginning there;
    neither is the string's own."""
    fills = fills or {}
    words = words or [False] * len(text)
    at = {i: {p: 0 for p in range(len(tokens) + 1)} if start is None else {start: 0}}
    out = []
    j = i
    while j <= len(text):
        st = at.pop(j, None)
        if st is None:
            if not at:
                return out
            j = min(at)
            continue
        todo = list(st)
        while todo:
            p = todo.pop()
            if p < len(tokens) and tokens[p] is WILD and st.get(p + 1, -1) < st[p]:
                st[p + 1] = st[p]
                todo.append(p + 1)
        if len(tokens) in st:
            out.append((j, st[len(tokens)], True))
        if j == len(text):
            out += [(j, n, False) for p, n in st.items() if p < len(tokens)]
            break
        for p, n in st.items():
            if p == len(tokens):
                continue
            if tokens[p] is WILD:
                if not words[j]:
                    nxt = at.setdefault(j + 1, {})
                    nxt[p] = max(nxt.get(p, -1), n)
                for size in fills.get(j, ()):
                    nxt = at.setdefault(j + size, {})
                    nxt[p + 1] = max(nxt.get(p + 1, -1), n)
            elif tokens[p] == text[j]:
                nxt = at.setdefault(j + 1, {})
                nxt[p + 1] = max(nxt.get(p + 1, -1), n + 1)
        j += 1
    return out


CHAIN_START = re.compile(r"\bLine::new\(")
CHAIN_CALL = re.compile(r"\.(text|str|push|s|bytes|word|dec|hex|num)\(")
CHAIN_END = re.compile(r"\.(end|say|send|emit)\(|\n(?:pub(?:\([^)]*\))? )?(?:const )?fn |\n}")
CONST = re.compile(r"\bconst (\w+): &(?:'static )?(?:\[u8\]|str) = b?\"((?:[^\"\\\n]|\\.)*)\";")
LITERAL = re.compile(r'^\s*b?"((?:[^"\\\n]|\\.)*)"\s*$')


def argument(body, at):
    """The text of the call argument opening at `body[at]` (just past its
    parenthesis), and where it closes."""
    depth, i = 1, at
    while i < len(body) and depth:
        depth += {"(": 1, ")": -1}.get(body[i], 0)
        i += 1
    return body[at:i - 1], i


def chains(body):
    """[(offset, text)] of the lines a `Line::new(AREA)` chain of `body`
    builds, `[AREA] ` and each literal it adds, `{}` for anything else,
    escaped as a source string is."""
    consts = {m.group(1): m.group(2) for m in CONST.finditer(body)}

    def said(arg):
        m = LITERAL.match(arg)
        if m:
            return m.group(1).replace("{", "{{").replace("}", "}}")
        name = arg.strip().lstrip("&")
        return consts[name].replace("{", "{{").replace("}", "}}") if name in consts else "{}"

    out = []
    for m in CHAIN_START.finditer(body):
        area, i = argument(body, m.end())
        stop = CHAIN_END.search(body, i)
        stop = stop.start() if stop else len(body)
        line = "" if not area.strip() else "[" + said(area) + "] "
        while True:
            c = CHAIN_CALL.search(body, i, stop)
            if not c:
                break
            arg, i = argument(body, c.end())
            line += "{}" if c.group(1) in ("dec", "hex", "num") else said(arg)
        out.append((m.start(), line))
    return out


def literals(body):
    """[(offset, text)] of the strings of `body`, and of those inside a
    string in single quotes, as a shell passes a program to perl or python."""
    out = []
    for m in STRING.finditer(body):
        if m.group(1) is not None:
            out.append((m.start(1), m.group(1)))
        else:
            out.append((m.start(2), m.group(2)))
            out += [(m.start(2) + at, inner) for at, inner in literals(m.group(2))]
    return out


# The lines of each text, with the line of the text each is on: most of the
# time of making a Strings, and the same for a text whatever texts are beside it.
FOUND = {}


def lines_in(body):
    """[(line, line number)] of every line of every string of `body`."""
    if body not in FOUND:
        FOUND[body] = [(tuple(line), body.count("\n", 0, at) + 1)
                       for at, literal in literals(body) + chains(body)
                       for line in pattern(literal) if any(t is not WILD for t in line)]
    return FOUND[body]


# Each Strings made, by the texts it was made of: a suite asks for the same
# texts over and over, and making it is most of the time of a call.
MADE = {}


def strings_of(texts):
    """The Strings of `texts`, made once for the same paths and texts."""
    key = tuple(sorted((p, hash(t), len(t)) for p, t in texts.items()))
    hit = MADE.get(key)
    if hit is None or hit[0] != texts:
        if len(MADE) >= 8:
            MADE.clear()
        hit = MADE[key] = (dict(texts), Strings(texts))
    return hit[1]


class Strings:
    """Every line of every string of some texts, found by its first
    characters, with the file and line it is first on."""

    def __init__(self, texts):
        self.where = {}
        for path in sorted(texts):
            for line, number in lines_in(texts[path]):
                self.where.setdefault(line, []).append((path, number))
        self.lines = sorted(self.where, key=lambda l: [("" if t is WILD else t) for t in l])
        self.whole = {}
        for l in self.lines:
            if WILD not in l:
                self.whole.setdefault("".join(l), []).extend(self.where[l])
        self.first, self.wild = {}, []
        for line in self.lines:
            if line[0] is WILD:
                lead = next(n for n, t in enumerate(line) if t is not WILD)
                seg = ""
                for t in line[lead:]:
                    if t is WILD:
                        break
                    seg += t
                self.wild.append((seg, line))
            else:
                second = line[1] if len(line) > 1 and line[1] is not WILD else None
                self.first.setdefault((line[0], second), []).append(line)
        self.big = "\n".join("".join("\0" if t is WILD else t for t in l) for l in self.lines)
        self.starts = [0]
        for l in self.lines:
            self.starts.append(self.starts[-1] + len(l) + 1)

    def at(self, text, i):
        """The lines that could begin at `text[i]` from their start."""
        nxt = text[i + 1] if i + 1 < len(text) else None
        out = self.first.get((text[i], None), []) + [l for seg, l in self.wild if text.find(seg, i) != -1]
        return out + self.first.get((text[i], nxt), []) if nxt is not None else out

    def begun(self, text):
        """[(line, token)] of the places a line could begin `text` in the middle."""
        key, found = text[:3], set()
        at = self.big.find(key) if key else -1
        while at != -1:
            k = bisect.bisect_right(self.starts, at) - 1
            found.add((k, at - self.starts[k]))
            at = self.big.find(key, at + 1)
        return [(self.lines[k], t) for k, t in sorted(found)]


def printed_by(text, strings):
    """printed_by_once, kept on `strings` for each text: a suite asks the same
    Strings of the same text over and over."""
    said = strings.__dict__.setdefault("said", {})
    if text not in said:
        said[text] = printed_by_once(text, strings)
    return said[text]


def printed_by_once(text, strings):
    """[string] of the strings that print `text`, as Strings has them, or
    None: at most FRAGMENTS strings one after the other, the first entered
    anywhere, each other from its start, each but the last read to its end
    and each giving LEAST of its characters or all that is left. A tag `[AREA] `, a string
    of its own in brackets, is free but not the line's own: it is how a log
    line names its area; so is a number after a string read to its end, as
    a log line puts one between its strings or at its end."""
    best = {}

    def reach(j, own, k, whole, came, place):
        digits = re.match(r"\d+", text[j:]) if whole else None
        if digits:
            reach(j + digits.end(), own, k, True, came, place)
        if (j == len(text) or whole) and best.get((j, k), (-1,))[0] < own:
            best[(j, k)] = (own, came, place)

    def tag(i, k):
        end = text.find("]", i)
        if text[i] == "[" and end > i + 1 and text[i + 1:end] in strings.whole:
            place = tuple(text[i + 1:end])
            end += 1 + (text[end + 1:end + 2] == " ")
            reach(end, best[(i, k)][0] if i else 0, k, True, (i, k) if i else None, place)

    def enough(i, j, n):
        return n >= min(LEAST, j - i)

    words = worded(text)
    fills = {j: [size for size in range(LEAST, len(text) - j + 1) if text[j:j + size] in strings.whole]
             for j in range(len(text))}

    tag(0, 0)
    for line, t in strings.begun(text):
        for j, n, whole in run(text, 0, line, t, fills, words):
            if enough(0, j, n):
                reach(j, n, 1, whole, None, line)
    for i in range(len(text)):
        for k in range(FRAGMENTS):
            if (i, k) in best:
                tag(i, k)
        ks = [k for k in range(FRAGMENTS) if (i, k) in best]
        if not ks:
            continue
        for line in strings.at(text, i):
            for j, n, whole in run(text, i, line, 0, fills, words):
                if enough(i, j, n):
                    for k in ks:
                        reach(j, best[(i, k)][0] + n, k + 1, whole, (i, k), line)
    ends = [(-key[1], own, key) for key, (own, _, _) in best.items()
            if key[0] == len(text) and own_enough(text, own)]
    if not ends:
        return None
    key, chain = max(ends)[2], []
    while key is not None:
        _, came, place = best[key]
        chain.append(place)
        key = came
    return chain[::-1]


def expected(rows):
    """[(row, kind, text)] of each line the rows wait for or forbid."""
    out = []
    for r in rows:
        for s in r.prelude + r.body:
            kind, _, arg = s.partition(":")
            if kind not in WAITS:
                continue
            if kind in ("upto", "ends", "within"):
                texts = arg.rpartition(":")[0].split("|")
            elif kind == "rounds":
                texts = [arg.split(":", 1)[0]]
            elif kind == "none" or arg.rsplit(":", 1)[-1].isdigit():
                texts = [arg.rpartition(":")[0]]
            else:
                texts = [arg]
            out += [(r.id, kind, t) for t in texts if t]
        for c in r.judge:
            kind, _, arg = c.partition(":")
            if kind == "most":
                arg = arg.partition(":")[2]
            if kind in ("line", "boot", "none", "most") and arg:
                out.append((r.id, "pass-" + kind, arg))
    return out


def typed(root, rows):
    """{steps file: the lines it types, each where the file has it} of the
    programs the rows type, but runs of the Linux personality (PRIVATE)."""
    out = {}
    for r in rows:
        p = Path(root) / r.steps
        body = p.read_text().split("\n") if p.is_file() else []
        out[r.steps] = "\n".join(l if l.strip().startswith("type:") and not LINUX_RUN.match(l) else ""
                                 for l in body)
    return out


def built(text, root, table=None):
    """[(file, line)] of the pieces BUILT (or `table`) gives `text`, or None."""
    places = []
    for path, piece in (BUILT if table is None else table).get(text, ()):
        p = Path(root) / path
        body = p.read_text() if p.is_file() else ""
        if piece not in body:
            return None
        places.append((path, body.count("\n", 0, body.index(piece)) + 1))
    return places or None


def nearest(places, near):
    """The place of `places` whose file shares the most leading folders
    with `near`, the first such."""
    def shared(path):
        a, b = path.split("/"), near.split("/")
        n = 0
        while n < min(len(a), len(b)) - 1 and a[n] == b[n]:
            n += 1
        return n
    return max(places, key=lambda p: (shared(p[0]), -places.index(p)))


def where(root, rows=None, features=None, typed_texts=None):
    """[(row, kind, text, [(file, line)] or None)] of each line the rows
    wait for or forbid, and what prints it, each string at the place of it
    nearest the row's steps. The image is the test image unless `features`
    names the kernel features of another, and what the rows type is read
    from their steps files unless `typed_texts` gives it ({place: text})."""
    if rows is None:
        rows, _ = rows_.load(root, (Path(root) / "tools/nonos_test_image/rows.toml").read_text())
    skip = left_out(root, image_features(root, rows) if features is None else features)
    texts = {**sources(root, skip), **(typed(root, rows) if typed_texts is None else typed_texts)}
    strings = strings_of(texts)
    public = strings_of({p: t for p, t in texts.items() if not p.startswith(PRIVATE)}) \
        if any(private_run(r) for r in rows) else strings
    steps = {r.id: r.steps for r in rows}
    private = {r.id for r in rows if private_run(r)}
    seen, out = {}, []
    for rid, kind, text in expected(rows):
        use = public if rid in private else strings
        if (text, use is public) not in seen:
            got = built(text, root), printed_by(text, use)
            if got == (None, None) and kind.endswith("none") and text in GUARDS:
                got = built(text, root, GUARDS), None
            seen[(text, use is public)] = got
        places, lines = seen[(text, use is public)]
        if places is None and lines is not None:
            places = [nearest(use.where.get(l) or use.whole["".join(l)], steps[rid]) for l in lines]
        out.append((rid, kind, text, places))
    return out


def missing(root, rows=None, features=None, typed_texts=None):
    """[(row, kind, text)] of the lines nothing in the image prints (where)."""
    return [(r, k, t) for r, k, t, places in where(root, rows, features, typed_texts) if not places]
