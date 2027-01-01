// NONOS Operating System (AGPL-3.0-or-later)
//! the -plist output of diskutil, built in its shape (Containers, Volumes, Roles;
//! diskutil info DeviceIdentifier, VolumeName, APFSContainerReference,
//! APFSVolumeGroupID, MountPoint), and a Mac that answers from it and
//! records every command run.

use crate::disks::{whole, Partition};
use crate::mac::{Mac, Ran};
use plist::{Dictionary, Value};

pub const DEFAULT_GROUP: &str = "5A6F2D2B-1C3E-4F50-8A9B-0C1D2E3F4A5B";
pub const NONOS_GROUP: &str = "9E8D7C6B-5A49-4837-8261-504F3E2D1C0B";

/// What stands in the commands run after the step that failed.
pub const FAILED: &str = "(that failed)";

/// (device, name, roles, group, mounted at)
pub type Vol = (
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<&'static str>,
    Option<&'static str>,
);

/// the container of macOS as the M5 of the owner lays it out (fixtures/m5): the
/// System volume at s1, its Data at s5, Recovery at s3.
pub const MACOS: [Vol; 6] = [
    ("disk3s1", "Macintosh HD", &["System"], Some(DEFAULT_GROUP), Some("/")),
    ("disk3s2", "Preboot", &["Preboot"], None, None),
    ("disk3s3", "Recovery", &["Recovery"], None, None),
    ("disk3s4", "Update", &["Update"], None, None),
    ("disk3s5", "Data", &["Data"], Some(DEFAULT_GROUP), Some("/System/Volumes/Data")),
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

/// `store` is macOS container physical store and its size, which the
/// the ceiling of the container is, as on the recorded M5.
pub fn apfs_list(vols: &[Vol], free: u64, store: Option<(&str, u64)>) -> Vec<u8> {
    let mut refs: Vec<String> = Vec::new();
    for r in vols.iter().map(|v| container_of(v.0)) {
        if !refs.contains(&r) {
            refs.push(r);
        }
    }
    let containers = refs.iter().map(|r| container(r, vols, free, store.filter(|_| r == "disk3")));
    let mut top = Dictionary::new();
    top.insert("Containers".into(), Value::Array(containers.collect()));
    xml(Value::Dictionary(top))
}

fn container(reference: &str, vols: &[Vol], free: u64, store: Option<(&str, u64)>) -> Value {
    let ours = vols.iter().filter(|v| container_of(v.0) == reference);
    let volumes = ours.map(|&(dev, name, roles, _, _)| {
        let mut d = Dictionary::new();
        d.insert("DeviceIdentifier".into(), dev.into());
        d.insert("Name".into(), name.into());
        d.insert("APFSVolumeUUID".into(), uuid_of(dev).into());
        d.insert("Roles".into(), Value::Array(roles.iter().map(|&r| r.into()).collect()));
        d.insert("FileVault".into(), true.into());
        d.insert("Locked".into(), false.into());
        d.insert("CryptoMigrationOn".into(), false.into());
        Value::Dictionary(d)
    });
    let mut c = Dictionary::new();
    c.insert("ContainerReference".into(), reference.into());
    c.insert("APFSContainerUUID".into(), format!("CONTAINER-{reference}").into());
    let ceiling = store.map_or(994_610_155_520, |s| s.1);
    c.insert("CapacityCeiling".into(), ceiling.into());
    c.insert("CapacityFree".into(), free.into());
    c.insert("Volumes".into(), Value::Array(volumes.collect()));
    if let Some((s, size)) = store {
        c.insert("DesignatedPhysicalStore".into(), s.into());
        let mut one = Dictionary::new();
        one.insert("DeviceIdentifier".into(), s.into());
        one.insert("Size".into(), size.into());
        c.insert("PhysicalStores".into(), Value::Array(vec![Value::Dictionary(one)]));
    }
    Value::Dictionary(c)
}

/// `diskutil list -plist` for `parts`, each under its whole disk.
pub fn disk_list(parts: &[Partition]) -> Vec<u8> {
    let mut wholes: Vec<&str> = Vec::new();
    for p in parts {
        if !wholes.contains(&whole(&p.device)) {
            wholes.push(whole(&p.device));
        }
    }
    let disks = wholes.iter().map(|w| {
        let ps = parts.iter().filter(|p| whole(&p.device) == *w).map(|p| {
            let mut d = Dictionary::new();
            d.insert("DeviceIdentifier".into(), p.device.as_str().into());
            d.insert("Size".into(), p.size.into());
            d.insert("Content".into(), p.content.as_str().into());
            d.insert("DiskUUID".into(), p.uuid.as_str().into());
            Value::Dictionary(d)
        });
        let mut d = Dictionary::new();
        d.insert("DeviceIdentifier".into(), (*w).into());
        d.insert("Partitions".into(), Value::Array(ps.collect()));
        Value::Dictionary(d)
    });
    let mut top = Dictionary::new();
    top.insert("AllDisksAndPartitions".into(), Value::Array(disks.collect()));
    xml(Value::Dictionary(top))
}

/// `diskutil apfs listVolumeGroups -plist` for `vols`: each volume with a
/// group under it, its first role as its Role.
pub fn volume_groups(vols: &[Vol]) -> Vec<u8> {
    let mut refs: Vec<String> = Vec::new();
    for r in vols.iter().map(|v| container_of(v.0)) {
        if !refs.contains(&r) {
            refs.push(r);
        }
    }
    let containers = refs.iter().map(|r| {
        let mut ids: Vec<&str> = Vec::new();
        for g in vols.iter().filter(|v| container_of(v.0) == *r).filter_map(|v| v.3) {
            if !ids.contains(&g) {
                ids.push(g);
            }
        }
        let groups = ids.iter().map(|g| {
            let members = vols.iter().filter(|v| v.3 == Some(g)).map(|v| {
                let mut m = Dictionary::new();
                m.insert("DeviceIdentifier".into(), v.0.into());
                m.insert("DiskUUID".into(), uuid_of(v.0).into());
                m.insert("Role".into(), v.2.first().copied().unwrap_or("").into());
                Value::Dictionary(m)
            });
            let mut d = Dictionary::new();
            d.insert("APFSVolumeGroupUUID".into(), (*g).into());
            d.insert("Volumes".into(), Value::Array(members.collect()));
            Value::Dictionary(d)
        });
        let mut c = Dictionary::new();
        c.insert("ContainerReference".into(), r.as_str().into());
        c.insert("VolumeGroups".into(), Value::Array(groups.collect()));
        Value::Dictionary(c)
    });
    let mut top = Dictionary::new();
    top.insert("Containers".into(), Value::Array(containers.collect()));
    xml(Value::Dictionary(top))
}

/// `plist` with `key` taken out of every dictionary.
pub fn without(plist: &[u8], key: &str) -> Vec<u8> {
    fn walk(v: &mut Value, key: &str) {
        match v {
            Value::Array(a) => a.iter_mut().for_each(|v| walk(v, key)),
            Value::Dictionary(d) => {
                d.remove(key);
                d.values_mut().for_each(|v| walk(v, key));
            }
            _ => {}
        }
    }
    let mut v = Value::from_reader(std::io::Cursor::new(plist)).unwrap();
    walk(&mut v, key);
    xml(v)
}

/// `plist` with `key` set to `to` in every dictionary whose `at` is `value`.
pub fn set_in(plist: &[u8], at: &str, value: &str, key: &str, to: bool) -> Vec<u8> {
    fn walk(v: &mut Value, at: &str, value: &str, key: &str, to: bool) {
        match v {
            Value::Array(a) => a.iter_mut().for_each(|v| walk(v, at, value, key, to)),
            Value::Dictionary(d) => {
                if d.get(at).and_then(Value::as_string) == Some(value) {
                    d.insert(key.into(), to.into());
                }
                d.values_mut().for_each(|v| walk(v, at, value, key, to));
            }
            _ => {}
        }
    }
    let mut v = Value::from_reader(std::io::Cursor::new(plist)).unwrap();
    walk(&mut v, at, value, key, to);
    xml(v)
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
    d.insert("Internal".into(), true.into());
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
    /// Every write fails, as on a full or read-only disk; or every write
    /// once this many have been made.
    pub fail_writes: bool,
    pub writes_ok: Option<usize>,
    /// Writes to this path fail, as where its folder is gone.
    pub refuses: Option<&'static str>,
    /// addVolume exits non-zero: having made the volume (Some(true)) or
    /// not (Some(false)).
    pub add_fails: Option<bool>,
    /// Unlocking brings up another volume under the device of the data volume.
    pub unlock_swaps: bool,
    /// `diskutil info -plist /` as recorded on a machine, in place of the
    /// built snapshot.
    pub root: Option<Vec<u8>>,
    /// The disks' partitions, and macOS container physical store.
    pub parts: Vec<Partition>,
    pub store: Option<String>,
    /// resizeContainer fails, changing nothing.
    pub resize_fails: bool,
    /// addPartition fails, adding nothing.
    pub part_fails: bool,
    /// After the next erase, another program adds a partition after this.
    pub foreign_on_erase: Option<String>,
    /// Growing the store back stops short by this many bytes.
    pub grow_short: u64,
    /// The size of the store before any resize, for growing it back.
    full: u64,
    /// The partition that follows the store on the recorded disk: growing
    /// the store back stops at any other one in between.
    neighbour: Option<String>,
    /// The partition list cannot be read once, just after an addPartition.
    pub list_fails_after_add: bool,
    /// On the next addPartition this partition of another disk appears too,
    /// first in the list, as a disk attached meanwhile would.
    pub arrives_on_add: Option<Partition>,
    /// This volume carries this `diskutil apfs list` flag, set true.
    pub volume_flag: Option<(&'static str, &'static str)>,
    /// `diskutil list -plist` leaves this key out of every partition.
    pub disk_list_without: Option<&'static str>,
    /// `diskutil apfs list -plist` leaves this key out of every volume.
    pub apfs_list_without: Option<&'static str>,
    /// What `pmset -g batt` and `tmutil status` print.
    pub power: &'static str,
    pub tm_status: &'static str,
    /// Whether `sysctl` succeeds, and what it says the chip is.
    pub chip: (bool, &'static str),
    /// From this `diskutil list` on (1 the first), the store answers to
    /// another device name, as after another program changed the disk.
    pub store_renamed_at_list: Option<usize>,
    lists: usize,
    list_fails: bool,
    /// The steps taken, each a command run, a folder made or a file
    /// written, and by number from 0 the one that fails, changing nothing,
    /// and the one the run is killed at before it is taken.
    pub steps: usize,
    pub fails_at: Option<usize>,
    pub dies_at: Option<usize>,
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
            writes_ok: None,
            refuses: None,
            add_fails: None,
            unlock_swaps: false,
            root: None,
            parts: Vec::new(),
            store: None,
            resize_fails: false,
            part_fails: false,
            foreign_on_erase: None,
            grow_short: 0,
            full: 0,
            neighbour: None,
            list_fails_after_add: false,
            arrives_on_add: None,
            volume_flag: None,
            disk_list_without: None,
            apfs_list_without: None,
            power: "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t100%; charged;\n",
            tm_status: "Backup session status:\n{\n    ClientID = \"com.apple.backupd\";\n    Percent = \"-1\";\n    Running = 0;\n}\n",
            chip: (true, "Apple M1\n"),
            store_renamed_at_list: None,
            lists: 0,
            list_fails: false,
            steps: 0,
            fails_at: None,
            dies_at: None,
            logged: Vec::new(),
        }
    }
}

