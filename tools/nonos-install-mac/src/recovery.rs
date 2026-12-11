// NONOS Operating System (AGPL-3.0-or-later)
//! The one-page script for the two steps only a person can take, in the
//! The recoveryOS of NONOS install entered as 1TR (hold the power button):
//! lowering that the boot policy of the install and registering the first stage as
//! its custom boot object. The commands are exactly these, from:
//!
//! - bputil(1), macOS 11 and later: `-n` (--permissive-security, "Boot environment
//!   requirements: 1TR", "Pairing requirements: Paired only"), `-c` (--disable-kernel-ctrr,
//!   1TR), `-v` (the volume group UUID), `-d` (display the LocalPolicy).
//! - kmutil(8) `configure-boot`: `-c` the object, `-v` the volume, and either
//!   `--raw` with `--entry-point` and `--lowest-virtual-address`, or for the
//!   Mach-O of M4-class SoCs `--compress` (aurora-silicon/aurora-installer #104).
//! - The second step of the Asahi Linux installer (asahi-installer src/step2/step2.sh,
//!   0259acb9): `bputil -nc -v` and the same raw `kmutil configure-boot`, after
//!   checking `bputil -d` for a Paired, one true recoveryOS.

/// What the script names; every field is checked when written (`script`).
pub struct Target<'a> {
    /// The volume group UUID of the NONOS install, never the default (guard.rs).
    pub group: &'a str,
    /// The NONOS system and data volumes' APFS volume UUIDs. Device names
    /// are not stable between macOS and recoveryOS, so the script names the
    /// volumes by UUID and checks each is in `group`, by name, before it
    /// unlocks, mounts or registers anything.
    pub system: &'a str,
    pub data: &'a str,
    /// The SHA-256 of the object kmutil reads, checked again before it does.
    pub sha256: &'a str,
    /// The directory on the data volume holding boot.bin.
    pub dir: &'a str,
    /// The object is stage1.macho, the Mach-O M4-class SoCs enter (macho.rs).
    pub macho: bool,
}

/// How kmutil takes the raw object, entered 0x800 in at lowest address 0.
pub const RAW: &str = "--raw --entry-point 2048 --lowest-virtual-address 0";

use crate::record::is_uuid;

fn plain(s: &str, extra: &[char]) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
}

/// The script, or None if a field would not be a plain word in it.
pub fn script(t: &Target, made_by: &str) -> Option<String> {
    let ok = !made_by.contains(|c: char| c.is_control())
        && is_uuid(t.group)
        && is_uuid(t.system)
        && is_uuid(t.data)
        && !t.system.eq_ignore_ascii_case(t.data)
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
SYSTEM_UUID="{system}"
DATA_UUID="{data}"
SHA256="{sha}"
LOG=/tmp/nonos-recovery.log
say() {{ echo "nonos: $*"; echo "$(date -u +%FT%TZ) $*" >>"$LOG"; }}
# Whatever happens, the log goes beside boot.bin; and a stop after NONOS's
# policy was lowered says so, and how to finish or undo it.
LOWERED=0
DATA=""
finish() {{
    rc=$?
    if [ "$rc" -ne 0 ] && [ "$LOWERED" = 1 ]; then
        say "NONOS's boot policy is lowered, but no stage was registered. Its policy now:"
        bputil -d -v "$VGID" 2>&1 | tee -a "$LOG"
        say "to finish, in this recoveryOS: sh \"$DATA/{dir}/recovery.sh\""
        say "or restore NONOS to Full Security: bputil -f -v $VGID"
    fi
    [ -n "$DATA" ] && cp "$LOG" "$DATA/{dir}/recovery.log" 2>/dev/null
    exit "$rc"
}}
trap finish EXIT

say "checking this is NONOS's paired one true recoveryOS (bputil -d)"
bputil -d -v "$VGID" >/tmp/nonos-bp.txt
grep -q ': Paired' /tmp/nonos-bp.txt || {{ say "not NONOS's paired recoveryOS: choose NONOS at startup"; exit 1; }}
grep -q 'one true recoveryOS' /tmp/nonos-bp.txt || {{ say "not 1TR: hold the power button from off"; exit 1; }}

# Each volume by UUID, held to NONOS's group and its name before anything
# touches it, and again before kmutil.
field() {{ diskutil info "$1" | sed -n "s/^ *$2: *//p"; }}
ours() {{
    G="$(field "$1" 'APFS Volume Group')"
    N="$(field "$1" 'Volume Name')"
    [ "$G" = "$VGID" ] && [ "$N" = "$2" ] || {{ say "volume $1 is not NONOS's $2 (group '$G', name '$N'): stopping"; exit 1; }}
}}
ours "$SYSTEM_UUID" "NONOS"
ours "$DATA_UUID" "NONOS - Data"

if diskutil info "$DATA_UUID" | grep -q '^ *Locked: *Yes'; then
    say "unlocking the NONOS data volume (FileVault): give its password"
    diskutil apfs unlockVolume "$DATA_UUID"
fi
diskutil mount "$DATA_UUID" >/dev/null 2>&1 || true
diskutil mount "$SYSTEM_UUID" >/dev/null 2>&1 || true
DATA="$(field "$DATA_UUID" 'Mount Point')"
SYSTEM="$(field "$SYSTEM_UUID" 'Mount Point')"
mounted() {{ [ "$(field "$1" 'Mounted')" = "Yes" ] && [ -n "$2" ] && [ -d "$2" ]; }}
mounted "$DATA_UUID" "$DATA" || {{ say "the NONOS data volume is not mounted ('$DATA')"; exit 1; }}
mounted "$SYSTEM_UUID" "$SYSTEM" || {{ say "the NONOS system volume is not mounted ('$SYSTEM'): nothing changed"; exit 1; }}
OBJECT="$DATA/{dir}/{object}"
# The 26.x recoveryOS on the M5 has neither shasum (perl) nor openssl, only sha256sum.
digest() {{
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | cut -d' ' -f1
    elif command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    elif command -v openssl >/dev/null 2>&1; then
        openssl dgst -sha256 "$1" | sed 's/^.*= *//'
    else
        return 1
    fi
}}
GOT="$(digest "$OBJECT")" || {{ say "no SHA-256 tool here (shasum, sha256sum or openssl): nothing changed"; exit 1; }}
[ "$GOT" = "$SHA256" ] || {{ say "{object} is not the one the installer verified ($GOT)"; exit 1; }}
say "{object} $SHA256 as verified"

say "lowering NONOS's boot policy: bputil -nc -v $VGID (macOS credentials)"
bputil -nc -v "$VGID"
LOWERED=1
ours "$SYSTEM_UUID" "NONOS"
[ "$(field "$SYSTEM_UUID" 'Mount Point')" = "$SYSTEM" ] && [ -d "$SYSTEM" ] || {{ say "the NONOS system volume moved from $SYSTEM: stopping before kmutil"; exit 1; }}
say "registering the first stage: kmutil configure-boot -v $SYSTEM"
kmutil configure-boot -c "$OBJECT" {how} -v "$SYSTEM"
say "done: restart, hold the power button, choose NONOS"
"#,
        group = t.group,
        system = t.system,
        data = t.data,
        sha = t.sha256,
        dir = t.dir,
        object = if t.macho { "stage1.macho" } else { "boot.bin" },
        how = if t.macho { "--compress" } else { RAW },
    ))
}
