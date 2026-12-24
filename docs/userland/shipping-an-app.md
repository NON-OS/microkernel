# Shipping an app

Take an app crate into a signed image and into the table of apps the shell opens, step by step on the files of `capsule_hello`.

[Writing an app](writing-an-app.md) covers the program itself and its tests. Every path here is the copy in hello; a new app adds the same pieces under its own name.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    A[Capsule.mk] --> B[mk/20-build.mk]
    B --> C[capsules.json]
    C --> D[seal]
    D --> E[kernel mirror]
    F[Cargo feature] --> E
    E --> G[spawn plan]
    G --> H[LAUNCHER_APPS]
```

The `Capsule.mk` declares the app. [`capsule_hello/Capsule.mk:6`](../../userland/capsule_hello/Capsule.mk#L6 "CAPSULE_FEATURE") An include line in `mk/20-build.mk` makes the build see it [`mk/20-build.mk:755`](../../mk/20-build.mk#L755 "capsule_hello"), and `tools/nix/capsules.json` lists it for the flake and the [seal](../overview/glossary-rollback-index.md#seal). [`nix/capsules.json:1404`](../../tools/nix/capsules.json#L1404 "capsule_hello") The seal signs and enrolls it, and the [kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) embeds what the seal wrote when the Cargo feature is on. [`capsule_hello/embed.rs:26`](../../src/userspace/capsule_hello/embed.rs#L26 "HELLO_NONOS_ID_CERT_BYTES") [`Cargo.toml:280`](../../Cargo.toml#L280 "nonos-capsule-hello") The spawn plan starts it at boot [`spawn_plan/apps.rs:79`](../../src/userspace/init/spawn_plan/apps.rs#L79 "spawn_hello"), and a `LAUNCHER_APPS` row gives an app a tile that opens its window; hello has none until one is added. [`apps/table.rs:23`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23 "LAUNCHER_APPS")

## Parts

- [Steps 1 to 4: the Capsule.mk, the include line, the Cargo feature and the kernel mirror](shipping-an-app-declare.md)
- [Steps 5 to 9: the spawn plan, the launcher row, signing, a development image and the checks](shipping-an-app-launch.md)

## See also

- [Writing an app](writing-an-app.md)
- [Manifests and capabilities](manifests-and-capabilities.md)
- [Signing and publisher keys](signing-and-publisher-keys.md)
- [Writing a driver](../drivers/writing-a-driver.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [The desktop](../using/desktop.md)
- [Profiles](../build/profiles.md)
- [Make targets](../build/make-targets.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
