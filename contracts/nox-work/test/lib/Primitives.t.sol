// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {FeeSplit} from "../../src/lib/FeeSplit.sol";
import {P256} from "../../src/lib/P256.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {Tags} from "../../src/lib/Tags.sol";

contract PrimitivesTest is Test {
    function test_tagsAreTheFrozenValues() public pure {
        assertEq(Tags.CHANNEL, 0xf95e9f681f7516c5560dd2a92b8923ef2f81c398b248fe4a198e639a4c29c5dd);
        assertEq(Tags.ORDER, 0x594b8b439878213a0e9d38906a542156dc8ba5805d7372e6ebe29d4fc2f057da);
        assertEq(Tags.LISTING, 0xfc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4);
        assertEq(Tags.MACHINE, 0x4b0a8e28678f37468eeb6687c2b93321e34a74f2d2789605f6df2d99223be52b);
        assertEq(Tags.ENROL, 0x0b9e3c14506040646d7cf8f48669e70031be8ddcec9bead906afca9b14559884);
        assertEq(Tags.QUOTE, 0xac44bbffc7dc33d58ff88cdbe74f0d695aca0114cb9100c9c7fb74a789d93d3d);
        assertEq(Tags.IMAGE, 0x633228099b7191b82bcf3ed5de7a0609f5d002adc3fcc10e9afb7fc069691331);
        assertEq(Tags.BOUNTY, 0x3b936c1c4de2bda4dcaa3d14dfcd2a8dbce6edc880cccc9273b3d1334eac8ba2);
        assertEq(Tags.VAULT, 0x73d3a317a97622bc1487af80d9eec9f89c80c314e4a80b88c938767317050bd6);
        assertEq(Tags.JURY, 0x00be27992531df99da948e024070dff3d3b8760f85f0dc7f1907117a15720ed4);
    }

    function test_statementTypehashIsTheFrozenValue() public pure {
        assertEq(
            Statements.TYPEHASH, 0xbf243e78bed2fab9e21076f3679039139c8f60480e9ef6b286d9ccb06e7154e0
        );
    }

    function testFuzz_feePartsSumAndStayUnderTheCap(uint128 amount, uint16 bps) public pure {
        bps = uint16(bound(bps, 0, FeeSplit.MAX_FEE_BPS));
        FeeSplit.Parts memory p = FeeSplit.split(amount, bps);
        assertEq(p.treasury + p.creators + p.work, p.fee);
        assertLe(p.fee, uint256(amount) / 10);
        assertGe(p.work, p.creators);
        assertGe(p.creators, p.treasury);
    }

    function testFuzz_p256AcceptsOnlyTheSignedDigest(uint256 key, bytes32 digest, bytes32 other)
        public
        view
    {
        key = bound(key, 1, 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632550);
        vm.assume(digest != other);
        (uint256 x, uint256 y) = vm.publicKeyP256(key);
        (bytes32 r, bytes32 s) = vm.signP256(key, digest);
        assertTrue(P256.verify(digest, r, s, bytes32(x), bytes32(y)));
        assertFalse(P256.verify(other, r, s, bytes32(x), bytes32(y)));
        assertFalse(P256.verify(digest, s, r, bytes32(x), bytes32(y)));
    }
}