impl Recorded {
    /// Count a step, or die at it; false when it is the one that fails.
    fn step(&mut self) -> bool {
        let n = self.steps;
        assert!(self.dies_at != Some(n), "killed at step {n}");
        self.steps += 1;
        if self.fails_at == Some(n) {
            self.ran.push(FAILED.into());
        }
        self.fails_at != Some(n)
    }

    /// The slice after disk3 highest, where addVolume puts a new volume.
    fn next_slice(&self) -> &'static str {
        let slice = |d: &str| d.strip_prefix("disk3s").and_then(|n| n.parse::<u32>().ok());
        let n = self.vols.iter().filter_map(|v| slice(v.0)).max().unwrap_or(0) + 1;
        Box::leak(format!("disk3s{n}").into_boxed_str())
    }

    /// The M5 of the owner, from its recorded diskutil output (fixtures/m5): every
    /// volume of `apfs list` with its group from `listVolumeGroups`, and the
    /// recorded root. UUIDs in the recordings are stable fakes.
    pub fn m5() -> Self {
        let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
        let list = crate::apfs::containers(M5_APFS_LIST).unwrap();
        let groups = crate::apfs_groups::members(M5_GROUPS).unwrap();
        let vols: Vec<Vol> = list
            .iter()
            .flat_map(|c| &c.volumes)
            .map(|v| {
                let roles: Vec<&'static str> = v.roles.iter().map(|r| leak(r)).collect();
                let group = groups.iter().find(|m| m.device == v.device).map(|m| leak(&m.group));
                let roles: &'static [&'static str] = Box::leak(roles.into_boxed_slice());
                (leak(&v.device), leak(&v.name), roles, group, None)
            })
            .collect();
        let free = list.iter().find(|c| c.reference == "disk3").unwrap().free;
        let mut mac = Recorded::new(&vols, free, true);
        mac.root = Some(M5_ROOT.to_vec());
        mac.parts = crate::disks::partitions(M5_DISKS).unwrap();
        mac.store = list.iter().find(|c| c.reference == "disk3").unwrap().store.clone();
        mac.full = mac.parts.iter().find(|p| Some(&p.device) == mac.store.as_ref()).unwrap().size;
        let at = mac.parts.iter().position(|p| Some(&p.device) == mac.store.as_ref()).unwrap();
        mac.neighbour = mac.parts.get(at + 1).map(|p| p.uuid.clone());
        mac
    }

    fn resize(&mut self, dev: &str, size: &str) -> Option<Vec<u8>> {
        let size: u64 = bytes(size)?;
        let full = self.full;
        let at = self.parts.iter().position(|p| p.device == dev)?;
        let next = self.parts.get(at + 1).filter(|p| whole(&p.device) == whole(dev));
        let blocked = next.map(|p| &p.uuid) != self.neighbour.as_ref();
        let store = &mut self.parts[at];
        let grows = size == 0 || size > store.size;
        if self.resize_fails || size > full || (grows && blocked) {
            return None;
        }
        store.size = if size == 0 { full - self.grow_short } else { size };
        Some(Vec::new())
    }

    fn add_part(&mut self, after: &str, kind: &str, size: &str) -> Option<Vec<u8>> {
        if self.part_fails {
            return None;
        }
        let at = self.parts.iter().position(|p| p.device == after)?;
        let disk = whole(after).to_owned();
        let n = self.parts.iter().filter(|p| whole(&p.device) == disk).count() + 1;
        let part = Partition {
            device: format!("{disk}s{n}"),
            size: bytes(size).filter(|&n| n > 0)?,
            content: kind.trim_matches('%').to_owned(),
            uuid: format!("00000000-0000-4000-9000-{n:012}"),
        };
        self.parts.insert(at + 1, part);
        self.renumber(&disk);
        if let Some(p) = self.arrives_on_add.take() {
            self.parts.insert(0, p);
        }
        self.list_fails = self.list_fails_after_add;
        Some(Vec::new())
    }

    /// Count a `diskutil list`, renaming the store when its time has come;
    /// always false, so the list is answered by the arm below it.
    fn rename_store_now(&mut self) -> bool {
        self.lists += 1;
        if self.store_renamed_at_list == Some(self.lists) {
            if let Some(p) = self.parts.iter_mut().find(|p| p.device == "disk0s2") {
                p.device = "disk0s7".into();
            }
        }
        false
    }

    /// An install record put in place as the installer keeps it: the
    /// person copy at `at` and those of root, the same.
    pub fn put_record(&mut self, at: &str, text: String) {
        self.files.insert(crate::records::ROOT_RECORD.into(), text.clone().into_bytes());
        self.files.insert(at.into(), text.into_bytes());
    }

    /// As diskutil does on adding or erasing a partition: the disk slices
    /// numbered again in on-disk order, which `parts` holds.
    pub fn renumber(&mut self, disk: &str) {
        let mut n = 0;
        for p in self.parts.iter_mut().filter(|p| whole(&p.device) == disk) {
            n += 1;
            p.device = format!("{disk}s{n}");
        }
    }

    /// The partition of Another program put directly after `after`.
    pub fn foreign_after(&mut self, after: &str) {
        let at = self.parts.iter().position(|p| p.device == after).unwrap();
        let disk = whole(after).to_owned();
        let p = Partition {
            device: format!("{disk}s0"),
            size: 1 << 30,
            content: "Apple_APFS".into(),
            uuid: "F0F0F0F0-0000-4000-8000-000000000001".into(),
        };
        self.parts.insert(at + 1, p);
        self.renumber(&disk);
    }
}

