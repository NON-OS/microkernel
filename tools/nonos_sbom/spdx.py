# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The SPDX licences a licence text is, by the words each licence's own text
holds and no other here does. A text names none when it matches nothing, so
an unknown licence is never read as a known one.

    ids(text) -> set of SPDX ids"""

import re

# (id, phrases all present, phrases none present), on lowercased text whose
# whitespace and comment marks are one space.
RULES = (
    ("Apache-2.0", ("apache license", "version 2.0, january 2004"), ()),
    ("MIT", ("permission is hereby granted, free of charge, to any person obtaining a copy",
             "the above copyright notice and this permission notice", "shall be included in all copies"),
     ("x consortium", "of the fonts")),
    ("X11", ("permission is hereby granted, free of charge", "x consortium"), ()),
    ("ISC", ("permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted",
             "provided that the above copyright notice and this permission notice appear in all copies"), ()),
    ("0BSD", ("permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted",),
     ("provided that the above copyright notice and this permission notice appear in all copies",)),
    ("BSD-3-Clause", ("redistribution and use in source and binary forms", "neither the name"), ()),
    ("BSD-2-Clause", ("redistribution and use in source and binary forms",
                      "redistributions in binary form must reproduce the above copyright notice"),
     ("neither the name", "the name of the author may not be used", "names of its contributors may not be used")),
    ("GPL-2.0", ("gnu general public license", "version 2, june 1991", "the licenses for most software are designed to take away your freedom to share and change it"),
     ("this license, the library general public license", "this license, the lesser general public license")),
    ("GPL-3.0", ("gnu general public license", "version 3, 29 june 2007", "the gnu general public license is a free, copyleft license for software"), ()),
    ("LGPL-2.0", ("gnu library general public license", "version 2, june 1991", "this license, the library general public license"), ()),
    ("LGPL-2.1", ("gnu lesser general public license", "version 2.1, february 1999", "this license, the lesser general public license"), ()),
    ("LGPL-3.0", ("this version of the gnu lesser general public license incorporates the terms and conditions of version 3 of the gnu general public license",), ()),
    ("GPL-1.0", ("gnu general public license", "version 1, february 1989"), ()),
    ("AGPL-3.0", ("gnu affero general public license", "version 3, 19 november 2007"), ()),
    ("Artistic-1.0-Perl", ("the \"artistic license\"", "the standard version"), ()),
    ("Zlib", ("this software is provided 'as-is', without any express or implied warranty",
              "altered source versions must be plainly marked as such"), ()),
    ("bzip2-1.0.6", ("this program, \"bzip2\", the associated library \"libbzip2\"",), ()),
    ("Unlicense", ("this is free and unencumbered software released into the public domain",), ()),
    ("PSF-2.0", ("python software foundation license version 2",), ()),
    ("TCL", ("the following terms apply to all files associated with the software unless explicitly disclaimed",), ()),
    ("blessing", ("the author disclaims copyright to this source code", "here is a blessing"), ()),
    ("MPL-2.0", ("mozilla public license version 2.0",), ()),
    ("FTL", ("the freetype project license", "portions of this software are copyright"), ()),
    ("curl", ("copyright and permission notice",
              "permission to use, copy, modify, and distribute this software for any purpose with or without fee is hereby granted"), ()),
    ("Unicode-3.0", ("unicode license v3", "permission is hereby granted, free of charge, to any person obtaining a copy of data files"), ()),
    ("ZPL-2.1", ("zope public license (zpl) version 2.1",), ()),
    ("LLVM-exception", ("llvm exceptions to the apache 2.0 license",), ()),
    ("BSL-1.0", ("boost software license - version 1.0",), ()),
    ("GFDL-1.3", ("gnu free documentation license", "version 1.3"), ()),
    ("Bitstream-Vera", ("bitstream vera", "permission is hereby granted, free of charge, to any person obtaining a copy of the fonts"), ()),
)


def normal(text):
    """Lowercase, HTML tags and comment marks dropped, all whitespace one space."""
    t = re.sub(r"<[^>]+>", " ", text)
    t = re.sub(r"&quot;", '"', t)
    t = re.sub(r"(^|\n)\s*(#|//|/\*|\*/|\*|;|--|%|\.\\\")", " ", t)
    t = re.sub(r"\s\*+(?=\s)", " ", t)
    return re.sub(r"\s+", " ", t).lower()


# The notice a file under a GNU licence carries: "either version N of the
# License, or (at your option) any later version" names N-or-later. A file
# holds the full text of a licence, which cannot say "only" or "or later",
# or this notice, which says which.
LATER = re.compile(r"gnu (general|lesser general|library general) public license as published by the free "
                   r"software foundation[;,]? either version (\d(?:\.\d)?)(?: of the license)?,? or \(at your option\) any later version")
FAMILY = {"general": "GPL", "lesser general": "LGPL", "library general": "LGPL"}
# As FreeType says it: "the GNU General Public License version 2 ... (any
# later version can be used also)".
LATER_PROSE = re.compile(r"gnu (general|lesser general) public license version (\d(?:\.\d)?)(?:(?!public license).){0,120}?\(any later version can be used also\)")
# A file that names its licence by SPDX id names exactly that.
TAG = re.compile(r"spdx-license-identifier: *([a-z0-9.+ ()-]+)")
TERM = re.compile(r"[a-z0-9][a-z0-9.+-]*")
KNOWN = {i.lower(): i for i, _, _ in RULES}


def ids(text):
    t = normal(text)
    out = {i for i, yes, no in RULES if all(p in t for p in yes) and not any(p in t for p in no)}
    # The full text of a GNU licence ends with that notice as an example of
    # how to apply it, which says nothing of the work, so a file holding a
    # full text is no "or later" notice.
    if not out & {"GPL-1.0", "GPL-2.0", "GPL-3.0", "LGPL-2.0", "LGPL-2.1", "LGPL-3.0", "AGPL-3.0"}:
        for kind, n in LATER.findall(t) + LATER_PROSE.findall(t):
            n = n if "." in n else n + ".0"
            out.add(f"{FAMILY[kind]}-{n}-or-later")
    for expr in TAG.findall(t):
        for term in TERM.findall(expr):
            if term not in ("and", "or", "with"):
                out.add(KNOWN.get(term, term))
    return out
