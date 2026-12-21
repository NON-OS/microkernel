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
"""Each client started fresh, with a state directory of its own so no
consensus or guard carries over from a run before, and the seconds until
it says it can carry traffic: C Tor's `Bootstrapped 100%`, Arti's
`Sufficiently bootstrapped`, the Nym client's `Client startup finished!`. The SOCKS ports sit apart from the QEMU
ports the runner keeps for boots."""

import os
import subprocess
import threading
import time

PORTS = {"tor": 19050, "arti": 19150, "nym": 19250}
READY = {"tor": "Bootstrapped 100%", "arti": "Sufficiently bootstrapped", "nym": "Client startup finished!"}


def command(client, pins, arti_bin, work):
    """The argv and environment that start `client` with its state in `work`."""
    port = PORTS[client]
    if client == "tor":
        torrc = os.path.join(work, "torrc")
        with open(torrc, "w") as f:
            f.write(f"SocksPort {port}\nDataDirectory {work}/data\nLog notice stdout\n")
        tor_dir = os.path.join(pins, "tor")
        return [os.path.join(tor_dir, "tor"), "-f", torrc], dict(os.environ, LD_LIBRARY_PATH=tor_dir)
    if client == "nym":
        # Its state lives under HOME, which nym.init set up in `work`.
        return ([os.path.join(pins, "nym-socks5-client"), "run", "--id", "bench", "-p", str(port)],
                dict(os.environ, HOME=work))
    argv = [arti_bin, "proxy", "-p", str(port), "-o", f'storage.cache_dir="{work}/cache"',
            "-o", f'storage.state_dir="{work}/state"']
    # Arti refuses to start as root; a runner that is root says so to it,
    # and one that is not keeps the refusal.
    if os.geteuid() == 0:
        argv += ["-o", "application.allow_running_as_root=true"]
    return argv, dict(os.environ)


def start(argv, env, marker, log_path, timeout):
    """(the process, seconds to `marker` or None when it never came). Every
    line it prints goes to `log_path`, before and after the marker."""
    log = open(log_path, "w")
    t0 = time.perf_counter()
    p = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    seen = threading.Event()
    took = []

    def watch():
        for line in p.stdout:
            log.write(line)
            log.flush()
            if not seen.is_set() and marker in line:
                took.append(time.perf_counter() - t0)
                seen.set()
        p.stdout.close()
        log.close()

    threading.Thread(target=watch, daemon=True).start()
    seen.wait(timeout)
    return p, (took[0] if took else None)


def stop(p):
    p.terminate()
    try:
        p.wait(timeout=30)
    except subprocess.TimeoutExpired:
        p.kill()
