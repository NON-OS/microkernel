import argparse
import base64
import binascii
import sys


def main(argv=None):
    p = argparse.ArgumentParser(prog="b64tool")
    p.add_argument("cmd", choices=["encode", "decode"])
    p.add_argument("--url", action="store_true")
    p.add_argument("src")
    p.add_argument("dst")
    a = p.parse_args(argv)
    try:
        with open(a.src, "rb") as f:
            data = f.read()
    except OSError as e:
        print(f"error: {a.src}: {e.strerror}", file=sys.stderr)
        return 1
    if a.cmd == "encode":
        out = base64.b64encode(data)
        if a.url:
            out = out.translate(bytes.maketrans(b"+/", b"-_"))
    else:
        text = b"".join(data.split())
        if a.url:
            if b"+" in text or b"/" in text:
                print("error: invalid base64 input", file=sys.stderr)
                return 1
            text = text.translate(bytes.maketrans(b"-_", b"+/"))
        try:
            out = base64.b64decode(text, validate=True)
        except (binascii.Error, ValueError):
            print("error: invalid base64 input", file=sys.stderr)
            return 1
    with open(a.dst, "wb") as f:
        f.write(out)
    print(f"wrote {len(out)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
