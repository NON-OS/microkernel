# System calls: crypto, admin and graphics

Part of the [generated reference](README.md).

16 calls, in tag order. The number is the four ASCII letters of the tag packed little-endian. The gate is the capability check the kernel applies before the call runs; `valid_token` admits any valid token.

`python3 tools/doc_ref/doc_ref.py` writes this page from `abi/syscalls.toml` and `src/syscall/abi/registry/`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Tag | Number | Name | Gate | Arguments | Returns |
|---|---|---|---|---|---|
| `APPS` | `0x53505041` | `AdminPolicyPush` | `PolicyPush` | `field_id: u64` in, `kind: u64` in, `value_ptr: u64` in, `value_len: u64` in | `i64` |
| `ARBT` | `0x54425241` | `AdminReboot` | `PowerControl` | none | `!` |
| `ASDN` | `0x4E445341` | `AdminShutdown` | `PowerControl` | none | `!` |
| `CDAD` | `0x44414443` | `CryptoDecryptAad` | `Crypto` | `algo: u64` in, `key_ptr: u64` in, `nonce_ptr: u64` in, `frame_ptr: u64` in, `frame_len: u64` in, `plaintext_ptr: u64` out | `i64` |
| `CDEC` | `0x43454443` | `CryptoDecrypt` | `Crypto` | `key_id: u64` in, `ct: u8*` in, `ct_len: usize` in, `pt_out: u8*` out, `pt_cap: usize` in | `i64` |
| `CEAD` | `0x44414543` | `CryptoEncryptAad` | `Crypto` | `algo: u64` in, `key_ptr: u64` in, `nonce_ptr: u64` in, `frame_ptr: u64` in, `frame_len: u64` in, `ciphertext_ptr: u64` out | `i64` |
| `CENC` | `0x434E4543` | `CryptoEncrypt` | `Crypto` | `key_id: u64` in, `pt: u8*` in, `pt_len: usize` in, `ct_out: u8*` out, `ct_cap: usize` in | `i64` |
| `CHKF` | `0x464B4843` | `CryptoHkdfSha256` | `Crypto` | `frame_ptr: u64` in, `frame_len: u64` in, `out_ptr: u64` out, `out_len: u64` in | `i64` |
| `CHMC` | `0x434D4843` | `CryptoHmacSha256` | `Crypto` | `key_ptr: u64` in, `key_len: u64` in, `data_ptr: u64` in, `data_len: u64` in, `out_ptr: u64` out | `i64` |
| `CHSH` | `0x48534843` | `CryptoHash` | `Crypto` | `alg: u32` in, `data: u8*` in, `len: usize` in, `out: u8*` out, `out_len: usize` in | `i64` |
| `CKEC` | `0x43454B43` | `CryptoKeccak256` | `Crypto` | `data: u64` in, `len: u64` in, `out: u64` out, `out_len: u64` in | `i64` |
| `CMKY` | `0x594B4D43` | `CryptoMachineKey` | `Crypto` | `label_ptr: u64` in, `label_len: u64` in, `out_ptr: u64` out | `i64` |
| `CRND` | `0x444E5243` | `CryptoRandom` | `valid_token` | `buf: u8*` out, `len: usize` in | `i64` |
| `CXPK` | `0x4B505843` | `CryptoX25519Public` | `Crypto` | `private_ptr: u64` in, `out_ptr: u64` out | `i64` |
| `CXSH` | `0x48535843` | `CryptoX25519Shared` | `Crypto` | `private_ptr: u64` in, `public_ptr: u64` in, `out_ptr: u64` out | `i64` |
| `GDIM` | `0x4D494447` | `GraphicsDisplayDimensions` | `GraphicsDisplayQuery` | `display_id: u32` in, `width_out: u32*` out, `height_out: u32*` out, `mm_out: u32*` out, `why_out: u32*` out | `i64` |
