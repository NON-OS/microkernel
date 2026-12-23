# capsule_shield: keys, network and prover

This page covers how the service holds the recovery words and its keys, how
every byte reaches the network, and the prover it ships.

## Keys and secrets

- The recovery words arrive once, from the keyring through the window, and
  are held in a wrapper that zeroes them when the job ends, whether it ran or
  was refused. The request buffer is zeroed after every reply.
- The file key of the store is sealed under a key derived from the machine root
  (`nonos_vault`, `userland/capsule_shield/src/guard.rs`), which the TPM gives only to this machine in
  the boot state that sealed it. A store opens only when its derived account
  is that of the window.
- Randomness is the CSPRNG of the kernel through the custom backend of the getrandom; a
  short draw is an error, never zeros (`userland/capsule_shield/src/random.rs`).

## Network

Every byte goes over the anonymity network the machine has chosen, Nym or
Tor, through `nonos_route_link` with TLS 1.3 from `nonos_tls`. Direct is
refused, never fallen back to. The one exception is a `devnet` build, a
development image alone: it dials the one RPC name of the local test chain
directly at the boot lane (`shield_core/src/net/tor/stream_open.rs`).
The older pool on Sepolia is in a `devnet` build alone, and with it the
landers. They are reached as their five Tor onion services (`<56 letters>.onion`, `shield_core/src/net/pools.rs`), the same list
the phones use, through `net.anon` whatever the default network; when none
lands a spend, the window offers Settle it myself, with the sentence on what
that links, after a refusal or 30 minutes.

## The prover

`nox_prover` from STARKs, unchanged, at the commit the flake pins. The
capsule ships the periodic cache the prover proves from, made and checked by
the Nix build (`userland/capsule_shield/src/periodic.rs`); without it a proof costs about a quarter
more time and half a gigabyte more memory.
