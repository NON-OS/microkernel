# Gas of NoxReleaseRegistry

Measured as [`../GAS.md`](../GAS.md) says.

Deployment: 1,916,102 gas. Runtime code 8,204 bytes, 16,372 under the EIP-170 limit of 24,576.

| function | kind | calls | min | median | max |
|---|---|---:|---:|---:|---:|
| `MAX_ATTESTERS()` | view | 0 | no direct test call | | |
| `QUORUM()` | view | 0 | no direct test call | | |
| `SUBJECT_RELEASE()` | view | 3 | 810 | 810 | 810 |
| `WINDOW()` | view | 1 | 612 | 612 | 612 |
| `anchorOf(bytes32)` | view | 1 | 11,815 | 11,815 | 11,815 |
| `attest(bytes32,bytes32,bytes32)` | write | 14,040 | 25,260 | 43,641 | 295,228 |
| `attestationOf(bytes32,bytes32)` | view | 0 | no direct test call | | |
| `bond()` | view | 0 | no direct test call | | |
| `challenge(bytes32,bytes32)` | write | 13,617 | 24,909 | 35,504 | 526,666 |
| `challenges(bytes32)` | view | 5 | 2,869 | 2,869 | 2,869 |
| `claimOf(bytes32)` | view | 7 | 21,022 | 23,293 | 25,564 |
| `claimOfJury(bytes32)` | view | 0 | no direct test call | | |
| `credit(address)` | view | 12 | 3,023 | 3,023 | 3,023 |
| `guardian()` | view | 0 | no direct test call | | |
| `held()` | view | 11 | 2,671 | 2,671 | 2,671 |
| `jury()` | view | 0 | no direct test call | | |
| `juryFee()` | view | 1 | 2,737 | 2,737 | 2,737 |
| `nox()` | view | 0 | no direct test call | | |
| `onVerdict(bytes32,uint256,bool,address[])` | write | 2 | 27,659 | 28,947 | 30,235 |
| `pause()` | write | 4 | 21,666 | 44,904 | 44,904 |
| `paused()` | view | 2 | 2,459 | 2,459 | 2,459 |
| `publish(bytes32,bytes32,bytes32)` | write | 30 | 24,602 | 138,751 | 138,763 |
| `releaseLock(bytes32,bytes32)` | write | 13,687 | 30,185 | 30,209 | 91,035 |
| `reproduced(bytes32,bytes32)` | view | 5 | 2,718 | 7,079 | 7,079 |
| `setFees(uint256,uint256)` | write | 3 | 22,160 | 33,005 | 33,005 |
| `stake()` | view | 1 | 2,360 | 2,360 | 2,360 |
| `timelock()` | view | 0 | no direct test call | | |
| `totalCredit()` | view | 8 | 2,693 | 2,693 | 2,693 |
| `treasury()` | view | 0 | no direct test call | | |
| `unpause()` | write | 4 | 21,378 | 21,853 | 22,329 |
| `windowEnd(bytes32)` | view | 0 | no direct test call | | |
| `withdrawCredit(address)` | write | 13,479 | 29,252 | 29,264 | 81,848 |
