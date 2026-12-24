# Build an app: publish it

How to publish an app you built so that other machines can find it.

## Publish it

```
nonos dev publish hello a first app
```

This lists the program `nonos dev build` made in the Agora, under
Community, as built on this machine ([`publish.rs:69`](../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L69 "publisher_name")). The words after the name are its
description ([`publish.rs:70`](../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L70 "description")). The Terminal answers:

```
nonos dev publish: approve on the screen strip: Publish hello to the Agora (Ctrl+C stops)
```

The consent strip, which the kernel draws and no app can, then shows the
app, its release and the first bytes of its digest, with a code to type
back. Nothing is signed before that code is typed: the
keyring of this machine holds the developer key, asks the kernel to show the
strip, and signs only the listing it kept for that ask, once the kernel
answers that the person approved exactly that digest
([`userland/capsule_keyring/src/devkey/flow.rs:43`](../../userland/capsule_keyring/src/devkey/flow.rs#L43 "ask")). The kernel writes one
audit record for every answer ([`record.rs:17`](../../src/security/workbench/ask/record.rs#L17 "record")). Approved, the Terminal prints:

```
published community.hello under Community, key 1a2b3c4d5e6f7a8b...; approve the key in the Marketplace window to install it
```

If the market could not write the listing to the disk, the line ends with
`listed for this boot only`: the listing is gone after a restart, so
publish it again then ([`publish_said.rs:32`](../../userland/capsule_terminal/src/command/builtin/dev/publish_said.rs#L32 "said")).

The key shown is the first bytes of the BLAKE3-256 digest of the developer
public key, the same id the Marketplace window shows ([`derive.rs:60`](../../userland/capsule_keyring/src/devkey/derive.rs#L60 "key_id")). A decline, an ask
left unanswered for a minute, or Ctrl+C ends with the line that nothing of
`hello` was signed ([`userland/capsule_terminal/src/command/builtin/dev/publish_job.rs:66`](../../userland/capsule_terminal/src/command/builtin/dev/publish_job.rs#L66 "nothing")).

What the listing carries is in [`userland/nonos_dev_listing/src/lib.rs:16`](../../userland/nonos_dev_listing/src/lib.rs#L16 "Agora"): the digests of
the program and the manifest, the capabilities in the words of the
manifest, the recipe digest of the build, the digest of its start tag, and
the proof another machine checks: `nonos dev build` writes
`out/hello.trailer` and `out/hello.root` ([`userland/nonos_dev_root/src/lib.rs:16`](../../userland/nonos_dev_root/src/lib.rs#L16 "developer")), a v5
trailer that folds to a developer root for this program with exactly the
capabilities it needs and for nothing else, and the listing names that root
and the digest of the trailer. The build also writes `out/hello.receipt`,
the receipt of the build ([`abi/receipt_chain.md:1`](../../abi/receipt_chain.md#L1 "NRC"), [`receipt.rs:17`](../../userland/nonos_dev/src/receipt.rs#L17 "receipt")), and the listing names its digest as the fourth proof anchor.
It holds what a build knows: no sealed tests, the tree hash of the sources,
the digest of the program, the recipe, no proof sources, a kind 4 admission
with the digest of the trailer, and no quote, since a build quotes no
machine. A receipt check ([`userland/nonos_receipt_check/src/lib.rs:16`](../../userland/nonos_receipt_check/src/lib.rs#L16 "checker")) passes its first
six steps and refuses the quote step by name, so nothing is shown as quoted.
`nonos dev publish` refuses a build without a receipt ([`publish.rs:65`](../../userland/nonos_dev_release_check/src/publish.rs#L65 "built_receipt")), and a program
changed since its build: the listing names the digest of `out/hello`, so
publish first checks that the trailer folds to the developer root for
exactly that file, as an importing machine does, and asks nothing when it
does not (`nonos dev publish: hello/out/hello is not the program its
trailer proves; build it again`) ([`publish.rs:69`](../../userland/nonos_dev_release_check/src/publish.rs#L69 "trailer")).

On a development image with a TPM, `nonos dev publish` first has the
keyring ask the kernel to quote that receipt (ADR 0003,
[`adr/0003-publish-time-quote.md:1`](../../adr/0003-publish-time-quote.md#L1 "ADR")). The kernel quotes only a program it
started in this boot with exactly the capabilities of its tag, so run
`nonos dev run hello` first ([`publish_quote.rs:73`](../../userland/capsule_terminal/src/command/builtin/dev/publish_quote.rs#L73 "boot")). The quote goes in as link 7, and the listing
names the digest of the quoted receipt as its fourth anchor. The strip
then ends its line with ", with a TPM quote: its clock links its apps.", ([`describe.rs:42`](../../src/security/workbench/ask/describe.rs#L42 "QUOTED"))
since the TPM clock in the quote links the apps published from this
machine while it stays on. Once the person approves, the Terminal writes
the quoted receipt to `out/hello.receipt`, then lists
([`userland/capsule_terminal/src/command/builtin/dev/publish_quote.rs:50`](../../userland/capsule_terminal/src/command/builtin/dev/publish_quote.rs#L50 "ask")).
Publishing the same build again, with a new description say, needs no new
build: publish reads that file with link 7 emptied, which gives back the
receipt of the build byte for byte, and has it quoted afresh ([`receipt.rs:55`](../../userland/nonos_dev/src/receipt.rs#L55 "built_receipt")). A
receipt check shows step 7 as "quoted at publish, key not certified" ([`report.rs:57`](../../userland/nonos_receipt_check/src/report.rs#L57 "QuotedAtPublish")): no
certificate names the key, so it is the word of the publisher, held to the
receipt. The developer key is derived from the machine key, which a TPM
holds, so a machine with no TPM has no developer key and lists nothing ([`publish.rs:74`](../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L74 "ENODEV")). The
Terminal says:

```
nonos dev publish: no TPM here; the developer key is bound to a TPM, so nothing is listed
```

The Marketplace window does not install the
listing until the key is trusted there. Starting an installed local app
from the window goes through the Terminal ([`userland/nonos_terminal_start/src/lib.rs:16`](../../userland/nonos_terminal_start/src/lib.rs#L16 "Marketplace")),
so the kernel checks the start tag as it does for `nonos dev run`.
