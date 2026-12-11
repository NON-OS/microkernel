# nonos_receipt

NRC v1, the NØNOS receipt chain: how a program came to run on a machine,
from the sealed tests a person approved to the TPM quote of the machine
that ran it. The format is frozen in
[abi/receipt_chain.md](../../abi/receipt_chain.md), laid out byte by byte
in [abi/receipt_chain.toml](../../abi/receipt_chain.toml). This crate is its
codec, and the agent loop, `nonos dev build`, `nonos-verify <receipt>`, the
proofs panel and the city seals all read and write receipts through it.

- `Receipt::encode` and `Receipt::decode`: the 16-byte header, then the seven
  links (`Tests`, `Source`, `Build`, `Proofs`, `Admission`, `Results`,
  `Quote`) in kind order, each an 8-byte head and its body. Decoding refuses
  every case of §2, each with its own `Error`: an unknown version or magic,
  a link out of order, missing or repeated, a reserved field that is not
  zero, a body with bytes left over or cut short, a closed value outside its
  set, a text that is not UTF-8, and any length past its limit. The writer
  refuses the same limits, so nothing it writes is refused when read back.
- `Chain`: L0 = BLAKE3(genesis domain | header), Li = BLAKE3(link domain |
  L(i-1) | head | body). `head()` is L6, the challenge link 7 attestation
  document is made with; `id()` is L7, the receipt id.

- `Bundle`: a receipt followed by attachments (§5), each `kind | reserved |
  len` and its bytes, in any order: the ELF, the trailer, the source, test
  files, inference records, the NEVL events and the Lean proof sources. A
  once-only kind given twice, an unknown kind, files out of path byte order
  and a test path given twice are refused. Attachments are not chained: a
  the chain of the bundle is that of its receipt.

Two values read whatever they are, because the checker (`nonos-verify`)
names them rather than the codec: link 4 `sorry_count` and link 5
admission kind byte.

It is `no_std` with `alloc`; its one dependency is `blake3` (pure).

## Tests

```sh
cd userland/nonos_receipt
cargo test
```

- `tests/round_trip.rs`: encode then decode is the identity, and decode then
  encode gives the same bytes, for every closed value, empty lists and every
  limit at its edge.
- `tests/refusals.rs`: each refusal of §2.
- `tests/limits.rs`: each limit, refused by the writer and the reader.
- `tests/chain.rs`: the chain is §3 formula, and a byte changed in link i
  leaves L0 to L(i-1) as they were and changes L(i) to L7, for every body
  byte of every link.
- `tests/bundle.rs`: a bundle read back whole, and each refusal of §5.
- `tests/spec.rs`: the code against receipt_chain.toml, so that changing
  either alone fails.
