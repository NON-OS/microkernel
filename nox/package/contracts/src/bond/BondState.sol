// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";
import {DrawTree} from "../lib/DrawTree.sol";
import {Guarded} from "../common/Guarded.sol";

/// @notice Storage, immutables and the shared helpers of NoxMachineBond. Every
/// other bond module reads and writes machines only through this contract.
abstract contract BondState is INoxMachineBond, Guarded, ReentrancyGuard {
    using DrawTree for DrawTree.Tree;

    uint64 public constant EXIT_DELAY = 21 days;
    /// How long new bond waits before it weighs in the jury draw.
    uint64 public constant WARMUP = 7 days;
    uint256 internal constant ACC = 1e18;
    /// A draw weight counts at most this many times the minimum bond (J2).
    uint256 public constant DRAW_CAP_MULT = 6;
    /// New jury work starts only while this many machines had draw weight
    /// when the epoch began (J2).
    uint256 public constant MIN_JURY_MACHINES = 25;

    IERC20 public immutable nox;
    address public immutable treasury;
    address public immutable settlement;
    address public immutable jury;

    uint256 public minBond;
    uint256 public cap;
    uint256 public totalBonded;
    uint256 public totalActiveBond;
    uint256 public accRewardPerBond;
    uint256 public undistributed;
    uint32 internal slots;

    mapping(bytes32 => Machine) internal machines;
    mapping(uint32 => bytes32) internal machineAtSlot;
    mapping(bytes32 => mapping(uint32 => bytes32)) public attestedRelease;
    mapping(bytes32 => Release) public releases;
    mapping(address => uint256) public credit;
    /// Contracts besides the settlement and the jury that may lock and
    /// slash, fixed at construction (abi/NOX_WORK_V1_2.md).
    mapping(address => bool) public isClient;
    /// Bond added but not yet in the draw tree, and when it may enter.
    mapping(bytes32 => uint256) public warming;
    mapping(bytes32 => uint64) public warmAt;
    DrawTree.Tree internal tree;
    /// The draw weight each machine has in the tree now (J2).
    mapping(bytes32 => uint256) public drawn;
    /// The epoch tag in which the machine was last recorded as a loss of
    /// draw weight: one machine is recorded once an epoch, however often
    /// its weight falls and returns.
    mapping(bytes32 => uint256) internal downAt;
    /// Each machine as it stood when the current epoch began, for the jury
    /// draw (review J1): free bond in bits 0..95, the seats reserved on it
    /// in this epoch in 96..191, the epoch tag (its number plus one) in
    /// 192..223 and the status in 224..231. Written before any change of the
    /// status, bond, locks or owing of the machine in a later epoch.
    mapping(bytes32 => uint256) internal start;
    /// Seat bond a machine still owes: the part of a jury seat its free bond
    /// could not lock when it was seated (bits 0..95), and the part of a
    /// forfeited seat not yet taken (debt, bits 96..191).
    mapping(bytes32 => uint256) public owing;

    uint256 internal constant AMOUNT_MAX = 2 ** 96 - 1;
    uint256 internal constant TAG_MAX = 2 ** 32 - 1;

    constructor(
        IERC20 nox_,
        address treasury_,
        address settlement_,
        address jury_,
        address[] memory clients_
    ) {
        if (address(nox_) == address(0) || treasury_ == address(0)) {
            revert ZeroAddress();
        }
        if (settlement_ == address(0) || jury_ == address(0)) revert ZeroAddress();
        nox = nox_;
        treasury = treasury_;
        settlement = settlement_;
        jury = jury_;
        for (uint256 i; i < clients_.length; ++i) {
            if (clients_[i] == address(0)) revert ZeroAddress();
            isClient[clients_[i]] = true;
        }
    }

    /// @dev The settlement or a client fixed at construction. The jury holds
    /// seats through seat and unseat, not lock and unlock (review J1).
    function _locker(address who) internal view returns (bool) {
        return who == settlement || isClient[who];
    }

    /// @dev Who may slash after a lost jury: a locker or the jury.
    function _slasher(address who) internal view returns (bool) {
        return _locker(who) || who == jury;
    }

    function _tag() internal view returns (uint256) {
        return block.number / DrawTree.EPOCH_BLOCKS + 1;
    }

    function _seatOwed(bytes32 machineId) internal view returns (uint256) {
        return owing[machineId] & AMOUNT_MAX;
    }

    function _seatDebt(bytes32 machineId) internal view returns (uint256) {
        return (owing[machineId] >> 96) & AMOUNT_MAX;
    }

    function _setOwing(bytes32 machineId, uint256 owed, uint256 debt) internal {
        if (owed > AMOUNT_MAX || debt > AMOUNT_MAX) revert AmountOutOfRange();
        owing[machineId] = owed | (debt << 96);
    }

    /// @dev Bond neither locked nor owed to a seat.
    function _freeNow(bytes32 machineId) internal view returns (uint256) {
        Machine storage m = machines[machineId];
        uint256 held = m.locked + _seatOwed(machineId) + _seatDebt(machineId);
        return held >= m.bond ? 0 : m.bond - held;
    }

    /// @dev Records the machine as it stands, once per epoch, before it changes.
    function _touch(bytes32 machineId) internal {
        uint256 w = start[machineId];
        uint256 t = _tag();
        if ((w >> 192) & TAG_MAX < t) {
            uint256 free = _freeNow(machineId);
            if (free > AMOUNT_MAX) revert AmountOutOfRange();
            start[machineId] = free | (t << 192) | (uint256(machines[machineId].status) << 224);
        }
    }

    /// @dev The machine may take a seat of `seat` in this epoch: active when
    /// the epoch began, on a release that counts now, with free bond at the
    /// epoch start covering the seats reserved on it in this epoch and this.
    function _drawable(bytes32 machineId, uint256 seat) internal view returns (bool) {
        uint256 w = start[machineId];
        Machine storage m = machines[machineId];
        uint256 status = uint256(m.status);
        uint256 free = _freeNow(machineId);
        uint256 seated = 0;
        if ((w >> 192) & TAG_MAX >= _tag()) {
            status = (w >> 224) & 255;
            free = w & AMOUNT_MAX;
            seated = (w >> 96) & AMOUNT_MAX;
        }
        if (status != uint256(Status.Active) || !_live(m.release)) return false;
        return free >= seated + seat;
    }

    /// @dev Counts a seat taken in this epoch against the start bond.
    function _reserve(bytes32 machineId, uint256 seat) internal {
        _touch(machineId);
        uint256 w = start[machineId];
        uint256 seated = ((w >> 96) & AMOUNT_MAX) + seat;
        if (seated > AMOUNT_MAX) revert AmountOutOfRange();
        start[machineId] = (w & ~(AMOUNT_MAX << 96)) | (seated << 96);
    }

    function _machine(bytes32 machineId) internal view returns (Machine storage m) {
        m = machines[machineId];
        if (m.status == Status.None) revert UnknownMachine(machineId);
    }

    function _live(bytes32 release) internal view returns (bool) {
        Release storage r = releases[release];
        return r.published && !r.revoked;
    }

    function _pending(Machine storage m) internal view returns (uint256) {
        if (m.status != Status.Active) return 0;
        return m.bond * accRewardPerBond / ACC - m.rewardDebt;
    }

    /// @dev Moves a machine's accrued slash share into its owner's credit.
    /// Call before any change to its bond or status, then _rebase after.
    function _harvest(Machine storage m) internal {
        uint256 due = _pending(m);
        if (due != 0) credit[m.owner] += due;
    }

    function _rebase(Machine storage m) internal {
        m.rewardDebt = m.status == Status.Active ? m.bond * accRewardPerBond / ACC : 0;
    }

    /// @dev New bond joins the slash-share base at once and the draw tree
    /// only after WARMUP (warm), so a bond added just before a draw buys no
    /// seat. Adding more restarts the wait for all of it still warming.
    function _weighIn(bytes32 machineId, uint256 amount) internal {
        totalActiveBond += amount;
        // Bond whose warmup has passed is warmed first: new bond never delays it.
        uint256 w = (block.timestamp >= warmAt[machineId] ? 0 : warming[machineId]) + amount;
        uint64 at = uint64(block.timestamp) + WARMUP;
        (warming[machineId], warmAt[machineId]) = (w, at);
        emit Warming(machineId, w, at);
    }

    /// @dev Takes all the bond of an active machine out of the slash-share
    /// base, warm or not; the draw follows at the next _sync.
    function _weighOut(bytes32 machineId, Machine storage m) internal {
        totalActiveBond -= m.bond;
        warming[machineId] = 0;
    }

    /// @dev Takes `amount` out of the bond of an active or exiting machine,
    /// with the draw, warming and reward accounting a smaller bond needs.
    function _cut(bytes32 machineId, uint256 amount) internal {
        Machine storage m = machines[machineId];
        _harvest(m);
        if (m.status == Status.Active) {
            uint256 w = warming[machineId];
            uint256 cold = amount < w ? amount : w;
            warming[machineId] = w - cold;
            totalActiveBond -= amount;
        }
        m.bond -= amount;
        totalBonded -= amount;
        _rebase(m);
        _sync(machineId);
        emit Forfeited(machineId, amount);
        emit BondChanged(machineId, m.bond, m.locked);
    }

    /// @dev Free bond pays first what the machine owes its seats, into the
    /// seat locks, then its debt from forfeited seats, which is taken and
    /// returned (review J1). Nothing for a slashed or closed machine.
    function _settle(bytes32 machineId) internal returns (uint256 taken) {
        Machine storage m = machines[machineId];
        if (m.status != Status.Active && m.status != Status.Exiting) return 0;
        uint256 owed = _seatOwed(machineId);
        uint256 debt = _seatDebt(machineId);
        if (owed == 0 && debt == 0) return 0;
        _touch(machineId);
        uint256 raw = m.bond > m.locked ? m.bond - m.locked : 0;
        uint256 paid = owed < raw ? owed : raw;
        taken = debt < raw - paid ? debt : raw - paid;
        _setOwing(machineId, owed - paid, debt - taken);
        m.locked += paid;
        if (taken != 0) _cut(machineId, taken);
        _sync(machineId);
    }

    /// @dev The weight the machine should have in the draw tree now (J2):
    /// zero unless active, with free bond at least the seat lock and warmed
    /// bond at least the minimum bond, its release live; then the warmed
    /// bond, capped at DRAW_CAP_MULT times the minimum bond.
    function _drawWeight(bytes32 machineId) internal view returns (uint256) {
        Machine storage m = machines[machineId];
        if (m.status != Status.Active) return 0;
        uint256 warmed = m.bond - warming[machineId];
        if (warmed < minBond || _freeNow(machineId) < minBond / 10) return 0;
        if (!_live(m.release)) return 0;
        uint256 cap_ = DRAW_CAP_MULT * minBond;
        return warmed < cap_ ? warmed : cap_;
    }

    /// @dev Brings the draw tree and the count of slots with weight to the
    /// weight the machine should have now. Called after every change of its
    /// status, bond, warming, locks, owing or release, and by prune.
    function _sync(bytes32 machineId) internal {
        uint256 want = _drawWeight(machineId);
        uint256 had = drawn[machineId];
        if (want == had) return;
        uint256 slot = machines[machineId].slot;
        if (want > had) tree.add(slot, want - had);
        else tree.sub(slot, had - want);
        if (had == 0) {
            tree.countStep(true, false);
        } else if (want == 0) {
            uint256 tag = DrawTree.epochTag();
            bool first = downAt[machineId] != tag;
            if (first) downAt[machineId] = tag;
            tree.countStep(false, first);
        }
        drawn[machineId] = want;
    }

    function _distribute(uint256 amount) internal {
        uint256 pot = amount + undistributed;
        if (totalActiveBond == 0) {
            undistributed = 0;
            credit[treasury] += pot;
            return;
        }
        uint256 perBond = pot * ACC / totalActiveBond;
        accRewardPerBond += perBond;
        undistributed = pot - perBond * totalActiveBond / ACC;
    }

    function _withinCap(uint256 added) internal view {
        uint256 total = totalBonded + added;
        if (total > cap) revert OverCap(total, cap);
    }
}
