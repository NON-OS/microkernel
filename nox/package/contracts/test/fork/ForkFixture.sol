// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The NOX V3_1 token's governance calls a fork test makes as the
/// Safe. They exist only on the local fork.
interface INoxV31 is IERC20 {
    function setFees(uint16, uint16, uint16, uint16, uint16, uint16, uint16) external;
    function setExemptions(address account, bool fee, bool limits) external;
    function setBlacklist(address account, bool listed) external;
    function feeExempt(address account) external view returns (bool);
    function noxVersion() external pure returns (string memory);
}

/// @notice The work contracts on a local fork of Ethereum mainnet at a
/// pinned block, against the live NOX V3_1 bytecode. The Safe and the
/// Uniswap pair are impersonated on the fork only, to set the token up as
/// the launch checklist would and to hand test accounts NOX.
abstract contract ForkFixture is WorkFixture {
    uint256 internal constant BLOCK = 26_550_773;
    INoxV31 internal constant NOX = INoxV31(0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA);
    address internal constant SAFE = 0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc;
    address internal constant PAIR = 0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B;

    function clock() internal virtual override {
        vm.createSelectFork(vm.rpcUrl("mainnet"), BLOCK);
    }

    function token() internal pure override returns (IERC20) {
        return NOX;
    }

    /// @dev A transfer out of the pair is a buy, which V3_1 charges nothing.
    function mint(address to, uint256 amount) internal override {
        vm.prank(PAIR);
        assertTrue(NOX.transfer(to, amount));
    }

    function exempt() internal {
        vm.startPrank(SAFE);
        NOX.setExemptions(address(bond), true, true);
        NOX.setExemptions(address(work), true, true);
        NOX.setExemptions(address(jury), true, true);
        NOX.setExemptions(address(registry), true, true);
        NOX.setExemptions(address(proofs), true, true);
        vm.stopPrank();
    }

    /// @dev Field 2 of setFees is the wallet-to-wallet fee, found on a
    /// fork: 300 there made 97 of 100 NOX arrive.
    function chargeTransfers(uint16 bps) internal {
        vm.prank(SAFE);
        NOX.setFees(0, 300, bps, 1000, 9000, 0, 0);
    }
}
