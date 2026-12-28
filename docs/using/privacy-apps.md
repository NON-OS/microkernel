# Privacy apps

The Linux apps in the Marketplace whose job is privacy: what each one protects, what it leaves exposed, and where its box stops. Every app here is an Alpine v3.20 package that the store installs in the box its release is sold with ([The marketplace catalogue](../userland/marketplace-catalogue.md)).

Each claim is marked with how far it has been checked:

- **booted**: seen on a NONOS boot, with the log kept;
- **host-tested**: checked by a test or a tool run on a build machine, not on a boot;
- **design**: what the code and the source of the app itself say should happen, not yet seen either way.

The install and download of Profanity and a run in its box are booted (docs/market/evidence/catalogue/profanity-mirror); its connection is not. The boot plan for each app is in [catalogue-boot-plan.md](../market/catalogue-boot-plan.md).

## What every networked app here shares

- **No direct connection.** A Linux app reaches the network only with NET_ANON in its box. Its streams leave over Tor when Tor is the default, and over the Nym mixnet otherwise, including when the default is Direct. A guest is never given a direct socket, and a failure on one network never falls back to another ([`guest_route.rs:17`](../../userland/capsule_linux/src/linux/net/guest_route.rs#L17 "guest")). *design*
- **Names are not looked up here.** An app lookup of a name is answered inside the personality with a stand-in address, and the name itself travels to the exit, which resolves it there ([`dns/mod.rs:17`](../../userland/capsule_linux/src/linux/net/dns/mod.rs#L17 "lookups"), the plan). So the network this machine sits on sees no lookup. Only A queries are answered: an app that asks for SRV or TXT records gets no answer and must be given a host and port ([`decide.rs:32`](../../userland/capsule_linux/src/linux/net/dns/decide.rs#L32 "TYPE_A")). *design*
- **The name goes by name on both networks.** Over Tor the stream goes to net.anon with the name; over Nym it goes through net.socks5 as a SOCKS5 CONNECT naming the host (a DOMAINNAME), the way the downloads of an install go, never through a socket that would need an address. *host-tested* (the frames and the route rule, capsule_linux_proofs) A connection over Nym is not yet seen on a boot. *design*
- **A network still coming up is waited for.** A connect made while the network has no circuit or link yet, or before the system choice of network can be read, waits up to 45 seconds, as an install does, and only then fails as unreachable ([`mod.rs:25`](../../userland/capsule_linux/src/linux/net/routed/mod.rs#L25 "45")). It is never sent on the other network instead, and a network that cannot be read is never taken to be Nym. A destination that refuses fails at once. *host-tested* (the retry rule)
- **What you see when a connection cannot open.** The app Terminal window shows one line naming the network and why, never the host or port, for example `[LINUX] net: Nym could not open a stream: the Nym mixnet is not connected yet` ([`line.rs:46`](../../userland/capsule_linux/src/linux/net/routed/line.rs#L46 "could")). The app then reports its own error, usually "network unreachable". The line goes only to that window, never to a log or the serial console. *design*
- **A SOCKS proxy for apps that want one.** An app with NET_ANON also finds a SOCKS proxy at 127.0.0.1:9050, the Tor usual address (SOCKS5 without a password, SOCKS4 and SOCKS4a; connections only, no IPv6). It is the same path as a plain connection: the same box rules, the network you chose, the name passed on unresolved ([`endpoint.rs:17-18`](../../userland/capsule_linux/src/linux/net/routed/endpoint.rs#L17-L18 "NET_ANON")). An app set to use the Tor proxy works as it is, and one that recognises a Tor proxy treats the route as one ([`endpoint.rs:17`](../../userland/capsule_linux/src/linux/net/routed/endpoint.rs#L17 "SOCKS")). *host-tested* (the SOCKS parser and replies)
- **Any destination, not a list.** These releases carry a zero `net_dests` hash, so the box allows any destination, but only over Nym or Tor. A market release cannot yet carry a destination list; until it can, a list would only refuse every connection. *host-tested* (the policy bytes)
- **What the exit sees.** The exit relay or mixnet exit sees the name and port of the server, and, unless the protocol of the app itself encrypts, what is sent. Every app below uses TLS to its server.
- **One program per box.** A release box names one program. Any other program in the same package is refused at its installed path ([The marketplace catalogue](../userland/marketplace-catalogue.md)). *host-tested*
- **Home belongs to the app alone, and it lasts until power off.** FILES_HOME gives the app its own home (`/root` and `/home/<app>`) and nothing of the other files of the person. It is kept in memory from one run to the next until the machine powers off, and erased when the app is uninstalled. *booted* (docs/market/evidence/catalogue/integ-boot-2026-10-26: age decrypted in one run what it encrypted in another, git committed in a repository an earlier run made). No other Linux program sees it: a busybox run listed an empty `/root` beside the home of age. *booted* (same) Other NONOS components that hold file-system access are not yet kept off it at the file service; that fix is planned. *design* A home kept across a reboot is not in yet. *design*

## Profanity: XMPP chat with OMEMO

Listing `linux.profanity`, package `profanity 0.14.0-r1` ([`linux-catalogue.lock.json:21`](../../userland/capsule_market/linux-catalogue.lock.json#L21 "profanity")), licence GPL-3.0-or-later. Box: TTY FILES_HOME NET_ANON, any destination over Nym or Tor, system calls not yet measured. The program is `/usr/bin/profanity` ([`linux-catalogue.json:48`](../../userland/capsule_market/linux-catalogue.json#L48 "profanity")), the package only one, BLAKE3 `c56437c8…0859b22`. *host-tested* (the policy, from the package the catalogue authenticated)

### What it protects

- **Your address from your server and your contacts.** The XMPP server, and every server it federates with, see the address of the exit, never that of this machine. *design*
- **Message content, with OMEMO on.** With OMEMO (XEP-0384) on, messages are end-to-end encrypted to the devices of your contact, and the servers carry ciphertext. *design* (a feature of Profanity itself; not yet seen on a boot)
- **The connection to your server.** It is TLS, checked against the CA bundle Alpine ships (`ca-certificates`, a dependency). *design*

### What it does not protect

- **Who you talk to, and when.** Your server knows your account, your contact list, your presence, and the time and size of every message. Federated servers see the same for the contacts they host. OMEMO hides none of this.
- **OMEMO is not on for a new conversation.** The default OMEMO policy of Profanity is `automatic`: it encrypts a chat only once OMEMO has been started in it. Type `/omemo policy always` once to make it the default, or `/omemo start` in each chat. Its trust mode is `manual`: a device of a contact is used only after you have checked its fingerprint (`/omemo fingerprint`) and run `/omemo trust`. *design* (`preferences.c` in the Profanity 0.14.0 source)
- **Nothing it keeps lasts past power off, today.** Its account settings, its OMEMO identity keys and its history stay in its home from one run to the next, but are gone when the machine powers off. Each boot is a new OMEMO device that your contacts must trust again. *design* (the home itself is booted; the use of it by Profanity is not)
- **Your history on this machine.** By default Profanity keeps every message in its database and chat logs in its home while it runs, including OMEMO messages after decryption. `/privacy logging off` stops that, at the cost the Profanity help names: later OMEMO messages fetched from the archive of the server may not decrypt. *design*
- **What it says about itself.** By default it tells anyone who asks its name and version, and the operating system it runs on (XEP-0092). It also sends typing notifications, read receipts and message carbons. `/privacy os off`, `/states off` and `/receipts send off` turn those off. *design*
- **Server discovery.** Profanity looks up the server SRV record, which goes unanswered here (see above). It then connects to the domain itself on port 5222. If your provider hosts XMPP on another host or port, give it with `/account set <account> server <host>` and `/account set <account> port <port>`. *design*
- **Other features.** OTR and PGP work as Profanity documents them. Anything that runs another program is refused, because the box has no EXEC: opening a link or an image in an external viewer, and a `vcard.photo.cmd` or `eval_password` command. Write your password at the prompt instead. *design*
- **Nym or Tor exits may refuse the port.** Whether a given exit carries port 5222 is up to the policy of that exit. A refused connection fails and is not retried on another network. *design*

### Using it

1. Install `linux.profanity` from the Linux tab of the Marketplace, then run `linux profanity` in the Terminal (`linux` starts a Linux program; see [Linux programs](linux-programs.md)). Its policy grants NET_ANON. It starts once, in a role without Network, and at its first connection the anonymity front grants its run the network on that policy, over Tor or Nym only ([`network-grant.md:1`](../../userland/capsule_linux/design/network-grant.md#L1 "network")). *host-tested* ([`lib.rs:17`](../../userland/linux_net_grant/src/lib.rs#L17 "granted")) `linux profanity --version` runs. *booted* (docs/market/evidence/catalogue/integ-boot-2026-10-26) A connection over Tor or Nym is not yet seen on a boot. *design*
2. `/connect you@example.org`. Give the password at the prompt.
3. `/omemo gen`, then `/omemo policy always`. Until homes are kept across a reboot, do this once per boot.
4. Before you trust a contact: compare fingerprints over another channel, then `/omemo trust <contact> <fingerprint>`.
5. Optional: `/privacy os off`, `/states off`, `/receipts send off`, `/privacy logging off`.

## Monero wallet: monero-wallet-cli

Listing `linux.monero`, package `monero 0.18.3.3-r1` ([`linux-catalogue.lock.json:17`](../../userland/capsule_market/linux-catalogue.lock.json#L17 "monero")), licence BSD-3-Clause. Box: TTY FILES_HOME NET_ANON, any destination over Nym or Tor, system calls not yet measured. The program is `/usr/bin/monero-wallet-cli`, BLAKE3 `2073f1b6…cc669c83`, named by the `program` of the recipe: the package has 14 programs and no `usr/bin/monero`, and the installer records the one whose bytes the policy names ([`choose.rs:17`](../../userland/capsule_linux/src/linux/install/market/choose.rs#L17 "program")). *host-tested* (the policy, from the package the catalogue authenticated)

How to make or restore a wallet, choose a node and keep the seed: [Monero wallet](monero.md).

Not booted yet: install and run wait on a boot, and the package (24.7 MB) is large enough that the memory limit of the install on big packages may stop it until that is fixed.

### What it protects

- **Your address from the node.** The listing starts the wallet with a public remote node and `--untrusted-daemon`, and `--daemon-address host:port` names another. It talks to the node over Nym or Tor, never direct, so the node sees an exit, not this machine. It was *booted* over the Anyone network, which net.anon joined before it moved to Tor: the wallet refreshed from xmr-node.cakewallet.com:18081 (`docs/release-evidence/0.9.3/kvm-guest-gate/`). Over Tor and over Nym it is *design*. The wallet needs no `--proxy`, and Monero refuses one for a clearnet node unless an SSL option such as `--daemon-ssl-allowed-fingerprints` pins it, or the node is a .onion or .i2p address (the same lanes). *booted*
- **Your keys from the network.** The wallet keys and its files stay in its own home; nothing else on the machine reads them. *design*

### What it does not protect

- **What the node learns from your wallet.** A remote node sees which blocks and outputs your wallet asks for and when, and can try to link them to your wallet. Running your own node is the stronger choice, and it is not possible here: the box runs only the wallet, and `monerod` is refused.
- **Nothing it keeps lasts past power off, today.** Its home is kept in memory from run to run until the machine powers off, as every app here is, and not across a reboot. Write down the seed phrase the wallet shows, on paper, and restore from it with `--restore-deterministic-wallet` after each boot. Never type a seed into anything you have not checked. *design*
- **The other programs in its package.** `monerod`, `monero-wallet-rpc` and the blockchain tools have no box of their own and are refused at their installed paths.
- **Name lookups for OpenAlias.** A Monero address written as a name is looked up with DNS TXT records, which are not answered here (see above). Use the full address.
- **The network from the Terminal.** As for Profanity: started from the Terminal it runs without the network today, so it cannot reach a node from there. *booted* for Profanity, the same rule ([`run_net.rs:16`](../../userland/capsule_terminal/src/command/builtin/nox/run_net.rs#L16 "network"))

## Not here yet, and why

| App | What blocks it |
|---|---|
| GnuPG, `pass` | `gpg` runs `gpg-agent` for every secret-key operation, and a release can box only one program (M-09). |
| Feather | A Qt Monero wallet that Alpine v3.20 does not ship; it would come from pinned source. |
| OnionShare | Its job is serving files to others: an inbound service, which a guest is never given. |
| exiftool | A Perl script: the program that runs is the image `perl`, and a box follows a path, not the script (M-10). |
| age, minisign, KeePassXC | Already listed. KeePassXC keeps its encrypted file in its own home, offline (`docs/release-evidence/0.9.3/gui-keepassxc/`). |
