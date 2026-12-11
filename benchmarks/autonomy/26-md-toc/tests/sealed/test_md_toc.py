import subprocess
import sys

DOC = """# Project Title

Intro text with a #hashtag.

## Getting Started!

### Install & Run

```
# not a heading
## also not
```

## API (v2.0)

#NoSpace is not a heading

## Getting Started

####### seven hashes is not a heading
"""


def run(*args):
    return subprocess.run([sys.executable, "-m", "mdtoc", *map(str, args)],
                          capture_output=True, text=True)


def write(tmp_path, text):
    p = tmp_path / "README.md"
    p.write_text(text)
    return p


def test_full_toc(tmp_path):
    r = run(write(tmp_path, DOC))
    assert r.returncode == 0
    assert r.stdout == (
        "- [Project Title](#project-title)\n"
        "  - [Getting Started!](#getting-started)\n"
        "    - [Install & Run](#install--run)\n"
        "  - [API (v2.0)](#api-v20)\n"
        "  - [Getting Started](#getting-started-1)\n"
    )


def test_max_depth(tmp_path):
    r = run(write(tmp_path, DOC), "--max-depth", "1")
    assert r.stdout == "- [Project Title](#project-title)\n"


def test_hidden_headings_still_count_for_slugs(tmp_path):
    text = "### Setup\n## Setup\n## Setup\n# Done_ok\n"
    r = run(write(tmp_path, text), "--max-depth", "2")
    assert r.stdout == ("  - [Setup](#setup-1)\n"
                        "  - [Setup](#setup-2)\n"
                        "- [Done_ok](#done_ok)\n")


def test_no_headings(tmp_path):
    r = run(write(tmp_path, "just text\n```\n# hidden\n```\n"))
    assert r.returncode == 0
    assert r.stdout == ""


def test_title_is_stripped(tmp_path):
    r = run(write(tmp_path, "##   Spaced   Out   \n"))
    assert r.stdout == "  - [Spaced   Out](#spaced---out)\n"


def test_missing_file(tmp_path):
    r = run(tmp_path / "nope.md")
    assert r.returncode == 1
    assert r.stdout == ""
    assert r.stderr != ""
    assert "No module named" not in r.stderr
