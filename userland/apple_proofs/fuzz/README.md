# apple_proofs fuzz targets

cargo-fuzz targets for the kernel Apple silicon drivers and parsers
(`src/arch/aarch64/apple/`). Each target drives one parser or device
boundary with arbitrary input and checks the properties its file states at
the top, beyond the absence of a panic. Every target here is registered in
`fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `aic` | An AIC of any revision whose registers say anything, under any lines opened and closed and any events |
| `ans_queue` | The rings of the ANS over completions that say anything, a TCB that may stay and a clock that jumps, under any reads |
| `ans_read` | The guard of the SSD: any Identify page, then any reads asked for |
| `ans_sectors` | The SSD read in sectors, stopped and started again, over the same lying device |
| `ans_start` | The ANS from its reset to its stop, over the model machine of the tests with a device that lies |
| `asc_mailbox` | The ASC mailbox over registers that answer anything |
| `coproc_memory` | the memory of a coprocessor under any sequence of requests at any address and size, maps that may be refused or stranded, and stops whose unmaps may fail |
| `dart_entries` | The t8110 DART PARAMS and entries from any bytes |
| `dart_set` | Two DARTs behind the IOMMU contract of the kernel under any sequence of domain allocations, frees, attaches, detaches, maps and unmaps, with TLBs that may stick |
| `dart_table` | One DART address space under any sequence of maps, unmaps and translations, against a plain map of what should be mapped |
| `dart_unit` | One t8110 DART over registers that answer anything, driven by any sequence of attaches, detaches, flushes and fault reads |
| `dchid_event` | MTP HID events and reports from any bytes |
| `dchid_frame` | MTP HID packets from any bytes, and commands of any message |
| `dchid_pump` | the HID transport of MTP run over a DockChannel whose registers answer anything and a clock that jumps |
| `dchid_start` | the start of the HID transport under any sequence of events, replies, timeouts and sends |
| `dchid_asks` | any events of MTP with a keyboard up, what it asks of the host among them, answered or not |
| `dchid_pad` | the trackpad brought up under any events, answers, silences, clock and firmware |
| `dockchannel` | A DockChannel over registers that answer anything |
| `firmware` | A firmware manifest and a multi-touch file from any bytes |
| `hid_relay` | The HID relay under any pushes and takes |
| `hwcap` | AT_HWCAP and AT_HWCAP2 from any ID register values |
| `mtp_bring_up` | A coprocessor bring-up over a mailbox and coprocessor that say anything, a domain whose maps and unmaps may fail, and any deadline |
| `mtp_start` | The start of a coprocessor from its CPU on, found halted or running, over a mailbox that says anything and a domain that may fail |
| `rtkit_boot` | RTKit boot handshake fed any sequence of management messages |
| `rtkit_message` | Any two mailbox words read as RTKit reads them |
| `rtkit_session` | One coprocessor session over a mailbox whose FIFOs say anything and a coprocessor that sends any words |
| `sart` | A SART of any layout with any registers, some stuck, under any ranges allowed and removed |
| `smc` | the protocol of the SMC under any messages from the SMC and any requests |
| `smc_link` | The kernel session with the SMC, its poll and the battery and temperatures read from it, under any mailbox contents and clock |
| `smc_infos` | The same session with the region of the shared buffer known: no message writes a key, and the buffer stays in one page of the region |
| `smc_power` | SMC power off and restart under any answers, timeouts and requests |
| `smc_probe` | Waking the SMC under any mailbox contents |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/apple_proofs/fuzz
    cargo fuzz run asc_mailbox -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`.
