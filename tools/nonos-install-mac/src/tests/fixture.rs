// NONOS Operating System (AGPL-3.0-or-later)
//! the -plist output of diskutil, built in its shape (Containers, Volumes, Roles;
//! diskutil info DeviceIdentifier, VolumeName, APFSContainerReference,
//! APFSVolumeGroupID, MountPoint), and a Mac that answers from it and
//! records every command run.

use crate::mac::{Mac, Ran};
use plist::{Dictionary, Value};

pub const DEFAULT_GROUP: &str = "5A6F2D2B-1C3E-4F50-8A9B-0C1D2E3F4A5B";
pub const NONOS_GROUP: &str = "9E8D7C6B-5A49-4837-8261-504F3E2D1C0B";

/// (device, name, roles, group, mounted at)
pub type Vol = (
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<&'static str>,
    Option<&'static str>,
);

pub const MACOS: [Vol; 5] = [
    (
        "disk3s1",
        "Macintosh HD - Data",
        &["Data"],
        Some(DEFAULT_GROUP),
        Some("/System/Volumes/Data"),
    ),
    ("disk3s3", "Macintosh HD", &["System"], Some(DEFAULT_GROUP), Some("/")),
    ("disk3s2", "Preboot", &["Preboot"], None, None),
    ("disk3s4", "Recovery", &["Recovery"], None, None),
    ("disk3s6", "VM", &["VM"], None, None),
];

/// A stable fake volume UUID for a device, in diskutil 8-4-4-4-12 form.
pub fn uuid_of(dev: &str) -> String {
    let (disk, slice) = dev.trim_start_matches("disk").split_once('s').unwrap_or((dev, "0"));
    let (d, n): (u64, u64) = (disk.parse().unwrap_or(0), slice.parse().unwrap_or(0));
    format!("00000000-0000-4000-8{d:03}-{n:012}")
}

/// The container the device of a fixture volume sits in: disk3s7 in disk3.
pub fn container_of(dev: &str) -> String {
    let rest = dev.trim_start_matches("disk");
    format!("disk{}", rest.split('s').next().unwrap_or(rest))
}

pub fn xml(v: Value) -> Vec<u8> {
    let mut out = Vec::new();
    v.to_writer_xml(&mut out).unwrap();
    out
}

pub fn apfs_list(vols: &[Vol], free: u64) -> Vec<u8> {
    let mut refs: Vec<String> = Vec::new();
    for r in vols.iter().map(|v| container_of(v.0)) {
        if !refs.contains(&r) {
            refs.push(r);
        }
    }
    let containers = refs.iter().map(|r| container(r, vols, free));
    let mut top = Dictionary::new();
    top.insert("Containers".into(), Value::Array(containers.collect()));
    xml(Value::Dictionary(top))
}

fn container(reference: &str, vols: &[Vol], free: u64) -> Value {
    let ours = vols.iter().filter(|v| container_of(v.0) == reference);
    let volumes = ours.map(|&(dev, name, roles, _, _)| {
        let mut d = Dictionary::new();
        d.insert("DeviceIdentifier".into(), dev.into());
        d.insert("Name".into(), name.into());
        d.insert("APFSVolumeUUID".into(), uuid_of(dev).into());
        d.insert("Roles".into(), Value::Array(roles.iter().map(|&r| r.into()).collect()));
        d.insert("FileVault".into(), true.into());
        d.insert("Locked".into(), false.into());
        Value::Dictionary(d)
    });
    let mut c = Dictionary::new();
    c.insert("ContainerReference".into(), reference.into());
    c.insert("APFSContainerUUID".into(), format!("CONTAINER-{reference}").into());
    c.insert("CapacityCeiling".into(), 994_662_584_320u64.into());
    c.insert("CapacityFree".into(), free.into());
    c.insert("Volumes".into(), Value::Array(volumes.collect()));
    Value::Dictionary(c)
}

pub fn info_of(v: &Vol) -> Vec<u8> {
    let mut d = Dictionary::new();
    d.insert("DeviceIdentifier".into(), v.0.into());
    d.insert("VolumeName".into(), v.1.into());
    d.insert("APFSContainerReference".into(), container_of(v.0).into());
    d.insert("VolumeUUID".into(), uuid_of(v.0).into());
    if let Some(g) = v.3 {
        d.insert("APFSVolumeGroupID".into(), g.into());
    }
    d.insert("FileVault".into(), true.into());
    d.insert("MountPoint".into(), v.4.unwrap_or("").into());
    xml(Value::Dictionary(d))
}

