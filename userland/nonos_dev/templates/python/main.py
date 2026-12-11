"""A NØNOS app: it counts its runs in a file of its own and says how many."""

import sys
from pathlib import Path

runs_file = Path("runs")
try:
    runs = int(runs_file.read_text().strip())
except FileNotFoundError:
    runs = 0
except (OSError, ValueError) as why:
    sys.exit(f"app-name: runs: {why}")
runs += 1
runs_file.write_text(f"{runs}\n")
print(f"app-name has run {runs} time(s)")
