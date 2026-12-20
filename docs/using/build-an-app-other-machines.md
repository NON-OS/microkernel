# Build an app: other machines and release images

How to install a published app on another machine, and what changes on a release image.

## Install it on another machine

A publish quoted by a TPM also writes the sealed listing to
`out/hello.listing`. To install the app on a second development machine,
copy the folder `hello` with its four files under `out/` (`hello`,
`hello.trailer`, `hello.receipt`, `hello.listing`) into the home folder
there, and type:

```
nonos dev import hello
```

The Terminal hands the listing to the market, which keeps it unready
until the key is trusted in the Marketplace window. Enter on it then asks
the Terminal to start it. The Terminal verifies the listing under the key
it names and checks the three files against it
(`userland/nonos_dev_release_check`); a refusal shows as its sentence in
the window, and nothing is enrolled. A release that passes goes to the
kernel strip, which shows the name, the release, the capabilities and the
developer root. Once the person approves there, the Terminal starts the
program in the release form, under the root just enrolled
(`userland/capsule_terminal/src/command/builtin/dev/start_release.rs`).
A folder built on the machine always starts as built there. This path is
proved by host tests; it has not yet been run on two booted machines.

## On a release image

A release image Terminal holds neither the right to tag a program nor the
right to start one. `nonos dev build` builds, keeps nothing and says that
the Terminal holds no LocalSign; `nonos dev run` says that it holds no
ProcessSpawn. Building on a release image waits on a signer for local
builds, which is not there yet. A release keyring holds no developer key,
so `nonos dev publish` says there is none.
