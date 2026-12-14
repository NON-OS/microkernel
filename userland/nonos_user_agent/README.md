# nonos_user_agent

`nonos_user_agent` holds the one User-Agent every NONOS tool sends over HTTP: [`TOOL`](src/lib.rs#L34 "TOOL") is `curl/8.11.1`, what a widely used command-line client sends, so the header tells a server or a Tor or Nym exit nothing about which machine or which tool asked ([`lib.rs:17`](src/lib.rs#L17 "User")). Its users are `capsule_linux`, `capsule_model_fetch`, `capsule_net_nym`, `capsule_terminal` and `capsule_recon_probe`, with `app_image_proofs`, `demo_screen_proofs` and `terminal_host_proofs` on the host (their `Cargo.toml`). `no_std`.

Before it, each tool named itself (`nonos`, `nonos-nym`, `nonos-nox`), which told every server the request came from a NONOS machine ([`lib.rs:19`](src/lib.rs#L19 "nonos")). The browser sends its own header, and `nonos_download` sends a browser header ([`request.rs:27`](../nonos_download/src/request.rs#L27 "AGENT")). `nonos-ci/user_agents.py` fails the static checks on a request header that names NONOS.

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L34 "TOOL") | the `TOOL` constant |

## Run it

```
cargo test --manifest-path userland/nonos_user_agent/Cargo.toml
```

Run here on 2026-12-14: 0 tests. The header check is `python3 nonos-ci/user_agents.py`, which printed "ok no request names NONOS in its User-Agent" here on the same date.

## Limits

- The TLS ClientHello is still NONOS, so a server or exit that reads both can still tell ([privacy guarantees](../../docs/security/privacy-guarantees.md), section 4).
