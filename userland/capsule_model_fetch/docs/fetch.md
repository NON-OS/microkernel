# capsule_model_fetch: the network route, the catalogue, failures and verification

This page covers the route the downloads take, the signed catalogue and its pins, the failure model, and how the tool is verified.

## Network route

`Route::chosen()`, from `nonos_route_link`, reads the system default network
(`Field::NetworkRoute`, set at setup and in Settings) and looks up `net.socks5`
and `net.anon`, once per run ([`src/get/run.rs`](../src/get/run.rs)). `pick` in
`nonos_route_link/src/pick.rs` decides; model_fetch_proofs and route_link_proofs
both hold it for every answer. [`src/net/route.rs`](../src/net/route.rs) then opens the link. Nym
(the default, also when the policy store holds an unknown value or cannot be
asked): `net.socks5`, a SOCKS5 CONNECT that sends the host name unresolved.
Tor: `net.anon`, a three-hop circuit to an exit that resolves the host.
Direct: TCP through `net.sockets`, only when that is the default. A default
whose network is not running is no route: a file with bytes still to come is
put down with its mark and refused, and nothing is asked of another network.
A route that fails a request fails it. `nonos_tls` checks the certificate chain against built-in
roots for the host, with signature checks done by `crypto_pool`. A 206 must
start at AT and give the pinned total; a 200 must have the pinned length, and
its first AT bytes are skipped. Up to 5 redirects, to `https://` only.

## Signed catalogue and pins

`mk/22-models.mk` runs `tools/nonos-qwen-tier.py catalogue`, which builds
`$(TARGET_DIR)/models/catalogue.bin` from the pins in
`userland/capsule_linux/src/linux/file/models/pinned*.rs` and signs it with the
marketplace operator Ed25519 seed. Without the seed it is empty, and the
capsule says so and exits 3. Layout: `NXQWEN01`, serial, mirror base, tiers
(word, memory, files: name, length, SHA-256, URLs), 64-byte signature. A file
URLs are `NONOS_MODEL_MIRROR/TIER/FILE` when the build set it, then Hugging
Face (the Qwen team repository, or ggml-org for Qwen3.5 and Qwen3.6), both by the name its publisher gives the file. `catalogue/check.rs` verifies the signature under
`.keys/marketplace_operator_ed25519.pub`, parses strictly, and `catalogue/admit.rs`
requires each file to be a name the data volume can keep and to equal a
compiled-in pin (`src/pins`, the same tables by `#[path]`) in tier, length and
SHA-256, with a mirror. One mismatch refuses the whole catalogue before any
fetch.

A name the volume keeps is at most 49 bytes with its slash, so that
`<name>.partial` and `<name>.sha256` fit a 56-byte directory entry
(`src/fs/blockfs/dir_consts.rs`, `src/fs/blockfs_volume/import_feed/live.rs`).
`pinned.rs` stops the build on a pin that is longer, `nonos-qwen-tier.py`
refuses to write a catalogue naming one, and the fetcher refuses one at load.
The parts of Coder 7B, 14B and 32B are published under 52 to 54 bytes, so
they are pinned and kept without `-instruct` and downloaded by their
published names (`tools/nonos_qwen_tier/upstream.py`).

## Failure model

Before the first byte of a tier, its memory need from the signed catalogue is
held to the total memory of the machine (`MkProcStat`): a tier that needs more
is refused in one sentence naming both, and nothing of it is downloaded
([`src/get/memory_need.rs`](../src/get/memory_need.rs)). Memory the kernel will not report refuses
nothing; qwenchat checks again against free memory before it loads.

Each file ends in one line: `already here, verified`, `verified against the
signed pin`, or `refused:` with the reason and errno name ([`src/errno.rs`](../src/errno.rs)). A
mirror fault (unreachable, TLS or certificate failure, HTTP status, wrong
length, 60 s without a byte) is printed with the mirror host. The same mirror
is tried again if bytes came, else the next, waiting 1 s more per failure in a
row, up to 10 s. After 3 rounds of every mirror with no byte, the stream is put
down with its mark and the file refused, saying how much is kept. EBADMSG at
finish starts the file again from byte 0 at the next mirror while one is
untried. A refused file stops its tier; later tiers go on. Resume: after
Ctrl-C the kernel keeps the stream and the next `qwen get` goes on from the
last byte fed; after a reboot, from the last mark (at most 64 MiB lost).

## Verification

`userland/model_fetch_proofs` reads a catalogue written by
`tools/nonos-qwen-tier.py` under a test key with the `parse.rs` of the capsule, `read.rs`, `types.rs` and pins. It checks the signature (and its
failure after one flipped byte), serial, base and 17 tiers, entries equal to
the pins in order, the NONOS URL before Hugging Face, and that a body one byte
short does not parse, that `admit.rs` takes that catalogue and refuses one
naming a file the volume cannot keep, and the memory check on the
the numbers of the catalogue. It holds `nonos_route_link` `pick.rs` for every answer the policy store
could give, and the store install of a Qwen tier in its pure parts: the
listing as the kernel names it, the tier tables of the personality and
`model_dep.rs`, `exit.rs`, and the sentences of the store. It does not cover
`check.rs`, the network code or the kernel feed path. Run it, and the
the tests of writer, from the repository root:

```text
(cd userland/model_fetch_proofs && RUSTFLAGS= cargo test --release)
python3 -m unittest discover -s tools/nonos_qwen_tier -t tools
```
