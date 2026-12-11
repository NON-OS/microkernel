# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""What fail closed means in source, rule by rule. Each rule reads one file
cut text and returns (line, words) for each place it breaks.

Tor failing is said four ways to a caller of net.anon: OP_OPEN_STREAM
E_UNAVAILABLE (27), SOCKS reply 0x0A (REP_UNAVAILABLE), OP_STATUS
availability byte, and the errors a caller turns those into (ENETUNREACH in
capsule_linux, the fetcher refusal). None of them may become a stream on
another network: not the Nym mixnet, which the person did not choose for
this, and never a direct connection, which names this machine."""

import re

from .rust import arms, functions, line_of

# A caller hearing net.anon say Tor failed, by the names the code gives it.
# "Tor is not running" (TOR_DOWN and its kin) is the answer of a route picker, not
# something a caller hears, and the arm rules hold the pickers.
UNAVAILABLE = re.compile(
    r"\b(E_UNAVAILABLE|REP_UNAVAILABLE|tor_unavailable|unavailable_because|"
    r"(Wait|Availability)::Unavailable)\b")

# A stream about to leave by another network, by the names the code gives it.
# (Net, in capsule_linux, only labels which network a wait is for.)
ELSEWHERE = re.compile(
    r"\b((Route|Way|Network|Path|Phase|Proxy|Rail)::(Direct|Nym)\b|"
    r"direct_connect|connect_direct|DIRECT_RELEASE)")

# What a match arm can name to mean Tor, or no route at all (Choice is the
# the choice of the person as nonos_route_choice maps it).
TOR_ARM = re.compile(
    r"\b((Route|Network|Net|Path|Phase|Proxy|Rail|Choice)::(Tor|Anon|OnionService)\b|"
    r"route::TOR\b|TOR_DOWN\b|TOR_INSTALLS_DOWN\b|ONION_NEEDED\b|E_UNAVAILABLE\b|"
    r"REP_UNAVAILABLE\b|Route::Down\b|Way::Refused\b|Path::Wait\b)")


def _words(m):
    return m.group(0)


TESTED = re.compile(r"\bmatches!\s*\(|[=!]=\s*")


def built(body):
    """The body with every place a way out is only tested blanked: the
    patterns and guards of match arms, a matches!(..), and the right side of
    == or !=. What is left names a way out only where one is built."""
    keep = list(body)
    for pattern, _, at in arms(body):
        keep[at:at + len(pattern)] = " " * len(pattern)
    for m in TESTED.finditer(body):
        if m.group(0).startswith("matches"):
            depth, j = 0, m.end() - 1
            while j < len(body):
                depth += {"(": 1, ")": -1}.get(body[j], 0)
                j += 1
                if depth == 0:
                    break
            keep[m.start():j] = " " * (j - m.start())
        else:
            t = re.match(r"[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*", body[m.end():])
            if t:
                keep[m.end():m.end() + t.end()] = " " * t.end()
    return "".join(keep)


def unavailable_stays_unavailable(code):
    """A function that hears Tor failed builds no route on another network.
    The whole body is read, every branch of it, so a function that builds a
    Nym or Direct way out anywhere is named even where a person could argue
    the branch is unrelated: such a function is split, so the rule can see
    which half hears the failure. Naming a way out to test for it, in a
    pattern, guard, matches! or comparison, builds nothing and is not read."""
    out = []
    for name, start, end in functions(code):
        body = code[start:end]
        heard = UNAVAILABLE.search(body)
        gone = ELSEWHERE.search(built(body))
        if heard and gone:
            out.append((line_of(code, start + gone.start()),
                        f"fn {name} hears {_words(heard)} and names {_words(gone)}"))
    return out


# Functions whose arms name a way out as a label, not a route, each with why
# it builds nothing. One that no longer has such an arm fails the check, so
# the list cannot outlive the code it excuses.
LABELS = {
    ("userland/capsule_browser/src/browser/net/mixnet/way.rs", "network"):
        "a refused way opens no connection; its Network::Direct label picks a "
        "cookie jar and a time budget nothing then uses",
}


def _enclosing(code, at):
    best = None
    for name, start, end in functions(code):
        if start <= at < end and (best is None or start >= best[1]):
            best = (name, start)
    return best[0] if best else None


def tor_arm_stays_tor(code, path="", used=None):
    """A match arm whose pattern means Tor answers with Tor or with no route,
    and one whose pattern means no route answers with no route: its
    expression builds no Nym or Direct way out."""
    out = []
    for pattern, expression, at in arms(code):
        tor = TOR_ARM.search(pattern)
        gone = ELSEWHERE.search(expression)
        if tor and gone:
            key = (path, _enclosing(code, at))
            if key in LABELS:
                if used is not None:
                    used.add(key)
                continue
            out.append((line_of(code, at),
                        f"an arm on {_words(tor)} answers {_words(gone)}"))
    return out


# capsule_linux reads the route of a stream once, when the connect is made or a
# SOCKS CONNECT arrives, and again only while it waits for a network to come
# up. A phase on one network never becomes a phase on another.
ROUTED = "userland/capsule_linux/src/linux/net/routed/"
PHASE_SET = re.compile(r"\bphase\s*\)?\s*=\s*\(?[^;]*?\bPhase::(Route|Tor|Nym)\b|"
                       r"\bEntry::new\(\s*Phase::(Route|Tor|Nym)\b")
PHASE_SETTERS = {
    "Route": {ROUTED + "connect.rs", ROUTED + "ask.rs", ROUTED + "route.rs"},
    "Tor": {ROUTED + "route.rs"},
    "Nym": {ROUTED + "route.rs"},
}


def phase_set_in_one_place(code, path):
    out = []
    for m in PHASE_SET.finditer(code):
        phase = m.group(1) or m.group(2)
        if path not in PHASE_SETTERS[phase]:
            out.append((line_of(code, m.start()),
                        f"Phase::{phase} is set outside "
                        + ", ".join(sorted(p.rsplit('/', 1)[-1] for p in PHASE_SETTERS[phase]))))
    return out


# A download over a direct connection is the choice of the person for that
# download: the store `d`, or the fetcher `--direct` typed on its command
# line. The words that ask for one appear in those places and nowhere else.
DIRECT_ASK = re.compile(r'"(@direct|--direct)"')
DIRECT_ASKERS = {
    # The store `d`, for the selected tier, this install only.
    "userland/capsule_app_store/src/store/install_direct.rs",
    # The command line of the fetcher.
    "userland/capsule_model_fetch/src/get/run.rs",
    # The terminal `qwen get`, the words the person typed.
    "userland/capsule_terminal/src/command/builtin/qwen/fetch_words.rs",
    # init, reading the release word of the store back.
    "src/userspace/init/linux_jobs/direct.rs",
}


def direct_asked_in_one_place(code_with_strings, path):
    if path in DIRECT_ASKERS:
        return []
    return [(line_of(code_with_strings, m.start()),
             f"{m.group(1)} is asked for outside the person's own choice")
            for m in DIRECT_ASK.finditer(code_with_strings)]
