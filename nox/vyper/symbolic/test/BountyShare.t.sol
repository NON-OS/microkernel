// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity ^0.8.20;

import {VyperBytecode} from "../src/VyperBytecode.sol";

interface IShare {
    function seed(uint256 amount) external;
    function share(uint256 amount, address[] calldata to) external;
    function credit(address a) external view returns (uint256);
    function totalCredit() external view returns (uint256);
    function held() external view returns (uint256);
}

/// The bond and jury the bounty's money module pairs with at construction:
/// every address is a client, and the jury names whoever asks.
contract PairedBond {
    function isClient(address) external pure returns (bool) {
        return true;
    }

    function jury() external view returns (address) {
        return address(this);
    }

    function clients(uint256) external view returns (address) {
        return msg.sender;
    }
}

/// @notice halmos checks of the proof bounty's equal shares on the compiled
/// bytecode, for every amount and every recipient: Bounty.lean `shares_amt`
/// (shares lose and make nothing), on which `payout_whole` rests.
contract BountyShareSymbolic {
    address internal constant TREASURY = address(0x7ea5);
    IShare internal s;

    function setUp() public {
        PairedBond b = new PairedBond();
        bytes memory code = abi.encodePacked(
            VyperBytecode.PROOF_SHARE_HARNESS, abi.encode(address(b), address(b), TREASURY)
        );
        address a;
        assembly {
            a := create(0, add(code, 0x20), mload(code))
        }
        require(a != address(0), "deploy failed");
        s = IShare(a);
    }

    /// Three shares and the remainder credit exactly the amount, out of
    /// exactly as much held, whoever the recipients are.
    function check_shares_whole(uint256 amount, address a, address b, address c) public {
        s.seed(amount);
        address[] memory to = new address[](3);
        (to[0], to[1], to[2]) = (a, b, c);
        s.share(amount, to);
        assert(s.totalCredit() == amount && s.held() == 0);
    }

    /// Distinct recipients get equal shares and the treasury what is left,
    /// under one wei per recipient.
    function check_shares_equal(uint256 amount, address a, address b) public {
        vm_assume(a != b && a != TREASURY && b != TREASURY);
        s.seed(amount);
        address[] memory to = new address[](2);
        (to[0], to[1]) = (a, b);
        s.share(amount, to);
        uint256 each = s.credit(a);
        assert(each == amount / 2 && s.credit(b) == each && s.credit(TREASURY) == amount - 2 * each);
        assert(s.credit(TREASURY) < 2);
    }

    /// With no one to share it, all of it to the treasury.
    function check_shares_none(uint256 amount) public {
        s.seed(amount);
        s.share(amount, new address[](0));
        assert(s.credit(TREASURY) == amount && s.totalCredit() == amount && s.held() == 0);
    }

    function vm_assume(bool c) internal pure {
        if (!c) {
            assembly {
                stop()
            }
        }
    }
}
