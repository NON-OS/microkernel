// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice NoxJury's interface (abi/NOX_WORK_V1.md section 9). The jury holds
/// no funds; the settlement pays from what each verdict reports.
interface INoxJury {
    enum PanelState {
        None,
        Open,
        Drawn,
        Resolved,
        Failed
    }

    struct Panel {
        uint8 subjectKind;
        uint8 round;
        PanelState state;
        uint8 seated;
        uint8 revealed;
        uint64 drawBlock;
        uint64 commitEnd;
        uint64 revealEnd;
        bytes32 subjectId;
        uint256 seat;
        bytes32[5] jurors;
        bytes32[5] commits;
        uint256[5] votes;
        bytes32[] exclude;
    }

    event JuryOpened(
        bytes32 indexed juryId, uint8 subjectKind, bytes32 indexed subjectId, uint64 drawBlock
    );
    event JuryDrawn(bytes32 indexed juryId, bytes32[5] jurors);
    event VoteCommitted(bytes32 indexed juryId, bytes32 indexed machineId);
    event VoteRevealed(bytes32 indexed juryId, bytes32 indexed machineId, uint256 vote);
    event Verdict(bytes32 indexed juryId, uint256 outcome, uint8 majority);
    event JuryFailed(bytes32 indexed juryId);

    error NotSettlement();
    error NotPaired();
    error UnknownJury(bytes32 juryId);
    error WrongState();
    error TooEarly();
    error TooLate();
    error NotJuror();
    error NotOperator();
    error AlreadyVoted();
    error BadReveal();

    function open(uint8 subjectKind, bytes32 subjectId, bytes32[] calldata exclude)
        external
        returns (bytes32 juryId);
    function draw(bytes32 juryId) external;
    function commitVote(bytes32 juryId, bytes32 machineId, bytes32 commit) external;
    function revealVote(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt) external;
    function resolve(bytes32 juryId) external;
    function panelOf(bytes32 juryId) external view returns (Panel memory);
    function settlement() external view returns (address);
    function isClient(address who) external view returns (bool);
    function clientOf(bytes32 juryId) external view returns (address);
}

/// @notice What the settlement exposes to the jury: the verdict callback.
interface IVerdictSink {
    function onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] calldata winners)
        external;
    function jury() external view returns (address);
}
