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
"""tools/nonos-city-gate --size WxH --out result.json [--recorder | --agora] [options]

Boots the city development image (tools/nonos-dev-image --profile city) and
opens the City from the Terminal, on Watch. After --warm seconds it counts
the City paints over --window seconds from its [CITY-FT] lines. With
--recorder it instead returns to the live city, waits --live seconds,
rewinds 30 s, forks, opens the fork from the recordings and reads the
City [CITY-REC] verdict on the replay. With --agora it boots a second
guest from the worktree --peer-at, both with --net nat; the second city
pastes the address of the first and visits it over Nym. With --shots it takes
a screendump of each art direction after --warm seconds. With --showcase
--out is a directory: the desktop, each base app and the panels of the City,
one judged screendump each with its mean frame time (showcase.py). With
--direction NAME, one art direction: overview in two looks and a street frame
(direction.py). With --latency, the frame trace of the desktop turned on and the
pointer moved: the spread of input posted to frame flipped (latency.py).
It writes the result, the QEMU
command, the serial log and the lines it read beside --out. Run it from the
repository root."""

import argparse
import json
import sys

from .agora import run_agora
from .recorder import run_recorder
from .shots import run_shots
from .direction import run_direction
from .latency import run_latency
from .run import run
from .showcase import run_showcase


def main(argv=None):
    p = argparse.ArgumentParser(prog="nonos-city-gate", description=__doc__.split("\n\n")[0])
    p.add_argument("--size", required=True, help="the screen, WxH")
    p.add_argument("--out", required=True, help="where the result JSON goes")
    p.add_argument("--image", default="target/dev/tree/target/release/city-dev/nonos.img")
    p.add_argument("--smp", type=int, default=1)
    p.add_argument("--mem", help="the guest memory, as the QEMU wrapper takes it (256M); default the wrapper's")
    p.add_argument("--net", choices=("isolated", "nat", "off"), default="isolated")
    p.add_argument("--settle", type=int, default=90, help="seconds after the desktop is up")
    p.add_argument("--warm", type=int, default=120, help="seconds before the count")
    p.add_argument("--window", type=int, default=300, help="seconds counted")
    gate = p.add_mutually_exclusive_group()
    gate.add_argument("--recorder", action="store_true", help="the recorder gate, not the frame rate")
    gate.add_argument("--agora", action="store_true", help="the Agora gate between two guests")
    gate.add_argument("--shots", action="store_true", help="a screendump of each art direction")
    gate.add_argument("--direction", help="one art direction booted: neon-noir, phosphor or glacier; --out is a directory")
    gate.add_argument("--showcase", action="store_true", help="every base app and City panel; --out is a directory")
    gate.add_argument("--latency", action="store_true", help="input posted to frame flipped, the pointer moved")
    p.add_argument("--frame-trace", action="store_true",
                   help="with --showcase: the compositor's frame trace on, its input lines kept")
    p.add_argument("--peer-at", help="with --agora: a second worktree the other guest runs from")
    p.add_argument("--live", type=int, default=90, help="seconds on the live city before rewinding")
    p.add_argument("--apps", type=lambda v: v.split(","),
                   help="with --showcase: the apps to shoot, comma separated (showcase_apps.APPS)")
    p.add_argument("--text-size", choices=("default", "largest"), default="default",
                   help="with --showcase: the text size set in Settings first")
    p.add_argument("--motion", choices=("on", "off"), default="on",
                   help="off: Z held once the City is open, its decoration still in every frame")
    args = p.parse_args(argv)
    try:
        if args.agora and not args.peer_at:
            raise ValueError("--agora needs --peer-at, a second worktree")
        if args.agora:
            out = run_agora(args)
        elif args.recorder:
            out = run_recorder(args)
        elif args.shots:
            out = run_shots(args)
        elif args.direction:
            out = run_direction(args)
        elif args.showcase:
            out = run_showcase(args)
        elif args.latency:
            out = run_latency(args)
        else:
            out = run(args)
    except (TimeoutError, ValueError, RuntimeError) as e:
        print(f"nonos-city-gate: {e}", file=sys.stderr)
        return 1
    print(json.dumps(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
