# Fuzzing

The fuzz targets live beside the code they fuzz, in the `fuzz/` of each crate
directory (`cargo fuzz`, libFuzzer, AddressSanitizer on by default). This
directory holds the list CI fuzzes.

## Which targets CI runs

`targets.json` names every fuzz target in the tree, under `ci` (fuzzed by
`.github/workflows/fuzz.yml`) or `not_in_ci`. `seed: true` runs the crate
`fuzz/seed.py --out corpus/<target>` before the first run.
`nonos-ci/fuzz_targets.py` builds the matrix of the workflow from the `ci` list and
fails when a `[[bin]]` in any tracked `*/fuzz/Cargo.toml` is missing from the
file or a listed one no longer exists, so the list cannot drift from the tree.
`nonos-ci/fuzz_targets.py --check` runs that check alone.

The nightly run gives each target 30 minutes; a manual dispatch picks the
length, at most 320 minutes. The corpus of each target is kept in the Actions
cache between runs.

## What a run leaves

libFuzzer writes a failing input (`crash-*`, `leak-*`, `timeout-*`, `oom-*`)
under `<crate>/fuzz/artifacts/<target>/`. Any of them fails the job with an
error naming the file and the command that replays it:

```
cd <crate>/fuzz && cargo fuzz run <target> artifacts/<target>/crash-<hash>
```

Each target also writes `fuzz-out/<slug>.json` (status, run length,
executions and executions per second, coverage, features, corpus size before
and after, crash inputs), read from the final stats of libFuzzer by
`nonos-ci/fuzz_record.py`. The summary job joins them into one table.

## Running one by hand

```
bash nonos-ci/fuzz-run.sh userland/kernel_proofs syscall_gate 10 true
```

## The parsers of untrusted bytes and their targets

