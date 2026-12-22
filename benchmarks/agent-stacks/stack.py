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
"""Goose, the stack compared, and the llama-server both it and the forge
ask. Goose reaches the model as an OpenAI-compatible provider on the
loopback; its key is a placeholder the local server never reads, so no
account or key exists anywhere in a run. Each project gets a home of its
own, so no configuration, memory or session carries from one to the next."""

import os
import subprocess
import time
import urllib.request

PORT = 18080
PLACEHOLDER = "local"
ASK = ("\n\nWrite every file this asks for under the current directory. The tests that "
       "will judge it are not shown; do not ask questions, finish the work.")


def server(llama_server, model, ctx, log, threads=8):
    """llama-server on the loopback with `threads` threads, once it answers
    its health check."""
    p = subprocess.Popen([llama_server, "-m", model, "--host", "127.0.0.1", "--port", str(PORT),
                          "-c", str(ctx), "-t", str(threads), "--jinja"], stdout=log, stderr=subprocess.STDOUT)
    for _ in range(600):
        try:
            if urllib.request.urlopen(f"http://127.0.0.1:{PORT}/health", timeout=2).status == 200:
                return p
        except OSError:
            time.sleep(1)
    p.kill()
    raise RuntimeError("llama-server did not answer its health check in 600 s")


def env(home, model_name):
    return dict(os.environ, HOME=home, GOOSE_PROVIDER="openai", GOOSE_MODEL=model_name,
                OPENAI_HOST=f"http://127.0.0.1:{PORT}", OPENAI_API_KEY=PLACEHOLDER,
                GOOSE_DISABLE_KEYRING="1", GOOSE_TELEMETRY_ENABLED="false")


def run(goose, prompt, tree, home, model_name, timeout, max_turns, log):
    """Goose on one project in `tree`; the seconds it took, or None when it
    was stopped at `timeout`."""
    argv = [goose, "run", "--no-session", "--with-builtin", "developer", "--max-turns", str(max_turns),
            "-t", prompt + ASK]
    t0 = time.perf_counter()
    try:
        subprocess.run(argv, cwd=tree, env=env(home, model_name), stdout=log, stderr=subprocess.STDOUT,
                       timeout=timeout, check=False)
    except subprocess.TimeoutExpired:
        return None
    return time.perf_counter() - t0
