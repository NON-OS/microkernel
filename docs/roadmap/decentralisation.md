# Decentralisation

NØNOS works fully with no server run by the NØNOS project or by anyone else.
Install, update, the Agora, publishing, backups and city visits all work on
a machine whose only route out is Tor or Nym and whose only peers are other
machines. This page is the design; the rows are DC-1 to DC-9 in
[the release rows](../release/0.9.4/privacy.md).

## What replaces each server

| Function | Without a server |
|---|---|
| Updates | release images and deltas are content-addressed and signed by the release signer; any machine may mirror them; a client fetches from any mirror or peer over Tor or Nym and trusts the signature and the rollback floor, never the source ([updates.md](updates.md)) |
| Packages | the same: content-addressed, signed, mirrored by any machine, verified offline against the package drive tree ([pkg drive](../userland/package-drive/operations.md)) |
| The Agora index | listings carried between machines over Nym ([world.md](world.md)); settlement and bonds on the NOX contracts ([nox-agora.md](nox-agora.md)); a listing, its receipt and its package verify offline |
| City visits | over Nym and onion services, with no accounts ([world.md](world.md)) |
| Backups | to the machines of the user itself over the local Mesh link ([mesh.md](mesh.md)), or to any storage the user names, encrypted before it leaves |
| The bot | GitHub only when the user enables it and names the account ([bot.md](bot.md)) |
| Time | from the Tor and Nym consensus, not clear NTP |

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    m1[Machine] -->|signed image, any mirror, over Nym| m2[Peer or mirror]
    m1 -->|listings, reconciliation, over Nym| m3[Other machines]
    m1 -->|bond, settlement| c[NOX contracts]
    m1 -->|backups, local link only| m4[User other machine]
```

## Trust

A machine trusts keys, not hosts. The keys it holds are the release
signer key (for images and the package drive) and those of each publisher (for
listings). No other key holder exists, and no server identity is ever a
reason to accept bytes. The release signer ceremony and key backup are
documented in [the Apple release signing page](../apple/release-signing.md)
and are never automated.

## The kill-switch gate

DC-8 is the test of the whole: with every server the NØNOS project runs
switched off, two real machines, one fresh, each do all of:

1. install from an image fetched from a peer;
2. update to a newer signed image fetched from a mirror;
3. browse the Agora and install an application;
4. publish an application;
5. visit the other machine city.

The run is recorded with captures that show every connection went over Tor
or Nym to peers, mirrors or the Nym and Tor networks themselves.

## What is not claimed

The Tor and Nym directories and relays are third-party infrastructure that
the machine depends on to reach anything. Chain reads for bonds use a public
Ethereum endpoint over Nym, named in [world.md](world.md). A user with no Tor
or Nym reachability works offline.
