// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice NoxProofBounty (nox/package/contracts/spec/PROOF-BOUNTY.md): a
/// reward behind a sealed Lean theorem statement, or behind hidden tests
/// whose key only the drawn jurors receive, paid to the earliest committed
/// work that a jury of bonded machines finds passes.
interface INoxProofBounty {
    enum State {
        None,
        Open,
        Judging,
        Closed
    }

    struct Bounty {
        address poster;
        bytes32 statement;
        uint256 reward;
        uint256 juryFee;
        uint256 claimLock;
        uint64 commitEnd;
        uint64 revealEnd;
        State state;
        uint8 claims;
        uint8 revealed;
        bytes32[8] claimants;
        bytes32[8] commits;
        bytes32[8] proofs;
        bool sealedTests;
        bytes32 juryId;
    }

    event Posted(
        bytes32 indexed bountyId,
        address indexed poster,
        bytes32 statement,
        uint256 reward,
        uint64 commitEnd,
        uint64 revealEnd
    );
    event Committed(
        bytes32 indexed bountyId, bytes32 indexed machineId, uint8 index, bytes32 commit
    );
    event Revealed(
        bytes32 indexed bountyId, bytes32 indexed machineId, uint8 index, bytes32 proofHash
    );
    event Judging(bytes32 indexed bountyId, bytes32 juryId);
    event Won(bytes32 indexed bountyId, bytes32 indexed machineId, bytes32 proofHash);
    event Unmet(bytes32 indexed bountyId, uint8 reason);
    event Credited(address indexed account, uint256 amount);
    event CreditWithdrawn(address indexed account, address indexed to, uint256 amount);
    event JuryFeeSet(uint256 juryFee);
    event SealKeySet(bytes32 indexed machineId, bytes32 key);
    event Sealed(
        bytes32 indexed bountyId,
        bytes32 indexed panelId,
        bytes32[5] jurors,
        bytes32[5] keys,
        bytes[5] wrapped
    );
    event Defaulted(bytes32 indexed bountyId, uint8 paidClaims);

    error BadWindows();
    error ZeroReward();
    error WrongState(State state);
    error TooEarly();
    error TooLate();
    error TooManyClaims();
    error AlreadyClaimed(bytes32 machineId);
    error NotOperator();
    error NotClaimant(bytes32 machineId);
    error CommitMismatch();
    error AlreadyRevealed(bytes32 machineId);
    error NotJury();
    error UnknownJury(bytes32 juryId);
    error NothingToWithdraw();
    error NotPoster();
    error NotSealedTests();
    error NotItsPanel(bytes32 panelId);
    error AlreadySealed(bytes32 panelId);
    error BadWrap(uint8 seat);

    function post(bytes32 statement, uint256 reward, uint64 commitEnd, uint64 revealEnd)
        external
        returns (bytes32 bountyId);
    function postSealed(bytes32 vaultCommit, uint256 reward, uint64 commitEnd, uint64 revealEnd)
        external
        returns (bytes32 bountyId);
    function setSealKey(bytes32 machineId, bytes32 key) external;
    function seal(bytes32 bountyId, bytes32 panelId, bytes[5] calldata wrapped) external;
    function sealKey(bytes32 machineId) external view returns (bytes32);
    function sealOf(bytes32 panelId) external view returns (bytes32);
    function commit(bytes32 bountyId, bytes32 machineId, bytes32 commit_) external;
    function reveal(bytes32 bountyId, bytes32 machineId, bytes32 proofHash, bytes32 salt) external;
    function judge(bytes32 bountyId) external returns (bytes32 juryId);
    function withdrawCredit(address to) external;
    function setJuryFee(uint256 juryFee) external;
    function bountyOf(bytes32 bountyId) external view returns (Bounty memory);
    function credit(address account) external view returns (uint256);
    function totalCredit() external view returns (uint256);
    function held() external view returns (uint256);
}
