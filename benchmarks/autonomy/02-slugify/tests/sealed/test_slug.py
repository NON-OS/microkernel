from slug import slugify


def test_simple():
    assert slugify("Hello World") == "hello-world"
    assert slugify("Hello, World!") == "hello-world"


def test_collapses_runs_and_trims():
    assert slugify("  Python 3.12 -- Release Notes ") == "python-3-12-release-notes"
    assert slugify("---a---b---") == "a-b"


def test_underscores_and_digits():
    assert slugify("snake_case_name 42") == "snake-case-name-42"


def test_non_ascii_is_separator():
    assert slugify("caf\u00e9 au lait") == "caf-au-lait"


def test_empty_results():
    assert slugify("") == ""
    assert slugify("!!! ???") == ""


def test_already_slug_unchanged():
    assert slugify("already-a-slug") == "already-a-slug"
