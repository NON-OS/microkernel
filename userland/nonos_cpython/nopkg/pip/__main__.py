"""`cpython -m pip` with no packages drive: say why pip cannot run."""
import sys

sys.stderr.write(
    "pip: no packages drive is mounted at /pkg, and pip itself is on it\n"
    "  (/pkg/python/wheels). Boot this machine with a packages drive that\n"
    "  holds pip's wheel; docs/userland/package-drive/operations.md says how.\n"
)
sys.exit(1)
