# Gas of NoxWorkSettlement

Measured as [`../GAS.md`](../GAS.md) says.

Deployment: 5,214,443 gas. Runtime code 23,336 bytes, 1,240 under the EIP-170 limit of 24,576.

| function | kind | calls | min | median | max |
|---|---|---:|---:|---:|---:|
| `DELIVERY_WINDOW()` | view | 0 | no direct test call | | |
| `EPOCH()` | view | 1 | 1,019 | 1,019 | 1,019 |
| `GRACE()` | view | 2 | 268 | 268 | 268 |
| `bond()` | view | 0 | no direct test call | | |
| `bountyOf(bytes32)` | view | 7,794 | 32,800 | 32,800 | 32,800 |
| `buy(bytes32,uint256)` | write | 5,699 | 29,191 | 226,872 | 365,898 |
| `buyEscrowed(bytes32,uint256)` | write | 9,737 | 37,741 | 152,436 | 205,686 |
| `cap()` | view | 4 | 2,569 | 2,569 | 2,569 |
| `challengeScore(bytes32)` | write | 8 | 36,793 | 407,571 | 424,671 |
| `channelOf(bytes32)` | view | 3,198 | 16,008 | 16,008 | 16,008 |
| `claimBounty(bytes32,(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes)` | write | 14 | 32,562 | 138,076 | 140,455 |
| `claimPool(uint8,uint64,address)` | write | 2,064 | 28,481 | 86,802 | 95,358 |
| `close(bytes32)` | write | 934 | 29,440 | 89,302 | 89,314 |
| `closed(bytes32)` | view | 9,113 | 2,746 | 2,746 | 2,746 |
| `collect(bytes32)` | write | 586 | 24,495 | 126,694 | 224,494 |
| `confirm(bytes32)` | write | 1,138 | 24,712 | 126,971 | 250,199 |
| `contest(bytes32)` | write | 4,359 | 31,331 | 301,326 | 320,688 |
| `credit(address)` | view | 5,450 | 3,584 | 3,584 | 3,584 |
| `delist(bytes32)` | write | 3 | 36,976 | 55,596 | 65,759 |
| `deposited(bytes32)` | view | 3,205 | 2,508 | 2,508 | 2,508 |
| `eip712Domain()` | view | 3,204 | 2,093 | 2,093 | 2,093 |
| `epochNow()` | view | 3 | 530 | 530 | 530 |
| `expiryOf(bytes32)` | view | 11,373 | 2,774 | 2,774 | 2,774 |
| `feeBps()` | view | 518 | 2,514 | 2,514 | 2,514 |
| `genesis()` | view | 0 | no direct test call | | |
| `guardian()` | view | 0 | no direct test call | | |
| `held()` | view | 278 | 3,144 | 3,144 | 3,144 |
| `jury()` | view | 175 | 0 | 201 | 201 |
| `juryFee()` | view | 4 | 3,188 | 3,188 | 3,188 |
| `lapseBounty(bytes32)` | write | 1,801 | 48,772 | 70,672 | 172,727 |
| `list((uint8,uint8,bytes32,uint256,address,bytes32,bytes32,uint256,bytes32),(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32),bytes)` | write | 1,131 | 36,670 | 291,212 | 314,173 |
| `listingOf(bytes32)` | view | 3 | 23,861 | 23,861 | 23,861 |
| `nox()` | view | 0 | no direct test call | | |
| `onVerdict(bytes32,uint256,bool,address[])` | write | 0 | no direct test call | | |
| `open(address,bytes32,uint256,uint64,address)` | write | 5,476 | 30,771 | 202,161 | 233,717 |
| `openNonce(address)` | view | 1 | 3,407 | 3,407 | 3,407 |
| `openVault(bytes32,bytes32,bytes32)` | write | 6 | 33,408 | 308,232 | 320,515 |
| `orderOf(bytes32)` | view | 4,821 | 8,310 | 8,310 | 8,310 |
| `pause()` | write | 4 | 22,095 | 28,233 | 28,233 |
| `paused()` | view | 2 | 2,870 | 2,870 | 2,870 |
| `poolClaimed(uint64,uint8,address)` | view | 0 | no direct test call | | |
| `poolPot(uint64,uint8)` | view | 259 | 3,096 | 3,096 | 3,096 |
| `poolShare(uint8,uint64,address)` | view | 0 | no direct test call | | |
| `poolWeight(uint64,uint8)` | view | 0 | no direct test call | | |
| `pooled()` | view | 276 | 3,342 | 3,342 | 3,342 |
| `post(bytes32,uint256,uint64,uint64)` | write | 5,550 | 33,424 | 220,870 | 255,178 |
| `scoreChallenges(bytes32)` | view | 6 | 3,518 | 3,518 | 3,518 |
| `setCap(uint256)` | write | 6 | 21,926 | 25,194 | 27,972 |
| `setFeeBps(uint16)` | write | 520 | 21,480 | 21,540 | 27,520 |
| `setJuryFee(uint256)` | write | 5 | 21,924 | 21,996 | 28,031 |
| `settle((bytes32,address,address,bytes32,bytes32,uint256,uint64,uint64,bytes32)[],bytes[])` | write | 3,206 | 36,200 | 141,727 | 261,895 |
| `settled(bytes32)` | view | 6 | 3,568 | 3,568 | 3,568 |
| `timelock()` | view | 0 | no direct test call | | |
| `topUp(bytes32,uint256)` | write | 5 | 32,463 | 43,453 | 67,513 |
| `totalCredit()` | view | 276 | 3,166 | 3,166 | 3,166 |
| `treasury()` | view | 0 | no direct test call | | |
| `unpause()` | write | 4 | 21,631 | 24,506 | 27,382 |
| `weightOf(uint64,uint8,address)` | view | 2 | 3,801 | 3,801 | 3,801 |
| `withdrawCredit(address)` | write | 7,167 | 29,708 | 29,708 | 99,908 |
