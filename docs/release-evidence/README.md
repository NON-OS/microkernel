# Release evidence

This directory holds the records of the runs that release pages quote: one directory per run,
each with a README that says what was booted, how, and what it showed, and the screenshots it
kept. A record here is evidence for the page that cites it; it does not by itself pass a gate
row ([gates](../release/0.9.4-gates.md)).

## What it holds

| Directory | What it holds |
|---|---|
| [0.9.3/](0.9.3/README.md) | 62 records, one per run behind the [0.9.3 notes](../release/0.9.3.md), indexed in its README: development boots under QEMU, gate boots, wired drivers on QEMU and RTL8821CE Wi-Fi, Linux windows (`gui-*`), the Terminal (`terminal-00` to `terminal-14`), the IOMMU lanes, lock runs, kernel update, and KVM runs of the Linux box and the wallet; 109 screenshots |
| [0.9.4/city-design-shots/](0.9.4/city-design-shots/index.md) | the City on a development image of the `city` profile under QEMU TCG: eight screens, each at 1920x1080 and 3840x2160, 16 screenshots named by the first twelve hex digits of the image sha256, with the boot command and the frame figures of those runs |

Unless a record says otherwise, a 0.9.3 boot is a development image (throwaway keys, path-only
attestation) under QEMU TCG, not a sealed release image and not real hardware
([0.9.3 index](0.9.3/README.md)). The 0.9.4 shots are screendumps of QEMU over its QMP socket,
none drawn on the host, and their frame figures are not the frame-rate gate
([index](0.9.4/city-design-shots/index.md)).

## Limits

- 0.9.4 has one record so far. The gate runs its rows need (commit, image sha256, log) are
  quoted on the gate pages, not filed here ([gates](../release/0.9.4-gates.md)).
- The 0.9.4 shots are from a development image under TCG; the City is a development capsule that
  no release image carries ([the-city.md](../release/0.9.4-what-is-new/the-city.md)).
- 0.9.2 and 0.9.3.5 have no directory here.

## Check it yourself

```
grep -c '^- \[' docs/release-evidence/0.9.3/README.md
find docs/release-evidence/0.9.3 -name '*.png' | wc -l
ls docs/release-evidence/0.9.4/city-design-shots
```

All release pages: [docs/release/](../release/README.md).
