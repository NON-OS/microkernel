# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/code_pins.py on the local EVM only: the generated
userland/nonos_nox_config/src/deploy/devnet_pins.rs is what the compiled set
answers, and the two contracts that keep their deploy time (genesis) keep the
time tools/devnet.py mines them at, so the full runtime hash is the devnet
one. No transaction leaves the test EVM."""

import os
import sys

import boa

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import code_pins  # noqa: E402
import deploy_plan  # noqa: E402
import devnet  # noqa: E402
import escrow_pins  # noqa: E402


def test_the_generated_code_pins_are_the_compiled_ones():
    with open(code_pins.OUT) as f:
        assert f.read() == code_pins.render(), "run python3 -I tools/code_pins.py"


def test_genesis_is_the_time_of_the_devnet_deploy_block():
    with escrow_pins.devnet_evm():
        at, _ = escrow_pins.deploy(code_pins.clock)
        # plan() reads the token, which only the devnet EVM holds.
        cfg = dict(devnet.config(), token_final_required=False)
        order = [tx["contract"] for tx in deploy_plan.plan(cfg)["transactions"]]
        for name in ("NoxMachineBond", "NoxWorkSettlement"):
            when = devnet.FORK_TIME + devnet.BLOCK_S * (order.index(name) + 1)
            code = bytes(boa.env.get_code(at[name]))
            assert when.to_bytes(32, "big") in code, name
        s = deploy_plan._at("NoxWorkSettlement", at["NoxWorkSettlement"])
        assert s.genesis() == devnet.FORK_TIME + devnet.BLOCK_S * (order.index("NoxWorkSettlement") + 1)
