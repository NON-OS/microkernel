# capsule_payment

## Role

`capsule_payment` is the meter. It signs cumulative NOX vouchers on
prefunded channels, within a budget the project sets from the wallet, and runs
the channel, purchase and escrow-order flows the wallet and the store start.
Each voucher is signed with the secp256k1 key of the meter, through the
keyring `OP_SIGN_TYPED_DATA` (op 30) entry 1
([`userland/nonos_nox_meter/src/typed/request.rs:26`](../nonos_nox_meter/src/typed/request.rs#L26 "OP_SIGN_TYPED_DATA"), [`userland/capsule_payment/src/clients/typed.rs:32`](src/clients/typed.rs#L32 "OP_SIGN_TYPED_DATA")). The accounting
is `nonos_nox_meter`; this capsule is the I/O around it.

```text
installer / app.store / wallet / app.linux.install
        |  NPAY v1 requests
        v
capsule_payment --> market.index   OP_GET_COMMERCE: is the release trusted, what does it sell
                --> nox_settle     CHANNEL_STATE, GAS, READ, BROADCAST, ... (settle_proto)
                --> keyring        op 30 (voucher), op 25 (transactions), ops 8/9/10/15 (its key)
                --> vfs            /data/meter.* files
nox_settle --> OP_DRAIN: LIST the newest signed vouchers, SIGN a settle() of them
```

## Microkernel contract

`CAPSULE_REQUIRED_CAPS = 0x10000079`: CoreExec, IPC, Memory, Crypto,
FileSystem and Keyring ([`userland/capsule_payment/Capsule.mk:26`](Capsule.mk#L26 "CAPSULE_REQUIRED_CAPS")). There is no Network: settle talks to the
chain. Service `service:4114:payment` ([`userland/capsule_payment/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_SERVICE_ENDPOINT")); replies go to the kernel reply
endpoint `0x1_0000_001B`, and a message is at most 4096 bytes
([`userland/capsule_payment/src/server/runner.rs:29-30`](src/server/runner.rs#L29-L30 "KERNEL_REPLY_ENDPOINT")). Requests arrive through `MkIpcRecvFrom`, so each
op caller is checked by which registry names the kernel-stamped pid owns
([`userland/capsule_payment/src/server/gate.rs:22-28`](src/server/gate.rs#L22-L28 "admits"), [`userland/nonos_nox_meter/src/caller/role.rs:55-60`](../nonos_nox_meter/src/caller/role.rs#L55-L60 "admits")).

`nonos-capsule-payment` turns the meter on. No profile array names it: the
project adds it to one after re-signing ([`Cargo.toml:294`](../../Cargo.toml#L294 "nonos-capsule-payment")). Init spawns it as `PAYMENT`
after the keyring and the vfs
([`src/userspace/init/spawn_plan/payment.rs:17-24`](../../src/userspace/init/spawn_plan/payment.rs#L17-L24 "spawn_payment_capsule")). Development builds add the `devnet` cargo feature,
the local test chain ([`userland/capsule_payment/Capsule.mk:30`](Capsule.mk#L30 "CAPSULE_DEV_CARGO_FEATURES")). A change to the caps or the ELF needs the
project to re-sign the manifest and id-cert and re-enroll.

## Keys and files

The meter holds one secp256k1 key. It is generated in the keyring once,
exported, sealed with `nonos_vault` under the root
`machine_key(BOUND_PREFIX | "nonos.meter.root.v1")` to `/data/meter.key`, and
imported again at every boot ([`userland/capsule_payment/src/keys/secp.rs:36-64`](src/keys/secp.rs#L36-L64 "restore")). The label is 0x01 then the
19-byte name, 20 bytes ([`userland/nonos_nox_meter/src/root.rs:25-44`](../nonos_nox_meter/src/root.rs#L25-L44 "root_label")). The tag key of the state file comes
from the same root ([`userland/capsule_payment/src/keys/open.rs:35-46`](src/keys/open.rs#L35-L46 "mac_key")). A sealed key that does not open is
refused (`EIO`), never replaced. The root is private only on a kernel that
carries C2c, so the meter must ship only with C2c.

On a boot that keeps nothing the meter holds no key: every op that needs it
answers `ENOPERSIST` (-1001), while LIST_TOKENS and ACCOUNT still answer
([`userland/capsule_payment/src/meter/hold.rs:52-65`](src/meter/hold.rs#L52-L65 "ready"), [`userland/payment_proto/src/status.rs:49`](../payment_proto/src/status.rs#L49 "ENOPERSIST")). So the budget stays zero.

| File | Holds |
|---|---|
| `/data/meter.state` | channels, budget and settle bounds, `NXMT` version 5, tagged ([`userland/nonos_nox_meter/src/persist/layout.rs:38-39`](../nonos_nox_meter/src/persist/layout.rs#L38-L39 "NXMT")) |
| `/data/meter.key` | the sealed secp256k1 secret |
| `/data/meter.orders`, `/data/meter.bought` | escrow orders and BUY orders, sealed ([`userland/capsule_payment/src/disk/paths.rs:22-28`](src/disk/paths.rs#L22-L28 "BOUGHT_PATH")) |
| `/data/meter.offer.N`, `.escrow.<id>`, `.plain.<id>` | kept offers, the offer of an order, its checked plaintext ([`userland/capsule_payment/src/orders/escrow.rs:17-20`](src/orders/escrow.rs#L17-L20 "escrow")) |

An order file that does not open is `EIO`, never an empty table
([`userland/capsule_payment/src/orders/file.rs:17-19`](src/orders/file.rs#L17-L19 "EIO")).

## Interface contract

The wire is `nonos_payment_proto`: the market_proto 20-byte header under the
magic "NPAY", version 1, a reply payload starting with a 4-byte status, zero
for success ([`userland/payment_proto/src/header.rs:27-30`](../payment_proto/src/header.rs#L27-L30 "MAGIC")). A frame that is not of this wire is answered
`EINVAL` under op and id zero ([`userland/capsule_payment/src/server/runner.rs:50-62`](src/server/runner.rs#L50-L62 "EINVAL")). Each op has one caller role, checked
before the body is read; an op with no role, op 7 included, is `EINVAL`, a
caller outside the role `EPERM`
([`userland/nonos_nox_meter/src/caller/op_role.rs:30-59`](../nonos_nox_meter/src/caller/op_role.rs#L30-L59 "op_role"), [`userland/capsule_payment/src/server/dispatch.rs:34-40`](src/server/dispatch.rs#L34-L40 "EPERM")). Role members are listed in
[`userland/nonos_nox_meter/src/caller/names.rs:20-50`](../nonos_nox_meter/src/caller/names.rs#L20-L50 "PAYERS").

| Op | Role | What it does |
|---|---|---|
| 1 HEALTHCHECK, 4 LIST_TOKENS | anyone | status only; one NOX row per chain where it is deployed, of mainnet and Sepolia ([`userland/capsule_payment/src/handlers/tokens.rs:34-51`](src/handlers/tokens.rs#L34-L51 "tokens")) |
| 2 PAY | payers: installer, app.store, wallet | prices the release from the market record, charges the channel and answers one signed `VoucherRecord` ([`userland/capsule_payment/src/handlers/pay.rs:50-64`](src/handlers/pay.rs#L50-L64 "run")) |
| 3 DRAIN | `nox_settle` | LIST from an index, or SIGN a raw settle() of the newest vouchers ([`userland/capsule_payment/src/handlers/drain.rs:37-59`](src/handlers/drain.rs#L37-L59 "drain")) |
| 5 ACCOUNT, 6 SET_BUDGET, 20 LISTING_CAP | wallet | the account view; the budget; the cap of one listing ([`userland/capsule_payment/src/handlers/budget.rs:31-63`](src/handlers/budget.rs#L31-L63 "listing_cap")) |
| 12 OPEN, 13 TOPUP, 14 CLOSE, 16 CLAIM | wallet | a job that signs approve and open, topUp, close or claim with the key of the meter and has settle broadcast them ([`userland/capsule_payment/src/handlers/channel_ops.rs:17-22`](src/handlers/channel_ops.rs#L17-L22 "TOPUP")) |
| 15 JOB, 9 ORDER_STATUS | payers | `EAGAIN` while the job runs, then its result once |
| 22 BUY | wallet | START signs approve and buy(listingId); CONFIRM answers the order id for a Purchased it asked for and keeps it ([`userland/capsule_payment/src/handlers/buy.rs:16-26`](src/handlers/buy.rs#L16-L26 "BUY")) |
| 23 OWNED | `market.index`, app.store | the order kept for a listing and the meter address ([`userland/capsule_payment/src/handlers/owned.rs:16-19`](src/handlers/owned.rs#L16-L19 "OWNED")) |
| 21 FUNDED | app.store | one byte, 1 when PAY of one unit would charge; every unknown answers 0 ([`userland/capsule_payment/src/handlers/funded.rs:17-31`](src/handlers/funded.rs#L17-L31 "FUNDED")) |
| 8 ORDER_NEW, 11 ORDER_REFUND, 17 ORDER_OFFER | wallet | plan and seal an escrow order; the refund pair; fetch an offer after an Equi-X proof of work ([`userland/capsule_payment/src/handlers/orders.rs:17-21`](src/handlers/orders.rs#L17-L21 "ORDER_NEW"), [`userland/capsule_payment/src/handlers/offer.rs:17-21`](src/handlers/offer.rs#L17-L21 "ORDER_OFFER")) |
| 10 ORDER_DELIVERED | installer, wallet | checks the key against the keyCommit and opens the delivery ([`userland/capsule_payment/src/handlers/delivered.rs:17-23`](src/handlers/delivered.rs#L17-L23 "ORDER_DELIVERED")) |
| 18 ORDER_PLAINTEXT | `app.linux.install` | a page of the checked plaintext ([`userland/capsule_payment/src/handlers/plaintext.rs:17-21`](src/handlers/plaintext.rs#L17-L21 "ORDER_PLAINTEXT")) |
| 19 PURCHASE | app.store (POST, TAKE_READY), wallet (TAKE, READY) | the store-to-wallet mailbox ([`userland/capsule_payment/src/handlers/purchase.rs:17-20`](src/handlers/purchase.rs#L17-L20 "PURCHASE")) |

Every refusal is a status named in `nonos_payment_proto::status`; meter
errors map in [`userland/capsule_payment/src/server/status.rs:23-43`](src/server/status.rs#L23-L43 "status_of").

## Jobs and bounds

The meter runs one job at a time; another start is `EBUSY`
([`userland/capsule_payment/src/jobs/work.rs:17-18`](src/jobs/work.rs#L17-L18 "job")). Each step is an ASYNC settle request answered into the
inbox; a step with no answer in 150 000 ms fails the job (`ETIME`)
([`userland/nonos_nox_meter/src/timeout.rs:24`](../nonos_nox_meter/src/timeout.rs#L24 "STEP_MS")). The proof of work of ORDER_OFFER runs 4096 Equi-X indices between
requests ([`userland/capsule_payment/src/jobs/solve.rs:31`](src/jobs/solve.rs#L31 "SLICE")). Gas limits are 150 000 for CLAIM and 600 000 for BUY
([`userland/nonos_nox_config/src/gas.rs:27-33`](../nonos_nox_config/src/gas.rs#L27-L33 "CLAIM_GAS")). PAY refuses on a channel within 86 400 s of its expiry
([`userland/nonos_nox_meter/src/channel/margin.rs:21`](../nonos_nox_meter/src/channel/margin.rs#L21 "CHARGE_MARGIN")); once its account nonce has passed the last settle, the meter signs
the same vouchers again at most once per 86 400 s
([`userland/nonos_nox_meter/src/settle/bound.rs:36`](../nonos_nox_meter/src/settle/bound.rs#L36 "RETRY_EVERY")).

## Tests

`payment_proofs` mounts the order handlers, server frame, refusal codes,
keccak and wipe by `#[path]` over host stand-ins for the clock, random source,
sealed files and job table, and checks ORDER_NEW, ORDER_STATUS and the helper
rules, with and without `devnet`. `nonos_nox_meter` carries its own tests
under `userland/nonos_nox_meter/tests/`. No chain is reached in either.
