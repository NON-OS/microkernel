#!/usr/bin/env bash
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

# The mainnet shielded pool, its real contract, on a local fork.
#
#   tools/nonos_qemu/pool_run.sh                 the moves of the pool wallet
#   tools/nonos_qemu/pool_run.sh --hold 0xADDR   then keep the fork for a guest
#
# Starts anvil on 127.0.0.1 as pool_fork.py says, past the block of the pool,
# checks it, and runs tests/fork.rs of userland/shield_pool_wallet there: a
# deposit of ETH and NOX, an insert, a private payment, a withdrawal, a claim
# and a restore. anvil reads mainnet through FORK_URL and sends it nothing.
# With --hold it funds ADDR, the account of the wallet in the guest, says how
# to boot a development image on the fork, and waits for Ctrl-C.
#
# PORT (8545), FORK_URL and FORK_BLOCK (26627896) can be set.
#
# It needs:
#   anvil    Foundry 1.10.1, the version the pool's own tests name; it has to
#            know --hardfork osaka.
#   RPC      FORK_URL, a mainnet node that answers eth_getLogs, eth_call and
#            eth_getProof at FORK_BLOCK. The run stops at the first read of a
#            node that keeps no state that old: name an archive node then.
#   disk     under 1 GB for the build in CARGO_TARGET_DIR, and what anvil
#            keeps of the fork under ~/.foundry/cache, not measured yet.
#   memory   about 1 GB while a proof is made; one build job.
#   minutes  not measured yet: a release build, then five to eight proofs.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
port=${PORT:-8545}
url=${FORK_URL:-https://mainnet.gateway.tenderly.co}
block=${FORK_BLOCK:-26627896}
node=http://127.0.0.1:$port
sender=0x5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e
guest=

if [ $# -gt 0 ]; then
    if [ $# -ne 2 ] || [ "$1" != --hold ]; then
        echo "usage: pool_run.sh [--hold 0xADDRESS]" >&2
        exit 2
    fi
    guest=$2
fi
for tool in anvil cargo python3; do
    command -v "$tool" >/dev/null || { echo "pool_run: $tool is not on PATH" >&2; exit 1; }
done
if (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo "pool_run: port $port is taken; set PORT" >&2
    exit 1
fi

anvil --host 127.0.0.1 --port "$port" --chain-id 31337 --hardfork osaka \
    --fork-url "$url" --fork-block-number "$block" --silent &
anvil_pid=$!
trap 'kill "$anvil_pid" 2>/dev/null || true' EXIT
for _ in $(seq 120); do
    kill -0 "$anvil_pid" 2>/dev/null || { echo "pool_run: anvil ended" >&2; exit 1; }
    if (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then break; fi
    sleep 0.5
done

python3 -I "$root/tools/nonos_qemu/pool_fork.py" "$node" "$sender"
(cd "$root/userland/shield_pool_wallet" &&
    NOX_SHIELD_NODE=$node cargo test --locked --release -j1 --test fork -- --ignored --nocapture)

if [ -n "$guest" ]; then
    python3 -I "$root/tools/nonos_qemu/pool_fork.py" "$node" "$guest"
    cat <<EOF
The fork stays up at $node. In another terminal, from $root:
  nix run .#seal -- --profile dev
  nix run .#qemu -- --profile dev --dev-chain $port
In the wallet, pick Local dev chain in Settings, then Deposit, Insert waiting,
Send, Withdraw, and restore from the words. Ctrl-C here ends the fork.
EOF
    wait "$anvil_pid"
fi
