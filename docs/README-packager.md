# NØNOS documentation: a packager

The path for a person who puts a Linux program in the Marketplace. A listed
program installs only from packages that match its signed index
([`userland/capsule_linux/src/linux/install/deb/fetch.rs:34`](../userland/capsule_linux/src/linux/install/deb/fetch.rs#L34 "signed index")), and runs in
the box its listing names. An internet socket or `execve` the box does not grant is
refused with EACCES ([`userland/capsule_linux/src/linux/net/socket.rs:38`](../userland/capsule_linux/src/linux/net/socket.rs#L38 "refuse"),
[`userland/capsule_linux/src/linux/call/spawn/exec.rs:41`](../userland/capsule_linux/src/linux/call/spawn/exec.rs#L41 "refuse")), and a stream to a
destination the box does not list with ENETUNREACH
([`userland/capsule_linux/src/linux/net/connect/out.rs:52`](../userland/capsule_linux/src/linux/net/connect/out.rs#L52 "ENETUNREACH")).

1. [The Marketplace](using/marketplace.md), as the user sees it, and
   [a program in a box](using/linux-box.md).
2. [The Marketplace catalogue](userland/marketplace-catalogue.md) and
   [how it is authenticated](userland/marketplace-catalogue-authentication.md).
3. [App images](market/app-images.md) and
   [logos and licences](market/logos-licences.md).
4. [The Linux personality](userland/linux-personality.md): what a Linux
   program is served and what it is refused.
5. [Reproducible builds](build/reproducible-builds.md) and [the SBOM](build/sbom.md).
