# capsule_model_fetch

## Role

`capsule_model_fetch` is `tool.model-fetch`, the program behind `qwen get
TIER...` and `qwen tiers` in the Terminal. It checks the signed model
catalogue built into it, downloads the files of the Qwen tiers a person names
over HTTPS, and feeds each file to the kernel, which seals it into the data
volume and links it only when its SHA-256 is the pinned digest. `qwen tiers`
prints the size of each tier, the memory it needs, and how much the volume holds.

```text
Terminal: qwen get TIER -> MkToolRun("tool.model-fetch") -> verified spawn
catalogue.bin -> Ed25519 check -> pin check -> files and mirror URLs
each file:
  MkDataFeedBegin(name, sha256, bytes)        -> byte AT to start from
  GET, Range: bytes=AT-  (TLS over net.socks5 | net.anon | net.sockets)
  body -> batches of up to 1 MiB -> MkDataFeed -> kernel seals and hashes
  MkDataFeed(end=1) -> SHA-256 is the pin ? link the file : EBADMSG
```

## Parts

- [How it is spawned, the microkernel contract and authority](docs/spawn.md)
- [The network route, the signed catalogue and pins, failures and verification](docs/fetch.md)
