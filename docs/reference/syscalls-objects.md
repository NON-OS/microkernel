# System calls: objects, endpoints and notifications

Part of the [generated reference](README.md).

13 calls, in tag order. The number is the four ASCII letters of the tag packed little-endian. The gate is the capability check the kernel applies before the call runs; `valid_token` admits any valid token.

`python3 tools/doc_ref/doc_ref.py` writes this page from `abi/syscalls.toml` and `src/syscall/abi/registry/`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Tag | Number | Name | Gate | Arguments | Returns |
|---|---|---|---|---|---|
| `KCAL` | `0x4C41434B` | `MkEpCall` | `valid_token` | `ep: u32` in, `msg: u8*` in, `len: usize` in, `reply: u8*` out, `rlen: usize` in, `cap: u32` in | `i64` |
| `KCPY` | `0x5950434B` | `MkObjCopy` | `valid_token` | `src: u32` in, `dst: u32` in, `rights: u16` in | `i64` |
| `KDEL` | `0x4C45444B` | `MkObjDelete` | `valid_token` | `slot: u32` in | `i64` |
| `KIDN` | `0x4E44494B` | `MkObjIdentify` | `valid_token` | `slot: u32` in, `out_ptr: u64` out | `i64` |
| `KMNT` | `0x544E4D4B` | `MkObjMint` | `valid_token` | `src: u32` in, `dst: u32` in, `rights: u16` in, `badge: u64` in | `i64` |
| `KMOV` | `0x564F4D4B` | `MkObjMove` | `valid_token` | `src: u32` in, `dst: u32` in | `i64` |
| `KNEW` | `0x57454E4B` | `MkObjNew` | `valid_token` | `kind: u8` in, `dst: u32` in | `i64` |
| `KRCV` | `0x5643524B` | `MkEpReceive` | `valid_token` | `ep: u32` in, `buf: u8*` out, `len: usize` in, `info: u64` inout, `timeout_ns: u64` in | `i64` |
| `KRPY` | `0x5950524B` | `MkEpReplyReceive` | `valid_token` | `ep: u32` in, `msg: u8*` in, `len: usize` in, `buf: u8*` out, `blen: usize` in, `info: u64` inout | `i64` |
| `KRVK` | `0x4B56524B` | `MkObjRevoke` | `valid_token` | `slot: u32` in | `i64` |
| `KSIG` | `0x4749534B` | `MkNtfSignal` | `valid_token` | `n: u32` in, `bits: u64` in | `i64` |
| `KSND` | `0x444E534B` | `MkEpSend` | `valid_token` | `ep: u32` in, `msg: u8*` in, `len: usize` in, `cap: u32` in | `i64` |
| `KWAI` | `0x4941574B` | `MkNtfWait` | `valid_token` | `n: u32` in, `timeout_ns: u64` in, `out: u64` out | `i64` |
