# Gas of NoxMachineBond

Measured as [`../GAS.md`](../GAS.md) says.

Deployment: 5,160,676 gas. Runtime code 22,986 bytes, 1,590 under the EIP-170 limit of 24,576.

| function | kind | calls | min | median | max |
|---|---|---:|---:|---:|---:|
| `DRAW_CAP_MULT()` | view | 0 | no direct test call | | |
| `EXIT_DELAY()` | view | 2 | 1,138 | 1,138 | 1,138 |
| `MIN_JURY_MACHINES()` | view | 0 | no direct test call | | |
| `WARMUP()` | view | 129 | 1,116 | 1,116 | 1,116 |
| `accRewardPerBond()` | view | 0 | no direct test call | | |
| `attestedRelease(bytes32,uint32)` | view | 3 | 2,417 | 2,417 | 2,417 |
| `cap()` | view | 3 | 2,559 | 2,559 | 2,559 |
| `claimRewards(bytes32)` | write | 1 | 76,282 | 76,282 | 76,282 |
| `credit(address)` | view | 18 | 3,699 | 3,699 | 3,699 |
| `drawCount()` | view | 12,743 | 0 | 0 | 4,765 |
| `drawWeight()` | view | 12,758 | 3,779 | 3,784 | 3,784 |
| `drawable(bytes32,uint256)` | view | 63,550 | 3,270 | 15,326 | 17,326 |
| `drawn(bytes32)` | view | 30 | 2,580 | 2,580 | 2,580 |
| `eip712Domain()` | view | 1,153 | 2,112 | 2,112 | 2,112 |
| `forfeit(bytes32[],uint256,address[])` | write | 5 | 29,453 | 53,944 | 257,865 |
| `freeBond(bytes32)` | view | 1 | 5,749 | 5,749 | 5,749 |
| `guardian()` | view | 0 | no direct test call | | |
| `isActive(bytes32)` | view | 16,576 | 2,944 | 7,291 | 7,291 |
| `isClient(address)` | view | 693 | 3,271 | 3,271 | 3,271 |
| `jury()` | view | 350 | 213 | 213 | 213 |
| `juryReady()` | view | 38,285 | 0 | 0 | 4,884 |
| `lock(bytes32,uint256)` | write | 9 | 25,373 | 68,400 | 221,953 |
| `machineOf(bytes32)` | view | 5,958 | 14,560 | 18,560 | 18,560 |
| `minBond()` | view | 10 | 3,043 | 3,043 | 3,043 |
| `nox()` | view | 187 | 895 | 895 | 895 |
| `operatorOf(bytes32)` | view | 139,726 | 3,141 | 3,141 | 3,141 |
| `owing(bytes32)` | view | 0 | no direct test call | | |
| `owingOf(bytes32)` | view | 10 | 3,032 | 3,032 | 3,032 |
| `ownerOf(bytes32)` | view | 42,880 | 1,307 | 5,307 | 5,307 |
| `pause()` | write | 5 | 22,121 | 45,355 | 45,355 |
| `paused()` | view | 2 | 2,812 | 2,812 | 2,812 |
| `pendingRewards(bytes32)` | view | 1 | 10,198 | 10,198 | 10,198 |
| `proveContradiction((bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes)` | write | 3 | 39,879 | 102,409 | 104,739 |
| `proveEquivocation((bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes,(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes)` | write | 3 | 45,461 | 45,824 | 118,767 |
| `prune(bytes32)` | write | 647 | 5,667 | 5,667 | 191,554 |
| `publishRelease(bytes32,bytes32,bytes32)` | write | 215 | 46,978 | 47,362 | 47,362 |
| `reattest(bytes32,bytes32,uint64,bytes,bytes32,bytes32)` | write | 1 | 90,795 | 90,795 | 90,795 |
| `reattestBound(bytes32,bytes32,uint64,(bytes32,uint8,bool,uint32,uint32),bytes,bytes32,bytes32)` | write | 1 | 239,234 | 239,234 | 239,234 |
| `register((bytes32,bytes32,bytes32,address,address,bytes32,uint64),bytes,bytes32,bytes32,uint256)` | write | 1,822 | 37,550 | 340,098 | 443,030 |
| `registerBound((bytes32,bytes32,bytes32,address,address,bytes32,uint64),(bytes32,uint8,bool,uint32,uint32),bytes,bytes32,bytes32,uint256)` | write | 2 | 558,760 | 558,760 | 558,760 |
| `releases(bytes32)` | view | 0 | no direct test call | | |
| `requestExit(bytes32)` | write | 4,102 | 26,428 | 26,596 | 210,143 |
| `revokeRelease(bytes32)` | write | 6 | 29,244 | 29,244 | 29,244 |
| `sample(uint256)` | view | 141,637 | 2,575 | 12,981 | 56,795 |
| `seat(bytes32,uint256)` | write | 3 | 76,856 | 77,332 | 77,438 |
| `seatLock()` | view | 36,039 | 2,765 | 2,765 | 2,765 |
| `setCap(uint256)` | write | 2 | 21,819 | 24,873 | 27,928 |
| `setMinBond(uint256)` | write | 2 | 22,073 | 25,131 | 28,189 |
| `settleOwing(bytes32)` | write | 670 | 7,906 | 7,906 | 7,906 |
| `settlement()` | view | 349 | 653 | 653 | 653 |
| `slashFor(bytes32,address)` | write | 10 | 29,841 | 96,041 | 265,178 |
| `timelock()` | view | 0 | no direct test call | | |
| `topUpBond(bytes32,uint256)` | write | 4,213 | 31,554 | 31,718 | 123,406 |
| `totalActiveBond()` | view | 3 | 2,823 | 2,823 | 2,823 |
| `totalBonded()` | view | 10 | 2,647 | 2,647 | 2,647 |
| `treasury()` | view | 0 | no direct test call | | |
| `undistributed()` | view | 0 | no direct test call | | |
| `unlock(bytes32,uint256)` | write | 5 | 28,125 | 49,754 | 240,694 |
| `unpause()` | write | 5 | 21,596 | 22,547 | 22,547 |
| `unseat(bytes32,uint256)` | write | 0 | no direct test call | | |
| `verifyStatement((bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes)` | view | 1,138 | 5,907 | 5,907 | 5,907 |
| `warm(bytes32)` | write | 1,523 | 27,470 | 199,938 | 586,922 |
| `warmAt(bytes32)` | view | 749 | 2,400 | 2,400 | 2,400 |
| `warming(bytes32)` | view | 4,086 | 2,536 | 2,536 | 2,536 |
| `withdrawBond(bytes32)` | write | 7 | 27,056 | 61,439 | 66,239 |
| `withdrawCredit(address)` | write | 5,693 | 27,214 | 29,636 | 94,640 |
