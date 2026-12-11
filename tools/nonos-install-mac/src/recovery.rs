// NONOS Operating System (AGPL-3.0-or-later)
//! The one-page script for the two steps only a person can take, in the
//! The recoveryOS of NONOS install entered as 1TR (hold the power button):
//! lowering that the boot policy of the install and registering the first stage as
//! its custom boot object. The commands are exactly these, from:
//!
//! - bputil(1), macOS 11 and later: `-n` (--permissive-security, "Boot
//!   environment requirements: 1TR", "Pairing requirements: Paired only"),
//!   `-c` (--disable-kernel-ctrr, 1TR), `-v` (the volume group UUID), `-d`
//!   (display the LocalPolicy).
//! - kmutil(8) `configure-boot`, a recovery command: `-c` the custom boot
//!   object, `--raw` with `--entry-point` and `--lowest-virtual-address`,
//!   `-v` the volume.
//! - The second step of the Asahi Linux installer, which runs `bputil -nc -v`
//!   and the same `kmutil configure-boot` on the same raw object layout,
//!   and first checks `bputil -d` for a Paired, one true recoveryOS
//!   (AsahiLinux/asahi-installer, src/step2/step2.sh, commit 0259acb9).
//!
//! The stage is entered 0x800 in at lowest address 0 (nonos-apple-stage1).

/// What the script names; every field is checked when written (`script`).
pub struct Target<'a> {
    /// The volume group UUID of the NONOS install, never the default (guard.rs).
    pub group: &'a str,
    /// The NONOS system and data volumes' device identifiers.
    pub system: &'a str,
    pub data: &'a str,
    /// The SHA-256 of the first stage, checked again before kmutil reads it.
    pub sha256: &'a str,
    /// The directory on the data volume holding boot.bin.
    pub dir: &'a str,
}

/// The raw object entry and lowest address (kmutil configure-boot).
pub const ENTRY_POINT: u32 = 2048;
pub const LOWEST_ADDRESS: u32 = 0;

fn plain(s: &str, extra: &[char]) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
}

/// The script, or None if a field would not be a plain word in it.
pub fn script(t: &Target, made_by: &str) -> Option<String> {
    let ok = !made_by.contains(|c: char| c.is_control())
        && plain(t.group, &['-'])
        && t.group.len() == 36
        && plain(t.system, &[])
        && plain(t.data, &[])
        && t.sha256.len() == 64
        && plain(t.sha256, &[])
        && plain(t.dir, &['-', '_']);
    if !ok {
        return None;
    }
    Some(format!(
        r#"#!/bin/sh
# NONOS: the recoveryOS step, written by {made_by}.
# Run it in the NONOS install's recoveryOS, entered as 1TR: shut down, hold
# the power button until the startup options appear, choose NONOS, then
# Options, Utilities, Terminal. It changes only the NONOS install's policy.
set -eu
VGID="{group}"
SYSTEM_DEV="{system}"
DATA_DEV="{data}"
SHA256="{sha}"
LOG=/tmp/nonos-recovery.log
say() {{ echo "nonos: $*"; echo "$(date -u +%FT%TZ) $*" >>"$LOG"; }}

say "checking this is NONOS's paired one true recoveryOS (bputil -d)"
bputil -d -v "$VGID" >/tmp/nonos-bp.txt
grep -q ': Paired' /tmp/nonos-bp.txt || {{ say "not NONOS's paired recoveryOS: choose NONOS at startup"; exit 1; }}
grep -q 'one true recoveryOS' /tmp/nonos-bp.txt || {{ say "not 1TR: hold the power button from off"; exit 1; }}

if diskutil info "$DATA_DEV" | grep -q 'Locked: *Yes'; then
    say "unlocking the NONOS data volume (FileVault): give its password"
    diskutil apfs unlockVolume "$DATA_DEV"
fi
diskutil mount "$DATA_DEV" >/dev/null 2>&1 || true
diskutil mount "$SYSTEM_DEV" >/dev/null 2>&1 || true
point() {{ diskutil info "$1" | sed -n 's/^ *Mount Point: *//p'; }}
DATA="$(point "$DATA_DEV")"
SYSTEM="$(point "$SYSTEM_DEV")"
[ -n "$DATA" ] && [ -n "$SYSTEM" ] || {{ say "the NONOS volumes did not mount"; exit 1; }}
OBJECT="$DATA/{dir}/boot.bin"
GOT="$(shasum -a 256 "$OBJECT" | cut -d' ' -f1)"
[ "$GOT" = "$SHA256" ] || {{ say "boot.bin is not the one the installer verified ($GOT)"; exit 1; }}
say "boot.bin $SHA256 as verified"

say "lowering NONOS's boot policy: bputil -nc -v $VGID (macOS credentials)"
bputil -nc -v "$VGID"
say "registering the first stage: kmutil configure-boot"
kmutil configure-boot -c "$OBJECT" --raw --entry-point {entry} --lowest-virtual-address {low} -v "$SYSTEM"
cp "$LOG" "$DATA/{dir}/recovery.log" 2>/dev/null || true
say "done: restart, hold the power button, choose NONOS"
"#,
        group = t.group,
        system = t.system,
        data = t.data,
        sha = t.sha256,
        dir = t.dir,
        entry = ENTRY_POINT,
        low = LOWEST_ADDRESS,
    ))
}