/// A Mac whose storage is `vols`, with `free` bytes free and a Time Machine
/// backup when `backup`; `unlock_mounts` is where the data volume mounts
/// once unlocked.
pub struct Recorded {
    pub vols: Vec<Vol>,
    pub free: u64,
    pub backup: bool,
    pub ran: Vec<String>,
    pub written: Vec<(String, Vec<u8>, bool)>,
    pub unlock_mounts: Option<&'static str>,
    pub files: std::collections::HashMap<String, Vec<u8>>,
    /// addVolume also renames the data volume of macOS: a Mac that changed
    /// the group of macOS under the installer.
    pub tamper: bool,
    /// Every write fails, as on a full or read-only disk.
    pub fail_writes: bool,
    /// addVolume exits non-zero: having made the volume (Some(true)) or
    /// not (Some(false)).
    pub add_fails: Option<bool>,
    /// Unlocking brings up another volume under the device of the data volume.
    pub unlock_swaps: bool,
    pub logged: Vec<String>,
}

impl Recorded {
    pub fn new(vols: &[Vol], free: u64, backup: bool) -> Self {
        Recorded {
            vols: vols.to_vec(),
            free,
            backup,
            ran: Vec::new(),
            written: Vec::new(),
            unlock_mounts: None,
            files: Default::default(),
            tamper: false,
            fail_writes: false,
            add_fails: None,
            unlock_swaps: false,
            logged: Vec::new(),
        }
    }
}

impl Mac for Recorded {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        self.ran.push(format!("{prog} {}", args.join(" ")));
        let out = match (prog, args) {
            // macOS 11 and later: the root is the System volume sealed
            // snapshot, here with no group of its own.
            ("diskutil", ["info", "-plist", "/"]) => {
                Some(info_of(&("disk3s3s1", "Macintosh HD", &[], None, Some("/"))))
            }
            ("diskutil", ["info", "-plist", dev]) => {
                self.vols.iter().find(|v| v.0 == *dev).map(info_of)
            }
            ("diskutil", ["apfs", "list", "-plist"]) => Some(apfs_list(&self.vols, self.free)),
            ("diskutil", ["apfs", "addVolume", "disk3", "APFS", "NONOS"])
                if self.add_fails.is_some() =>
            {
                if self.add_fails == Some(true) {
                    self.vols.push(("disk3s7", "NONOS", &[], None, Some("/Volumes/NONOS")));
                }
                None
            }
            ("diskutil", ["apfs", "addVolume", "disk3", "APFS", "NONOS"]) => {
                self.vols.push(("disk3s7", "NONOS", &[], None, Some("/Volumes/NONOS")));
                if self.tamper {
                    self.vols[0].1 = "Macintosh HD - Data 1";
                }
                Some(Vec::new())
            }
            ("diskutil", ["apfs", "deleteVolumeGroup", g]) => {
                self.vols.retain(|v| v.3 != Some(*g));
                Some(Vec::new())
            }
            ("diskutil", ["apfs", "deleteVolume", dev]) => {
                self.vols.retain(|v| v.0 != *dev && uuid_of(v.0) != *dev);
                Some(Vec::new())
            }
            ("tmutil", ["latestbackup"]) if self.backup => {
                Some(b"/Volumes/TM/2026-12-04-120000\n".to_vec())
            }
            ("mkdir", _) | ("diskutil", ["mount", _]) => Some(Vec::new()),
            _ => None,
        };
        Ran { ok: out.is_some(), out: out.unwrap_or_default() }
    }

    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        self.ran.push(format!("{prog} {} (asks)", args.join(" ")));
        let mount = self.unlock_mounts;
        let swap = self.unlock_swaps;
        if let Some(v) = self.vols.iter_mut().find(|v| Some(&v.0) == args.last()) {
            v.4 = mount;
            if swap {
                (v.1, v.3) = ("Untitled", None);
            }
        }
        mount.is_some()
    }

    fn log(&mut self, line: &str) {
        self.logged.push(line.to_owned());
    }

    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        if self.fail_writes {
            return false;
        }
        self.written.push((path.to_owned(), bytes.to_vec(), exec));
        self.files.insert(path.to_owned(), bytes.to_vec());
        true
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }
}
