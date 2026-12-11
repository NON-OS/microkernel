# Gas of NoxJury

Measured as [`../GAS.md`](../GAS.md) says.

Deployment: 2,760,221 gas. Runtime code 12,170 bytes, 12,406 under the EIP-170 limit of 24,576.

| function | kind | calls | min | median | max |
|---|---|---:|---:|---:|---:|
| `APPEAL_SEATS()` | view | 16 | 378 | 378 | 378 |
| `APPEAL_WINDOW()` | view | 0 | no direct test call | | |
| `MIN_JURY_MACHINES()` | view | 1 | 601 | 601 | 601 |
| `appeal(bytes32)` | write | 1,488 | 24,482 | 414,922 | 560,584 |
| `appealOf(bytes32)` | view | 2 | 2,348 | 2,348 | 2,348 |
| `bond()` | view | 0 | no direct test call | | |
| `clientOf(bytes32)` | view | 1 | 2,769 | 2,769 | 2,769 |
| `commitVote(bytes32,bytes32,bytes32)` | write | 24,670 | 36,615 | 63,105 | 67,839 |
| `credit(address)` | view | 7 | 2,885 | 2,885 | 2,885 |
| `decisionOf(bytes32)` | view | 9,511 | 11,975 | 11,975 | 23,511 |
| `draw(bytes32)` | write | 12,740 | 28,326 | 621,477 | 2,420,508 |
| `finalize(bytes32)` | write | 1,844 | 24,233 | 748,318 | 931,921 |
| `held()` | view | 265 | 2,616 | 2,616 | 2,616 |
| `isClient(address)` | view | 346 | 2,626 | 2,626 | 2,626 |
| `juryReady()` | view | 3 | 7,940 | 7,963 | 7,994 |
| `nox()` | view | 0 | no direct test call | | |
| `open(uint8,bytes32,bytes32[])` | write | 2 | 24,632 | 25,661 | 26,690 |
| `panelOf(bytes32)` | view | 31,831 | 48,107 | 48,107 | 73,185 |
| `queueHead()` | view | 0 | no direct test call | | |
| `queueTail()` | view | 0 | no direct test call | | |
| `queued(uint256)` | view | 0 | no direct test call | | |
| `resolve(bytes32)` | write | 10,903 | 144,021 | 366,092 | 1,410,332 |
| `revealVote(bytes32,bytes32,uint256,bytes32)` | write | 24,669 | 31,570 | 53,232 | 73,144 |
| `settlement()` | view | 0 | no direct test call | | |
| `totalCredit()` | view | 265 | 2,638 | 2,638 | 2,638 |
| `withdrawCredit(address)` | write | 28,369 | 24,000 | 24,000 | 72,557 |
