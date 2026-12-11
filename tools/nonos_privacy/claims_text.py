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
"""PV7 reading of prose: sentences outside code, the claims in them, and
whether a measurement stands beside each claim."""

import re

NEVER = ("unbreakable", "quantum-proof", "untraceable")
CLAIM = re.compile(r"(?<![\w-])(private|privacy-preserving|secure|security-hardened|safe|anonymous|untraceable|"
                   r"unbreakable|quantum-proof|zero-knowledge|no telemetry|no tracking|leaves no trace)(?![\w-])", re.I)
# Uses of the words that are terms of art, not claims about the product.
TERM = re.compile(r"(?:private|secure|safe)\s+(?:keys?|fields?|fns?|functions?|methods?|members?|modules?|items?|"
                  r"structs?|types?|repos?|repositor(?:y|ies)|branch(?:es)?|ip|address(?:es)?|use|boot|rust|code|widgets?|"
                  r"files?|mounts?|prefix(?:es)?|hal(?:f|ves)|mode|connections?)\b"
                  r"|safe\s+to\b|fails?\s+safe\b|in\s+private\b|zero-knowledge\s+(?:proofs?|circuits?|protocols?|verifiers?|provers?)\b"
                  # Memory, kernel and build vocabulary: the private flag of a futex, a VMD private
                  # PCI domain, an anonymous mapping, secure zeroing, the Secure Enclave, a
                  # signing the private seed of the key, an RFC 1918 private address.
                  r"|private\s+(?:scalars?|flags?|words?|frames?|tokens?|domains?|pci|chain|seeds?|signing|director(?:y|ies)|"
                  r"roots?|writes?|ops|trees?|prefixes|security\s+advisor(?:y|ies)|opaque|or\s+link-local)\b"
                  r"|private\s+to\s+(?:one|a|its|each)\s+(?:process(?:es)?|thread|family|famil(?:y|ies)|run)\b"
                  r"|anonymous\s+(?:memory|mappings?|mmap|pages?|ranges?|device\s+(?:proofs?|evidence))\b"
                  r"|secure\s+(?:zeroing|enclave|memory)\b|safe\s+(?:values?|paths?|profiles?|dma|and\s+recovery)\b", re.I)
NEGATOR = {"not", "never", "no", "nor", "neither", "without", "cannot", "can't", "isn't", "aren't", "wasn't",
           "don't", "doesn't", "won't", "avoid", "avoids", "nothing", "none", "nobody"}
LISTED = {"or", "and", "nor", "as", "private", "privacy-preserving", "secure", "security-hardened", "safe",
          "anonymous", "untraceable", "unbreakable", "quantum-proof", "zero-knowledge"}
CLAUSE_BREAK = re.compile(r"[;:()—]|\bbut\b|\bhowever\b", re.I)
EVIDENCE = re.compile(
    r"\d+(?:[.,]\d+)*\s*(?:%|percent\b|(?:of|/)\s*\d+|x\b|(?:[KMG]i?B|B|bits?(?:/byte)?|bytes?|[munµ]?s|"
    r"sectors?|blocks?|frames?|packets?|requests?|connections?|hosts?|peers?|files?|commits?|runs?|tests?|cases?|"
    r"findings?|attempts?|queries|lines?|seconds?|minutes?|hours?|days?|LBAs?|boots?)\b)"
    r"|(?<![\w/])(?:\.{1,2}/)*(?:docs|receipts)/[\w./-]+"
    r"|`[^`\n]*(?:\bPV[1-7]\b|\btests?[/_]|_tests?\b|\btest_)[^`\n]*`")
FENCE = re.compile(r"^\s*(```|~~~)")
BLOCK_START = re.compile(r"^\s*(#{1,6}\s|[-*+]\s|\d+[.)]\s|\||>|<(?:h\d|p|li|tr|td|div)\b)", re.I)
SENTENCE_END = re.compile(r"(?<=[.!?])[\"')\]]*\s+(?=[\"'(\[`*_]*[A-Z0-9`])")
TAG = re.compile(r"<[^>\n]*>")
CODE_SPAN = re.compile(r"`[^`\n]*`|<code>.*?</code>", re.I)
PRE_OPEN = re.compile(r"<(?:pre|script|style)\b", re.I)
PRE_CLOSE = re.compile(r"</(?:pre|script|style)>", re.I)


def paragraphs(text):
    """(paragraph text, [(offset, line number)]) for the prose of a document."""
    para, marks, fenced, pre = "", [], False, False
    for n, line in enumerate(text.splitlines(), 1):
        if FENCE.match(line):
            fenced, line = not fenced, ""
        elif PRE_OPEN.search(line) or PRE_CLOSE.search(line):
            pre, line = bool(PRE_OPEN.search(line)) and not PRE_CLOSE.search(line), ""
        elif fenced or pre:
            line = ""
        line = TAG.sub(" ", CODE_SPAN.sub(lambda m: m.group(0) if m.group(0)[0] == "`" else "`code`", line)).strip()
        if para and (not line or BLOCK_START.match(line)):
            yield para, marks
            para, marks = "", []
        if line:
            marks.append((len(para), n))
            para += line + " "
    if para:
        yield para, marks


def sentences(text):
    """(line number, sentence) for every sentence of prose, in order."""
    for para, marks in paragraphs(text):
        if "WITHOUT ANY WARRANTY" in para.upper() or "GENERAL PUBLIC LICENSE" in para.upper():
            continue
        start = 0
        for piece in SENTENCE_END.split(para):
            start = para.find(piece, start)
            if piece.strip():
                yield max(n for off, n in marks if off <= start), piece.strip()
            start += len(piece)


def negated(before):
    """True when the words before a claim word deny it: 'never called private, secure or safe'."""
    clause = CLAUSE_BREAK.split(before)[-1]
    words = [w.lower() for w in re.findall(r"[\w']+(?:-[\w']+)*", clause)]
    while words and words[-1] in LISTED:
        words.pop()
    return any(w in NEGATOR for w in words[-6:])


def claims(sentence):
    """The claim words a sentence makes, outside backticks, terms of art and negations."""
    prose = CODE_SPAN.sub(lambda m: " " * len(m.group(0)), sentence)
    terms = [m.span() for m in TERM.finditer(prose)]
    return [m.group(1).lower() for m in CLAIM.finditer(prose)
            if not any(a <= m.start() < b for a, b in terms) and not negated(prose[:m.start()])]


def unbacked(text, words_only=False):
    """(line, sentence, words) for each sentence whose claims lack a measurement, and the claim count."""
    found, total, said = [], 0, list(sentences(text))
    for i, (line, sentence) in enumerate(said):
        words = [w for w in claims(sentence) if not words_only or w in NEVER]
        if not words:
            continue
        total += 1
        nearby = sentence + " " + (said[i + 1][1] if i + 1 < len(said) else "")
        bad = sorted({w for w in words if w in NEVER or not EVIDENCE.search(nearby)})
        if bad:
            found.append((line, sentence, bad))
    return found, total
