# Build an app: other machines and release images

How to install a published app on another machine, and what changes on a release image.

## Install it on another machine

A publish quoted by a TPM also writes the sealed listing to
`out/hello.listing` ([`publish_quote.rs:60`](../../userland/capsule_terminal/src/command/builtin/dev/publish_quote.rs#L60 "listing")). To install the app on a second development machine,
copy the folder `hello` with its four files under `out/` (`hello`,
`hello.trailer`, `hello.receipt`, `hello.listing`) into the home folder
there, and type:

```
nonos dev import hello
```

The Terminal hands the listing to the market, which keeps it unready
until the key is trusted in the Marketplace window ([`import.rs:21`](../../userland/capsule_terminal/src/command/builtin/dev/import.rs#L21 "unready")). Enter on it then asks
the Terminal to start it. The Terminal verifies the listing under the key
it names and checks the three files against it
([`userland/nonos_dev_release_check/src/lib.rs:16`](../../userland/nonos_dev_release_check/src/lib.rs#L16 "What")); a refusal shows as its sentence in
the window, and nothing is enrolled. A release that passes goes to the
kernel strip, which shows the name, the release, the capabilities and the
developer root. Once the person approves there, the Terminal starts the
program in the release form, under the root just enrolled
([`userland/capsule_terminal/src/command/builtin/dev/start_release.rs:38`](../../userland/capsule_terminal/src/command/builtin/dev/start_release.rs#L38 "start")).
A folder built on the machine always starts as built there ([`imported.rs:60`](../../userland/capsule_terminal/src/command/builtin/dev/imported.rs#L60 "built")). This path is
proved by host tests; it has not yet been run on two booted machines ([`0003-publish-time-quote-plan-changes.md:9`](../../adr/0003-publish-time-quote-plan-changes.md#L9 "booted")).

## On a release image

A release image Terminal holds neither the right to tag a program nor the
right to start one. `nonos dev build` builds, keeps nothing and says that
the Terminal holds no LocalSign ([`built.rs:22`](../../userland/capsule_terminal/src/command/builtin/dev/built.rs#L22 "LocalSign")); `nonos dev run` says that it holds no
ProcessSpawn ([`start.rs:21`](../../userland/capsule_terminal/src/command/builtin/dev/start.rs#L21 "ProcessSpawn")). Building on a release image waits on a signer for local
builds, which is not there yet ([`Capsule.mk:32`](../../userland/capsule_terminal/Capsule.mk#L32 "signer")). A release keyring holds no developer key ([`userland/capsule_keyring/src/main.rs:24`](../../userland/capsule_keyring/src/main.rs#L24 "feature")),
so `nonos dev publish` says there is none ([`publish.rs:83`](../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L83 "developer")).
