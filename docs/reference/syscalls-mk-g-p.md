# System calls: microkernel, MG to MP

Part of the [generated reference](README.md).

64 calls, in tag order. The number is the four ASCII letters of the tag packed little-endian. The gate is the capability check the kernel applies before the call runs; `valid_token` admits any valid token.

`python3 tools/doc_ref/doc_ref.py` writes this page from `abi/syscalls.toml` and `src/syscall/abi/registry/`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Tag | Number | Name | Gate | Arguments | Returns |
|---|---|---|---|---|---|
| `MGPD` | `0x4450474D` | `MkGetPid` | `valid_token` | none | `i64` |
| `MHVB` | `0x4256484D` | `MkHvBackdoor` | `Pio` | `cmd: u32` in, `arg: u32` in, `regs_out: u32*` out | `i64` |
| `MHVC` | `0x4356484D` | `MkHvChannel` | `Driver` | `root_device_id: u64` in, `relid: u32` in | `i64` |
| `MHVE` | `0x4556484D` | `MkHvEvents` | `Driver` | `device_id: u64` in, `flags_out: u64*` out, `words: usize` in | `i64` |
| `MHVP` | `0x5056484D` | `MkHvPost` | `Driver` | `device_id: u64` in, `connection: u32` in, `msg_type: u32` in, `payload: u8*` in, `len: usize` in | `i64` |
| `MHVR` | `0x5256484D` | `MkHvRecv` | `Driver` | `device_id: u64` in, `message_out: u8*` out | `i64` |
| `MHVS` | `0x5356484D` | `MkHvSignal` | `Driver` | `device_id: u64` in, `connection: u32` in | `i64` |
| `MICL` | `0x4C43494D` | `MkIpcCall` | `IPC` | `endpoint: u32` in, `op: u32` in, `req: u8*` in, `req_len: usize` in, `rsp: u8*` out, `rsp_cap: usize` in | `i64` |
| `MIED` | `0x4445494D` | `MkInputEventDrain` | `InputConsumer` | `buf: u8*` out, `cap: usize` in, `count_out: u32*` out | `i64` |
| `MIEP` | `0x5045494D` | `MkInputEventPost` | `InputSource` | `event_kind: u32` in, `payload: u8*` in, `len: usize` in | `i64` |
| `MIEW` | `0x5745494D` | `MkInputEventWait` | `InputConsumer` | `last_seq: u64` in, `timeout_ms: u64` in, `out_ptr: u64` out | `i64` |
| `MIRA` | `0x4152494D` | `MkIrqAck` | `Irq` | `slot: u32` in | `i64` |
| `MIRB` | `0x4252494D` | `MkIrqBind` | `Irq` | `device_id: u64` in, `claim_epoch: u64` in, `irq_source: u32` in, `flags: u32` in, `vector_count: u32` in, `bind_out: u8*` out | `i64` |
| `MIRC` | `0x4352494D` | `MkIpcRecv` | `IPC` | `endpoint: u32` in, `buf: u8*` out, `cap: usize` in, `timeout_ms: u64` in | `i64` |
| `MIRF` | `0x4652494D` | `MkIpcRecvFrom` | `IPC` | `endpoint: u32` in, `buf: u8*` out, `cap: usize` in, `timeout_ms: u64` in, `src_pid_out: u32*` out, `enqueued_ms_out: u64*` out | `i64` |
| `MIRP` | `0x5052494D` | `MkIrqPoll` | `Irq` | `slot: u32` in, `seq_out: u64*` out | `i64` |
| `MIRQ` | `0x5152494D` | `MkIpcRecvReq` | `IPC` | `endpoint: u32` in, `buf: u8*` out, `cap: usize` in, `timeout_ms: u64` in, `meta_ptr: u8*` out, `meta_len: u64` in | `i64` |
| `MIRT` | `0x5452494D` | `MkIpcReplyTo` | `IPC` | `request: u64` in, `buf: u8*` in, `len: usize` in | `i64` |
| `MIRU` | `0x5552494D` | `MkIrqUnbind` | `Irq` | `grant_id: u64` in | `i64` |
| `MIRW` | `0x5752494D` | `MkIrqWait` | `Irq` | `grant_id: u64` in, `last_seq: u64` in, `timeout_ms: u64` in, `out_ptr: u64` out | `i64` |
| `MIRY` | `0x5952494D` | `MkIpcReply` | `IPC` | `dest_pid: u64` in, `buf: u64` out, `len: usize` in | `i64` |
| `MISD` | `0x4453494D` | `MkIpcSend` | `IPC` | `endpoint: u32` in, `buf: u8*` in, `len: usize` in | `i64` |
| `MISP` | `0x5053494D` | `MkIpcSendToPid` | `IPC` | `pid: u32` in, `buf: u8*` in, `len: usize` in | `i64` |
| `MISR` | `0x5253494D` | `MkInstallSource` | `DeviceEnum` | `kind: u32` in, `offset: u64` in, `out: u8*` out, `out_len: usize` in | `i64` |
| `MJOB` | `0x424F4A4D` | `MkJob` | `IPC` | `pid: u64` in, `op: u64` in | `i64` |
| `MKAR` | `0x52414B4D` | `MkArgs` | `valid_token` | `buf: u64` out, `len: usize` in | `i64` |
| `MKEP` | `0x50454B4D` | `MkKeeping` | `valid_token` | `what: u64` in | `i64` |
| `MKIL` | `0x4C494B4D` | `MkKill` | `IPC` | `pid: u64` in, `sig: u64` in | `i64` |
| `MLCG` | `0x47434C4D` | `MkLocalConsent` | `EnrolDevRoot` | `op: u64` in, `token_ptr: u8*` out | `i64` |
| `MLCR` | `0x52434C4D` | `MkLocalRestore` | `EnrolDevRoot` | `token_ptr: u8*` in | `i64` |
| `MLOG` | `0x474F4C4D` | `MkLogTail` | `AttestRead` | `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MLRN` | `0x4E524C4D` | `MkLinuxRunNet` | `valid_token` | `pid: u32` in | `i64` |
| `MLSG` | `0x47534C4D` | `MkLocalSign` | `LocalSign` | `elf_ptr: u64` in, `elf_len: u64` in, `caps: u64` in, `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `MLVF` | `0x46564C4D` | `MkLocalVerify` | `ForeignExec` | `elf_ptr: u64` in, `elf_len: u64` in, `caps: u64` in, `trailer_ptr: u64` in, `trailer_len: u64` in | `i64` |
| `MMAP` | `0x50414D4D` | `MkMmap` | `Memory` | `hint: u64` in, `len: usize` in, `flags: u32` in, `addr_out: u64*` out | `i64` |
| `MMMP` | `0x504D4D4D` | `MkMmioMap` | `Mmio` | `device_id: u64` in, `claim_epoch: u64` in, `bar_and_flags: u64` in, `offset: u64` in, `length: u64` in, `map_out: u8*` out | `i64` |
| `MMON` | `0x4E4F4D4D` | `MkTimeMonotonic` | `valid_token` | none | `i64` |
| `MMUM` | `0x4D554D4D` | `MkMmioUnmap` | `Mmio` | `grant_id: u64` in | `i64` |
| `MNDS` | `0x53444E4D` | `MkNumaDistance` | `DeviceEnum` | `from: u32` in, `to: u32` in | `i64` |
| `MNHM` | `0x4D484E4D` | `MkNumaHmat` | `DeviceEnum` | `which: u64` in, `initiator: u32` in, `target: u32` in | `i64` |
| `MNNO` | `0x4F4E4E4D` | `MkNumaNodeOf` | `DeviceEnum` | `base: u64` in, `len: u64` in | `i64` |
| `MOUT` | `0x54554F4D` | `MkProcOutput` | `IPC` | `pid: u64` in, `buf_ptr: u64` out, `buf_len: usize` in | `i64` |
| `MPAL` | `0x4C41504D` | `MkPidAlive` | `valid_token` | `pid: u32` in | `bool` |
| `MPCP` | `0x5043504D` | `MkPeerCopy` | `ForeignExec` | `pid: u32` in, `guest_addr: u64` in, `buf: u8*` inout, `len: u64` in, `to_guest: u64` in | `i64` |
| `MPCR` | `0x5243504D` | `MkPciConfigRead` | `Driver` | `device_id: u64` in, `claim_epoch: u64` in, `offset: u32` in, `width: u32` in | `i64` |
| `MPCW` | `0x5743504D` | `MkPciConfigWrite` | `Driver` | `device_id: u64` in, `claim_epoch: u64` in, `offset: u32` in, `value: u32` in | `i64` |
| `MPDP` | `0x5044504D` | `MkPciDepart` | `AcpiOwner` | `a: u64` in, `b: u64` in, `mode: u64` in | `i64` |
| `MPGT` | `0x5447504D` | `MkPioGrant` | `Pio` | `device_id: u64` in, `claim_epoch: u64` in, `port_base: u16` in, `port_count: u16` in, `grant_out: u32*` out | `i64` |
| `MPIN` | `0x4E49504D` | `MkProcInput` | `IPC` | `pid: u64` in, `buf_ptr: u64` out, `buf_len: usize` in | `i64` |
| `MPJB` | `0x424A504D` | `MkProveJob` | `IPC` | `kind: u64` in | `i64` |
| `MPMP` | `0x504D504D` | `MkPeerMap` | `ForeignExec` | `pid: u32` in, `addr: u64` in, `len: u64` in, `prot: u64` in | `i64` |
| `MPPF` | `0x4650504D` | `MkPciProbeFunction` | `AcpiOwner` | `bus: u64` in, `devfn: u64` in | `i64` |
| `MPPN` | `0x4E50504D` | `MkPeerPin` | all of `ForeignExec`, `GraphicsSurfaceCreate` | `pid: u32` in, `desc: u8*` in, `reader: u32` in, `scanout: u32` in | `i64` |
| `MPPT` | `0x5450504D` | `MkPeerProtect` | `ForeignExec` | `pid: u32` in, `addr: u64` in, `len: u64` in, `prot: u64` in | `i64` |
| `MPRD` | `0x4452504D` | `MkPioRead` | `Pio` | `grant_id: u32` in, `offset: u16` in, `width: u8` in, `value_out: u32*` out | `i64` |
| `MPRL` | `0x4C52504D` | `MkPioRelease` | `Pio` | `grant_id: u32` in | `i64` |
| `MPRR` | `0x5252504D` | `MkPeerReadRows` | `ForeignExec` | `pid: u32` in, `guest_addr: u64` in, `buf: u8*` out, `row: u64` in, `count: u64` in, `stride: u64` in | `i64` |
| `MPRT` | `0x5452504D` | `MkMprotect` | `Memory` | `addr: u64` in, `len: usize` in, `prot: u32` in | `i64` |
| `MPST` | `0x5453504D` | `MkProcStat` | `valid_token` | `buf_ptr: u64` out, `max_entries: u64` in | `i64` |
| `MPTL` | `0x4C54504D` | `MkPeerTls` | `ForeignExec` | `pid: u32` in, `base: u64` in | `i64` |
| `MPUN` | `0x4E55504D` | `MkPeerUnmap` | `ForeignExec` | `pid: u32` in, `addr: u64` in, `len: u64` in | `i64` |
| `MPUP` | `0x5055504D` | `MkPeerUnpin` | all of `ForeignExec`, `GraphicsSurfaceCreate` | `pid: u32` in, `handle: u64` in | `i64` |
| `MPVW` | `0x5756504D` | `MkPrivateWrite` | `IPC` | `user_ptr: u64` in, `len: u64` in | `i64` |
| `MPWR` | `0x5257504D` | `MkPioWrite` | `Pio` | `grant_id: u32` in, `offset: u16` in, `width: u8` in, `value: u32` in | `i64` |
