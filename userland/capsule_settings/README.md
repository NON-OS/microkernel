# capsule_settings

## Role

`capsule_settings` is the Settings window of the desktop (`app.settings`), the
editor for the `policy` store. It is an app on `nonos_app_skeleton`, 760 by
520, with eleven sections: General, Network, Wifi, Bluetooth, Security,
Appearance, Accessibility, Privacy, Sound, Updates and Developer
(`src/settings/section.rs`).
The page is
[System apps and services](../../docs/using/apps.md).

```text
settings app
    |
    | get / set by Field id
    v
policy (service:4108)  -- kernel-mirrored fields --> MkAdminPolicyPush
    |
    `-- desktop_shell: "settings applied" notice
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle and the failure model](docs/lifecycle.md)
- [Operating rules and verification](docs/release.md)