| input | reader | target |
|---|---|---|
| syscall number, capability bits, pointer arguments | `src/syscall/abi` decode, `src/syscall/contract/cap_table`, `src/usercopy/policy.rs` | `userland/kernel_proofs` `syscall_gate` |
| MkPeerReadRows row, count and stride | `src/process/foreign/peer_rows_shape.rs` `Rows` (the layout the syscall checks before any guest page) | `userland/kernel_proofs` `peer_rows` |
| MkPeerPin surface shape and the guest pages a walk found | `src/kernel_core/surface_registry/pin/pin_rule.rs` `pin_pages`, `pin_frames`, `in_grant` (the shape, then each page: mapped, the guest, never executable) | `userland/kernel_proofs` `peer_pin` |
| The mmap allocator of a process under any run of reserves and releases, the release of a surface view among them | `src/process/mmap_va.rs` `reserve`, `reserve_guarded`, `release`, `release_guarded` (the release of a view gives back only a live guarded range of exactly its base and length; no range or guard handed out overlaps another) | `userland/kernel_proofs` `mmap_va_views` |
| A guest pins under any run of maps, pins, unpins, reprotects, unmaps in whole or in part, exits and the compositor attaches and releases | `src/kernel_core/surface_registry/pin/unmap_rule.rs` `on_unmap`, `pin_rule.rs` `pin_frames`, `register_rule.rs`, `share/rights_rule.rs` and `rights_attach.rs`, in the kernel_proofs pin model (no view reads a freed or reused frame, every view is read-only, every frame the registry keeps is a live surface or listed to free, and none is held once every view and guest is gone) | `userland/kernel_proofs` `pin_world` |
| net.core LISTEN, ACCEPT, CLOSE and the reap over listeners | `userland/capsule_net_core/src/listeners/table.rs` `Listeners` and `listeners/gate.rs` (one listener a port, owner only, bounded backlog; net.sockets alone, Direct only) | `userland/net_proofs` `net_listen` |
| net.core requests on `net.tcp`, and the LISTEN and ACCEPT bodies | `userland/capsule_net_core/src/server/parse_req.rs` `parse` and `server/handlers/tcp/passive_body.rs` `listen_port`, `accept_handle` (never past the bytes sent; port 0 refused) | `userland/net_core_proofs` `net_tcp_passive` |
| capsule manifest | `src/security/capsule_manifest/decode` | `userland/admission_proofs` `manifest` |
| NONOS-ID certificate | `src/security/nonos_id_cert/decode` | `userland/admission_proofs` `id_cert` |
| STARK attestation trailer | `nonos-attest-path` `parse_v4` (the crate the spawn gate of the kernel calls, `src/security/capsule_attest/path.rs`); `stark-attest` `verify_attestation_trailer` | `nonos-attest-path` `v4_parse`; `stark-attest` `trailer` |
| `.approval` record (104-byte binary, not CBOR) | `nonos-boot-measure` `record::parse` | `nonos-boot-measure` `record_parse` (any bytes), `boot_record` (mutated real records through `check`) |
| Nym gateway and client bytes | `capsule_net_nym` ws frame, fragment, padding, request header, reply reassembly and reply message | `userland/nym_reply_proofs` `nym_inbound` |
| market catalogue and replies | `userland/market_proto` readers and `reply_body` | `userland/market_proto` `catalogue`, `linux_policy` |
| firmware AML (DSDT, SSDT) and the hardware behind it | `userland/nonos_aml` block, parser, loader, interpreter | `userland/nonos_aml` `aml` |
| capsule ELF header | `src/elf` | `userland/kernel_proofs` `elf_header` |
| web page markup | `capsule_browser` HTML input decode, tokenizer, tree builder and fragment parser | `userland/capsule_browser_html_proofs` `html` |
| what a server sends the browser | `capsule_browser` `http` head scan (status, interim responses, fields, Content-Length, Transfer-Encoding, Content-Encoding, Content-Type and charset, Location), keep-alive framing, chunked bodies, inflate and Brotli codings, text transcoding (framing never past what arrived, and the same alone) | `userland/browser_http_proofs` `http_response` |
| Bluetooth controller events and ACL data | `nonos_bt_wire` HCI event and LE meta readers, ACL header, L2CAP reassembly, LE signaling, ATT responses | `userland/nonos_bt_wire_proofs` `bt_wire` |
| SMBIOS entry point and structure table | `nonos_smbios` entry, walk, structure, text, identity, chassis, quirk; the entry check of the kernel and copy | `userland/nonos_smbios_proofs` `smbios` |
| USB mass storage device answers | `capsule_driver_usb_msc` descriptors, CSW, SCSI replies, request parser, xHCI replies; `nonos_uas` status | `userland/usb_msc_proofs` `usb_msc` |
| what an rtl8169 writes to its receive ring, and its interrupt status | `capsule_driver_rtl8169` `src/rx` `recv_one` (a slot the part still owns or an interrupt error leaves the ring where it was; otherwise one whole frame copied from its own slot, within the Ethernet bound and the caller buffer, or none, and the slot handed back either way) | `userland/rtl8169_proofs` `rtl8169_rx` |
| an NTB a CDC-NCM device sends | `capsule_driver_cdc_ncm` `ncm/nth.rs`, `ncm/ndp.rs` and `ncm/ntb_in.rs` `datagrams` (NTH16 and NTH32, every NDP along the chain read at most once), and `recv` handing each datagram up (every datagram whole inside the block the header gives, past index 0 and at least an Ethernet header long, at most 40 a block; those that fit the buffer of the caller handed up in order, byte for byte) | `userland/cdc_ncm_proofs` `cdc_ncm_ntb` |
| bulk IN transfers a CDC-ECM device ends, of any length, idle looks and errors among them | `capsule_driver_cdc_ecm` `ecm/receive.rs` `recv` and `ecm/frame.rs` `received_len` (a frame handed up is the leading bytes of the transfer, 14 to 1514 long and within the buffer of the caller, from a transfer that ended short and did not follow one that filled the buffer; the error of the bus passed up) | `userland/cdc_ecm_proofs` `cdc_ecm_rx` |
| a bulk IN transfer as an AX88179 frames it | `capsule_driver_ax88179` `ax/rx_header.rs` `parse` (held to the model in `rx_model.rs`, written from the parser of Linux) and `ax/receive.rs` `recv` (each frame after its pad, before the table and the trailer, 14 to 1514 bytes, at most 64 a transfer, none from a trailer that lies or a transfer that filled the buffer; those that fit the buffer of the caller handed up byte for byte) | `userland/ax88179_proofs` `ax88179_rx` |
| the reply of the driver.xhci0 to a bulk IN poll, carrying what a USB network device sent | `nonos_usbnet` `xhci/call.rs` `call` and `xhci/bulk.rs` `bulk_in_poll`, the bus every USB NIC driver (NCM, ECM, AX88179) receives through (the poll asks for no more than the caller buffer and one transfer; a count taken only from a reply to this request whose length word covers it and its bytes; those bytes are what the caller gets) | `userland/usbnet_proofs` `usbnet_bulk_in` |
| flattened device tree from firmware | `src/arch` fdt header, blocks, nodes, properties and every finder (memory, cpus, reserved memory, uart, gic, timer, pci, psci, smmu, framebuffer, chosen) | `userland/fdt_proofs` `fdt` |
| monitor EDID | `nonos_edid` base block, CTA and DisplayID extensions, walk and query; the loader `gop/pick.rs` reader | `userland/edid_proofs` `edid` |
| UFS controller registers, UPIU responses and unit data | `capsule_driver_ufs` bring-up, REPORT LUNS, READ CAPACITY, sense, block read and write | `userland/ufs_proofs` `ufs_volume` |
| eMMC and SD host registers, card registers and EXT_CSD | `capsule_driver_sdhci` bring-up, CID, CSD, EXT_CSD, the read/write request head; the kernel eMMC and SD host lists | `userland/emmc_proofs` `emmc_volume` |
| what a virtio-net device writes in the receive used ring and buffers: the used index, each entry id and length, at any ring position | `capsule_driver_virtio_net` `rx.rs` `take_one` (never a panic; a frame at most 1514 bytes and inside the buffer of the caller, copied from exactly the buffer the id names after the header; an id past the buffers dropped and never posted back; any other entry posts its own buffer back, wiped over what the device wrote) | `userland/virtio_net_proofs` `virtio_net_rx` |
| what a vmxnet3 device writes in the receive completion ring, round after round: each completion slot, queue, SOP and EOP, error bit, length and gen | `capsule_driver_vmxnet3` `server/handlers/rx_fill.rs` `fill` over `queue/rx_consume.rs` `consume` (never a panic; a completion taken only while its gen is that of the ring; one for another queue or slot than the one after the held-back descriptor is stray and posts nothing; a whole, error-free frame of 14 to 1514 bytes is copied from exactly that slot; anything else is dropped; every slot taken posted again; a batch within its frame and byte bounds) | `userland/vmxnet3_proofs` `vmxnet3_rx` |
| SOCKS5 client bytes and the request of the proxy frames | `capsule_socks5` request decode (`ask`) and the connection handshake machine | `userland/capsule_socks5_proofs` `socks5_request` |
| NVGP frames between the compositor and a display driver | `nonos_gfx_wire` header, request, reply and output notice | `userland/gfx_wire_proofs` `gfx_request` |
| NVGP bodies | `nonos_gfx_wire` CAPS, SCANOUT, STATE, SURFACE, FLUSH, MODES, CURSOR, and the resize rule over them | `userland/gfx_wire_proofs` `gfx_body` |
| the request bodies of a client to the compositor | `userland/compositor/src/requests` (OP_LAYER_CONTENT held word for word, scene submit and damage clipped to the canvas, every other request read) | `userland/gfx_wire_proofs` `compositor_requests` |
| images a client asks image_codec to decode | `capsule_image_codec` `decode_sized` over PNG, BMP, GIF, JPEG and raw LZ4 | `userland/image_codec_proofs` `image_decode` |
| image_codec request frames and held outputs | `capsule_image_codec` request parse, reply header, output table | `userland/image_codec_proofs` `image_request` |
| what a Linux guest writes to the SOCKS endpoint at 127.0.0.1:9050 | `capsule_linux` `linux/net/routed/socks` SOCKS5 greeting, RFC 1929 username and password, SOCKS4 and SOCKS4a requests and the conversation over them | `userland/capsule_linux_proofs` `linux_socks` |
| the 44 bytes a Linux guest hands TCSETS2, TCSETSW2 or TCSETSF2 | `capsule_linux` `linux/console/termios2.rs` `from2` (refused unless 44 bytes; the two line rates of only c_cflag are chosen, each the code named or, by number, a named rate of that speed or the one there was; settings read back by TCGETS2 and set again come back unchanged) | `userland/capsule_linux_proofs` `termios2_set` |
| the bytes the NONOS terminal sends a Linux console, under any c_iflag a guest set | `capsule_linux` `linux/console/tty_rules.rs` `map_input` (each byte read is the one typed, in order, its eighth bit cleared under ISTRIP, a carriage return dropped under IGNCR or a newline under ICRNL, a newline a carriage return under INLCR, every other byte as typed) | `userland/capsule_linux_proofs` `tty_input_map` |
| the boxes a Linux guest names in wl_surface.damage_buffer, at any scale, and the box a commit shows | `capsule_linux` `linux/wayland/damage_boxes.rs` `Boxes` (at most four kept, none empty, each named box inside one kept box and every kept box inside the one box round all named; cut to the box shown, each lies inside it) | `userland/capsule_linux_proofs` `damage_boxes` |
| a Linux guest Wayland requests, raw wire bytes, shm descriptors and desktop input | the Wayland server of the Linux personality (`capsule_linux` `linux/wayland`) decode, dispatch, pools, surfaces, xdg roles, seat, data devices and teardown | `userland/capsule_wayland_proofs` `wayland_session` |
| what a git server sends and what a repository holds on disk | `userland/nonos_git` pkt-lines, the ref advertisement and its capabilities, a fetch reply, packs (header, entries, delta chains, index rows), deltas, `.idx` lookup, the index file, trees (encoding keeps every name, mode and id, and is stable), commits, zlib (deflate then inflate is the input), git config files (`.git/config`, `~/.gitconfig`: a value written reads back, and setting twice is setting once) | `userland/nonos_git` `pktline`, `advert`, `fetch_reply`, `pack`, `delta`, `pack_index`, `index`, `tree`, `commit`, `zlib`, `config` |
| a TLS server certificate chain and records | `nonos_tls` DER walker, certificate field readers, chain check, record framing and server hello (no byte string chains to a trusted root; every framed record ends inside the input) | `userland/tls_proofs` `tls_cert`, `tls_record` |
| a TLS server keys, signatures and X25519 points, checked in the caller | `nonos_tls` `crypto_inproc` (`inproc-crypto`): RSA, ECDSA P-256 and P-384 verify and X25519 (both sides of an agreement match; a signature made from the input verifies and one bit flipped does not) | `userland/tls_proofs` `tls_inproc_verify` |
| a line typed in an nsh session | `userland/nonos_shell` `Session::run_line` (service, ping, nslookup and every other builtin; the host asked only for a registry name or a DNS name, and the few echoes of a ping) | `userland/nsh_server_proofs` `nsh_shell_line` |
| the bytes a terminal sends the line editor of the shell, cut anywhere | `userland/nonos_shell` `edit::decode::Decoder` (every key the same however the bytes are cut; a control sequence held to 32 bytes and the rest swallowed to its end; a paste held to 16 KiB; a byte that is not UTF-8 dropped) | `userland/nonos_shell_proofs` `edit_decode` |
| a session of keys, time, resizes, output from above, detaching and attaching | `userland/nonos_shell` `edit::Editor` (drawn on a terminal model: nothing written but the escapes of the editor, every character of the line and prompt shown escaped when it is a control or a bidirectional mark, the line valid UTF-8 within 8 KiB, the cursor inside the area of the line) | `userland/nonos_shell_proofs` `edit_keys` |
| text pasted into the shell | `userland/nonos_shell` `edit::Editor` paste (the line is the paste as text, cut to its bound; it never runs without Enter) | `userland/nonos_shell_proofs` `edit_paste` |
| a typed command as the editor reads it | `userland/nonos_shell` `edit::{lex, highlight, complete, join}` (tokens and colours inside the text, the span of a completion ending at the cursor, a joined command keeping every byte but its line ends) | `userland/nonos_shell_proofs` `edit_line` |
| keys, time and window sizes into the shell behind an nsh session | `userland/nonos_shell` `term::TermShell` (as nsh.front runs it: nothing after its exit, every recorded command one line the session reads, every drawn byte, command output included, nothing a terminal would act on unasked) | `userland/nonos_shell_proofs` `term_keys` |
| what an e1000 (8254x) writes back into its legacy RX descriptors and buffers | `capsule_driver_e1000` `queue/rx_consume.rs` `consume` and `queue/rx_batch.rs` `take_batch` (a slot taken only with DD, in ring order, and cleared; a frame only from a whole, error-free descriptor not ending a split frame, 1 to 1514 bytes of its own slot; a batch inside the caller frame and byte limits) | `userland/e1000_proofs` `e1000_rx` |
| an e1000 frame handed to a caller, whatever the part wrote back, through a reply buffer of any size | `capsule_driver_e1000` `server/handlers/rx_packet.rs` `handle` (OP_RX_PACKET: one reply a request, never longer than its buffer, its header echoing the request and naming exactly the bytes sent; E_AGAIN while the head slot is not done; E_IO for a slot `consume` lets go or a frame the buffer cannot hold whole; otherwise the length, then exactly the frame from its own slot; every slot taken handed back through RDT) | `userland/e1000_proofs` `e1000_rx_reply` |
| what an e1000e (82574, 82583, I217 to I219) writes back into its legacy RX descriptors and buffers | `capsule_driver_e1000e` `queue/rx_consume.rs` `consume` and `queue/rx_batch.rs` `take_batch` (a slot taken only with DD, in ring order, and cleared; a frame only from a whole, error-free descriptor not ending a split frame, 1 to 1514 bytes of its own slot; a batch net.core `batch_frames` reads whole, inside the caller frame and byte limits) | `userland/e1000e_proofs` `e1000e_rx` |
| an e1000e frame handed to a caller, whatever the part wrote back, through a reply buffer of any size | `capsule_driver_e1000e` `server/handlers/rx_packet.rs` `handle` (a copy of the OP_RX_PACKET handler of e1000: one reply a request, never longer than its buffer, its header echoing the request and naming exactly the bytes sent; E_AGAIN while the head slot is not done; E_IO for a slot `consume` lets go or a frame the buffer cannot hold whole; otherwise the length, then exactly the frame from its own slot; every slot taken handed back through RDT) | `userland/e1000e_proofs` `e1000e_rx_reply` |
| what an igb (82575 to I211) writes back into its advanced RX descriptors and buffers | `capsule_driver_igb` `queue/rx_consume.rs` `consume`, `queue/rx_wb.rs` `parse` and `queue/rx_batch.rs` `take_batch` (a slot taken only with DD, in ring order, and put back in read format with its own buffer; a frame only from a whole descriptor with no frame error bit, not ending a split frame, 1 to 1514 bytes of its own slot; every other slot counted dropped; a batch net.core `batch_frames` reads whole, inside the caller frame and byte limits) | `userland/igb_proofs` `igb_rx` |
| an igb frame handed to a caller, whatever the part wrote back, through a reply buffer of any size | `capsule_driver_igb` `server/handlers/rx_packet.rs` `handle` (a copy of the OP_RX_PACKET handler of e1000 over the advanced ring: one reply a request, never longer than its buffer, its header echoing the request and naming exactly the bytes sent; E_AGAIN while the head slot is not done; E_IO for a slot `consume` lets go or a frame the buffer cannot hold whole; otherwise the length, then exactly the frame from its own slot; every slot taken handed back through RDT) | `userland/igb_proofs` `igb_rx_reply` |
| what an igc (I225, I226) writes back into its advanced RX descriptors and buffers | `capsule_driver_igc` `queue/rx_consume.rs` `consume`, `queue/rx_wb.rs` `parse` and `queue/rx_batch.rs` `take_batch` (a slot taken only with DD, in ring order, and put back in read format with its own buffer; a frame only from a whole descriptor without RXE, not ending a split frame, 1 to 1514 bytes of its own slot; a batch net.core `batch_frames` reads whole, inside the caller frame and byte limits) | `userland/igc_proofs` `igc_rx` |
| an igc frame handed to a caller, whatever the part wrote back, through a reply buffer of any size | `capsule_driver_igc` `server/handlers/rx_packet.rs` `handle` (a copy of the OP_RX_PACKET handler of e1000 over the advanced ring: one reply a request, never longer than its buffer, its header echoing the request and naming exactly the bytes sent; E_AGAIN while the head slot is not done; E_IO for a slot `consume` lets go or a frame the buffer cannot hold whole; otherwise the length, then exactly the frame from its own slot; every slot taken handed back through RDT) | `userland/igc_proofs` `igc_rx_reply` |
