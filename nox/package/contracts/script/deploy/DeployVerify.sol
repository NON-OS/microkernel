// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxProofBounty} from "../../src/NoxProofBounty.sol";
import {NoxReleaseRegistry} from "../../src/NoxReleaseRegistry.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {DeployConfig} from "./DeployConfig.sol";

/// @notice What must hold once the five contracts exist: each is paired
/// with the others and holds exactly the roles and parameters configured.
library DeployVerify {
    struct Deployed {
        NoxMachineBond bond;
        NoxWorkSettlement work;
        NoxJury jury;
        NoxReleaseRegistry registry;
        NoxProofBounty proofs;
    }

    error Mismatch(string what);

    function check(Deployed memory d, DeployConfig.Config memory c) internal view {
        _is(d.bond.settlement() == address(d.work), "bond settlement");
        _is(d.bond.jury() == address(d.jury), "bond jury");
        _is(
            d.bond.isClient(address(d.registry)) && d.bond.isClient(address(d.proofs)),
            "bond clients"
        );
        _is(d.jury.settlement() == address(d.work), "jury settlement");
        _is(
            d.jury.isClient(address(d.registry)) && d.jury.isClient(address(d.proofs)),
            "jury clients"
        );
        _is(address(d.work.jury()) == address(d.jury), "settlement jury");
        _is(address(d.registry.jury()) == address(d.jury), "registry jury");
        _is(address(d.proofs.jury()) == address(d.jury), "proof bounty jury");
        address[4] memory guarded =
            [address(d.bond), address(d.work), address(d.registry), address(d.proofs)];
        for (uint256 i; i < 4; ++i) {
            Guarded g = Guarded(guarded[i]);
            _is(g.timelock() == c.timelock, "timelock");
            _is(g.guardian() == c.guardian, "guardian");
            _is(!g.paused(), "paused at birth");
        }
        _is(address(d.bond.nox()) == c.nox && address(d.jury.nox()) == c.nox, "token");
        _is(d.bond.minBond() == c.minBond && d.bond.cap() == c.bondCap, "bond parameters");
        _is(d.work.feeBps() == c.feeBps && d.work.cap() == c.settleCap, "settlement fee or cap");
        _is(d.work.juryFee() == c.juryFee && d.proofs.juryFee() == c.juryFee, "jury fees");
        _is(d.registry.stake() == c.anchorStake, "anchor stake");
    }

    function _is(bool ok, string memory what) private pure {
        if (!ok) revert Mismatch(what);
    }
}
