import subprocess
import sys


def run(*args):
    return subprocess.run([sys.executable, "-m", "b64tool", *map(str, args)],
                          capture_output=True, text=True)


def test_encode(tmp_path):
    src = tmp_path / "in.bin"
    out = tmp_path / "out.txt"
    src.write_bytes(b"hello, world!")
    r = run("encode", src, out)
    assert r.returncode == 0
    assert out.read_bytes() == b"aGVsbG8sIHdvcmxkIQ=="
    assert r.stdout == "wrote 20 bytes\n"


def test_roundtrip_binary(tmp_path):
    data = bytes(range(256)) * 3
    src = tmp_path / "in.bin"
    enc = tmp_path / "enc.txt"
    dec = tmp_path / "dec.bin"
    src.write_bytes(data)
    assert run("encode", src, enc).returncode == 0
    assert b"\n" not in enc.read_bytes()
    r = run("decode", enc, dec)
    assert r.returncode == 0
    assert r.stdout == "wrote 768 bytes\n"
    assert dec.read_bytes() == data


def test_decode_ignores_whitespace(tmp_path):
    enc = tmp_path / "enc.txt"
    dec = tmp_path / "dec.bin"
    enc.write_text("aGVs\nbG8s IHdv\tcmxk\nIQ==\n")
    r = run("decode", enc, dec)
    assert r.returncode == 0
    assert dec.read_bytes() == b"hello, world!"
    assert r.stdout == "wrote 13 bytes\n"


def test_url_alphabet(tmp_path):
    src = tmp_path / "in.bin"
    out = tmp_path / "out.txt"
    src.write_bytes(b"\xfb\xff\xfe")
    assert run("encode", "--url", src, out).returncode == 0
    assert out.read_bytes() == b"-__-"
    run("encode", src, out)
    assert out.read_bytes() == b"+//+"
    dec = tmp_path / "dec.bin"
    assert run("decode", "--url", tmp_path / "out.txt", dec).returncode == 1
    out.write_bytes(b"-__-")
    assert run("decode", "--url", out, dec).returncode == 0
    assert dec.read_bytes() == b"\xfb\xff\xfe"


def test_invalid_input(tmp_path):
    enc = tmp_path / "enc.txt"
    dec = tmp_path / "dec.bin"
    enc.write_text("abc$def=")
    r = run("decode", enc, dec)
    assert r.returncode == 1
    assert r.stderr.startswith("error:")
    assert not dec.exists()
    enc.write_text("abc")
    r = run("decode", enc, dec)
    assert r.returncode == 1
    assert not dec.exists()


def test_missing_input(tmp_path):
    out = tmp_path / "out.txt"
    r = run("encode", tmp_path / "missing", out)
    assert r.returncode == 1
    assert r.stderr.startswith("error:")
    assert not out.exists()
