# Gas of NoxProofBounty

Measured as [`../GAS.md`](../GAS.md) says.

Deployment: 2,515,543 gas. Runtime code 11,090 bytes, 13,486 under the EIP-170 limit of 24,576.

| function | kind | calls | min | median | max |
|---|---|---:|---:|---:|---:|
| `MAX_CLAIMS()` | view | 0 | no direct test call | | |
| `MIN_REVEAL()` | view | 0 | no direct test call | | |
| `SEAL_FAILED_BIT()` | view | 0 | no direct test call | | |
| `SUBJECT_PROOF()` | view | 1 | 290 | 290 | 290 |
| `WRAP_LEN()` | view | 1 | 334 | 334 | 334 |
| `bond()` | view | 0 | no direct test call | | |
| `bountyOf(bytes32)` | view | 20 | 74,049 | 74,049 | 74,049 |
| `bountyOfJury(bytes32)` | view | 0 | no direct test call | | |
| `commit(bytes32,bytes32,bytes32)` | write | 8,434 | 25,598 | 122,242 | 159,179 |
| `credit(address)` | view | 20 | 3,032 | 3,032 | 3,032 |
| `guardian()` | view | 0 | no direct test call | | |
| `held()` | view | 18 | 2,767 | 2,767 | 2,767 |
| `judge(bytes32)` | write | 8,274 | 29,838 | 29,838 | 292,079 |
| `jury()` | view | 0 | no direct test call | | |
| `juryFee()` | view | 1 | 2,811 | 2,811 | 2,811 |
| `nox()` | view | 0 | no direct test call | | |
| `onVerdict(bytes32,uint256,bool,address[])` | write | 2 | 27,725 | 29,012 | 30,300 |
| `pause()` | write | 4 | 21,760 | 44,994 | 44,994 |
| `paused()` | view | 2 | 2,536 | 2,536 | 2,536 |
| `post(bytes32,uint256,uint64,uint64)` | write | 4,839 | 24,802 | 203,726 | 257,324 |
| `postNonce(address)` | view | 12 | 2,856 | 2,856 | 2,856 |
| `postSealed(bytes32,uint256,uint64,uint64)` | write | 4,531 | 223,638 | 223,698 | 275,058 |
| `reveal(bytes32,bytes32,bytes32,bytes32)` | write | 8,201 | 25,607 | 26,280 | 74,076 |
| `seal(bytes32,bytes32,bytes[5])` | write | 11 | 32,490 | 106,767 | 159,736 |
| `sealKey(bytes32)` | view | 5 | 2,436 | 2,436 | 2,436 |
| `sealOf(bytes32)` | view | 1 | 2,414 | 2,414 | 2,414 |
| `setJuryFee(uint256)` | write | 3 | 21,684 | 27,706 | 27,706 |
| `setSealKey(bytes32,bytes32)` | write | 101 | 28,096 | 52,020 | 52,020 |
| `timelock()` | view | 0 | no direct test call | | |
| `totalCredit()` | view | 13 | 2,789 | 2,789 | 2,789 |
| `treasury()` | view | 0 | no direct test call | | |
| `unpause()` | write | 3 | 21,411 | 22,362 | 22,362 |
| `withdrawCredit(address)` | write | 9,799 | 29,290 | 29,302 | 77,142 |