pub const M5_APFS_LIST: &[u8] = include_bytes!("fixtures/m5/apfs-list.plist");
pub const M5_GROUPS: &[u8] = include_bytes!("fixtures/m5/apfs-volume-groups.plist");
pub const M5_ROOT: &[u8] = include_bytes!("fixtures/m5/info-root.plist");
pub const M5_DISKS: &[u8] = include_bytes!("fixtures/m5/disk-list.plist");
/// the volume group of macOS on the M5 of the owner, as recorded.
pub const M5_GROUP: &str = "00000000-0000-4000-8000-000000000004";

/// A size as diskutil is given it: bytes with a `B`, or `0` (grow to fill).
/// A bare number is refused: diskutil reads its unit, and the installer
/// never leaves that to it.
pub fn bytes(size: &str) -> Option<u64> {
    if size == "0" {
        return Some(0);
    }
    size.strip_suffix('B')?.parse().ok()
}

/// The links at the root of a Mac (/var, /tmp and /etc lead into
/// /private): files.rs never follows one, so a path through them fails, as
/// on the Mac.
pub fn through_link(path: &str) -> bool {
    ["/var/", "/tmp/", "/etc/"].iter().any(|l| path.starts_with(l))
}

impl Mac for Recorded {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        self.ran.push(format!("{prog} {}", args.join(" ")));
        if !self.step() {
            return Ran { ok: false, out: Vec::new() };
        }
        if (prog, args) == ("sysctl", &["-n", "machdep.cpu.brand_string"]) {
            return Ran { ok: self.chip.0, out: self.chip.1.into() };
        }
        let out = match (prog, args) {
            // macOS 11 and later: the root is the System volume sealed
            // snapshot, here with no group of its own.
            ("diskutil", ["info", "-plist", "/"]) if self.root.is_some() => self.root.clone(),
            ("diskutil", ["info", "-plist", "/"]) => {
                Some(info_of(&("disk3s1s1", "Macintosh HD", &[], None, Some("/"))))
            }
            ("diskutil", ["info", "-plist", dev]) => {
                self.vols.iter().find(|v| v.0 == *dev).map(info_of)
            }
            ("diskutil", ["apfs", "list", "-plist"]) => {
                let store = self
                    .store
                    .as_deref()
                    .and_then(|s| self.parts.iter().find(|p| p.device == s).map(|p| (s, p.size)));
                let list = apfs_list(&self.vols, self.free, store);
                let list = match self.volume_flag {
                    Some((dev, key)) => set_in(&list, "DeviceIdentifier", dev, key, true),
                    None => list,
                };
                Some(self.apfs_list_without.map_or(list.clone(), |k| without(&list, k)))
            }
            ("diskutil", ["list", "-plist"]) if std::mem::take(&mut self.list_fails) => None,
            ("diskutil", ["list", "-plist"]) if self.rename_store_now() => {
                Some(disk_list(&self.parts))
            }
            ("diskutil", ["list", "-plist"]) => Some(match self.disk_list_without {
                Some(key) => without(&disk_list(&self.parts), key),
                None => disk_list(&self.parts),
            }),
            ("diskutil", ["apfs", "resizeContainer", dev, size]) => self.resize(dev, size),
            ("diskutil", ["addPartition", after, kind, "%noformat%", size]) => {
                self.add_part(after, kind, size)
            }
            ("diskutil", ["eraseVolume", "free", "free", dev]) => {
                let n = self.parts.len();
                self.parts.retain(|p| p.device != *dev);
                let gone = self.parts.len() < n;
                self.renumber(whole(dev));
                if let Some(after) = self.foreign_on_erase.take().filter(|_| gone) {
                    self.foreign_after(&after);
                }
                gone.then(Vec::new)
            }
            ("diskutil", ["apfs", "listVolumeGroups", "-plist"]) => Some(volume_groups(&self.vols)),
            ("diskutil", ["apfs", "addVolume", "disk3", "APFS", "NONOS"])
                if self.add_fails.is_some() =>
            {
                if self.add_fails == Some(true) {
                    let dev = self.next_slice();
                    self.vols.push((dev, "NONOS", &[], None, Some("/Volumes/NONOS")));
                }
                None
            }
            ("diskutil", ["apfs", "addVolume", "disk3", "APFS", "NONOS"]) => {
                let dev = self.next_slice();
                self.vols.push((dev, "NONOS", &[], None, Some("/Volumes/NONOS")));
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
            ("pmset", ["-g", "batt"]) => Some(self.power.as_bytes().to_vec()),
            ("tmutil", ["status"]) => Some(self.tm_status.as_bytes().to_vec()),
            ("tmutil", ["latestbackup"]) if self.backup => {
                Some(b"/Volumes/TM/2026-12-04-120000\n".to_vec())
            }
            ("diskutil", ["mount", _]) => Some(Vec::new()),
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
        if !self.step()
            || self.fail_writes
            || self.writes_ok.is_some_and(|n| self.written.len() >= n)
        {
            return false;
        }
        if through_link(path) || self.refuses == Some(path) {
            return false;
        }
        self.written.push((path.to_owned(), bytes.to_vec(), exec));
        self.files.insert(path.to_owned(), bytes.to_vec());
        true
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).filter(|_| !through_link(path)).cloned()
    }

    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool {
        // As fstatfs would answer: the volume mounted at the longest prefix.
        let on = self
            .vols
            .iter()
            .filter_map(|v| v.4.map(|m| (v.0, m)))
            .filter(|(_, m)| path.starts_with(m));
        let from = on.max_by_key(|(_, m)| m.len()).map(|(d, _)| d);
        if from != Some(device) {
            self.ran.push(format!("refused write {path}: on {from:?}, not {device}"));
            return false;
        }
        self.write(path, bytes, exec)
    }

    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool {
        !through_link(path) && self.write(path, bytes, false)
    }

    fn make_dir(&mut self, path: &str) -> bool {
        self.ran.push(format!("make folder {path}"));
        self.step() && !self.fail_writes
    }
}
