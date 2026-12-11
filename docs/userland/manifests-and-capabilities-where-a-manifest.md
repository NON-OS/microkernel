# Manifests and capabilities: Where a manifest comes from

Part of [Manifests and capabilities](manifests-and-capabilities.md).

## Where a manifest comes from

Nobody writes a manifest by hand. Each capsule directory holds a `Capsule.mk`
that sets `CAPSULE_*` variables and includes `nonos-mk/capsule.mk`, and the
signing step encodes those values. The template refuses to load when a required
variable is missing ([`nonos-mk/capsule.mk:43-69`](../../nonos-mk/capsule.mk#L43-L69 "CAPSULE_NAMESPACE"), `CAPSULE_NAMESPACE`).

| Variable | Required | Meaning | Default |
|---|---|---|---|
| `CAPSULE_SLUG` | yes | the name make targets use | |
| `CAPSULE_BIN_NAME` | yes | the ELF name, and the prefix of every artifact and key file | |
| `CAPSULE_DIR` | yes | the crate directory | |
| `CAPSULE_HANDLE`, `CAPSULE_DOMAIN` | yes | hashed into the [publisher](../overview/glossary-peer-list.md#publisher) NONOS ID | |
| `CAPSULE_RECOVERY` | no | a recovery string hashed into the NONOS ID with them | empty |
| `CAPSULE_NAMESPACE` | yes | reverse-domain name; the certificate is issued for it | |
| `CAPSULE_SERVICE_ENDPOINT` | yes | `service:<port>:<name>` | |
| `CAPSULE_REPLY_ENDPOINT` | yes | `reply:<port>:<inbox name>` | |
| `CAPSULE_REQUIRED_CAPS` | yes | capabilities the capsule cannot run without | |
| `CAPSULE_OPTIONAL_CAPS` | no | capabilities a spawn site may add | `0x0` |
| `CAPSULE_CAPS_CEILING` | no | the ceiling of the certificate | required and optional bits together |
| `CAPSULE_INSTANCE_ENDPOINTS` | no | extra [endpoint](../overview/glossary-dma-pool.md#endpoint) pairs for on-demand instances, such as a second Terminal window | none |
| `CAPSULE_TARGET` | no | target triple | `x86_64-nonos-user` |
| `CAPSULE_VERSION` | no | `major.minor.patch` | `0.1.0` |
| `CAPSULE_BUILD_STD` | no | the `-Zbuild-std` crates | `core,alloc` |
| `CAPSULE_PREBUILT_BIN` | no | copy this ELF instead of running cargo | none |
| `CAPSULE_DEV_ONLY` | no | sign and enroll only in a [development image](../overview/glossary-claim-epoch.md#development-image) | unset |
| `CAPSULE_KERNEL_MIRROR` | no | the kernel directory that embeds and spawns it | none |
| `CAPSULE_FEATURE` | no | the kernel feature that embeds it; an image ships the capsules whose feature its profile turns on | `nonos-capsule-<slug>` |

The defaults are set in one place: the optional capabilities at
[`nonos-mk/capsule.mk:69`](../../nonos-mk/capsule.mk#L69 "CAPSULE_OPTIONAL_CAPS") (`CAPSULE_OPTIONAL_CAPS`), the ceiling at
[`nonos-mk/capsule.mk:74`](../../nonos-mk/capsule.mk#L74 "CAPSULE_CAPS_CEILING") (`CAPSULE_CAPS_CEILING`), the target, version and
serial at [`nonos-mk/capsule.mk:77-79`](../../nonos-mk/capsule.mk#L77-L79 "CAPSULE_TARGET") (`CAPSULE_TARGET`), and the feature at
[`nonos-mk/capsule.mk:96`](../../nonos-mk/capsule.mk#L96 "CAPSULE_FEATURE") (`CAPSULE_FEATURE`). The image build picks capsules by
that feature ([`tools/nix/image.nix:64-67`](../../tools/nix/image.nix#L64-L67 "shipped"), `shipped`). A few rarer inputs, such
as `CAPSULE_CARGO_FEATURES`, `CAPSULE_ID_CERT_SERIAL` and
`CAPSULE_KEY_PUB_PREFIX`, are listed in the reset block at the end of the
template ([`nonos-mk/capsule.mk:376-403`](../../nonos-mk/capsule.mk#L376-L403 "CAPSULE_SLUG"), `CAPSULE_SLUG`).
