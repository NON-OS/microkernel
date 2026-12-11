// NONOS Operating System (AGPL-3.0-or-later)
//! The pieces of the Mach-O boot object (macho.rs): load commands built
//! in order, the header over them, and the __PRELINK_INFO plist kmutil
//! reads, written byte for byte as the layout kmutil accepted on the M5.

#[derive(Default)]
pub struct Cmds {
    bytes: Vec<u8>,
    count: u32,
}

impl Cmds {
    /// A load command of `kind` with `body` after its kind and size.
    pub fn cmd(&mut self, kind: u32, body: &[u8]) {
        self.bytes.extend((kind).to_le_bytes());
        self.bytes.extend((8 + body.len() as u32).to_le_bytes());
        self.bytes.extend(body);
        self.count += 1;
    }

    /// LC_SEGMENT_64 with file and memory the same size, and its sections,
    /// each `(name, flags, size)` at the start of the segment.
    pub fn seg(
        &mut self,
        name: &[u8],
        va: u64,
        size: u64,
        off: u64,
        prot: u32,
        sects: &[(&[u8], u32, u64)],
    ) {
        let mut b = name16(name).to_vec();
        for v in [va, size, off, size] {
            b.extend(v.to_le_bytes());
        }
        for v in [prot, prot, sects.len() as u32, 0] {
            b.extend(v.to_le_bytes());
        }
        for (sect, flags, len) in sects {
            b.extend(name16(sect));
            b.extend(name16(name));
            b.extend(va.to_le_bytes());
            b.extend(len.to_le_bytes());
            for v in [off as u32, 0, 0, 0, *flags, 0, 0, 0] {
                b.extend(v.to_le_bytes());
            }
        }
        self.cmd(0x19, &b);
    }

    /// LC_UNIXTHREAD, ARM_THREAD_STATE64: x16 `base`, pc `entry`.
    pub fn thread(&mut self, entry: u64, base: u64) {
        let mut b = [6u32.to_le_bytes(), 0x44u32.to_le_bytes()].concat();
        for r in 0..33 {
            b.extend(
                match r {
                    16 => base,
                    32 => entry,
                    _ => 0,
                }
                .to_le_bytes(),
            );
        }
        b.extend([0u8; 8]);
        self.cmd(0x5, &b);
    }

    /// LC_FILESET_ENTRY naming the one member at `va`, `off`.
    pub fn fileset(&mut self, va: u64, off: u64, id: &[u8]) {
        let mut b = [va.to_le_bytes(), off.to_le_bytes()].concat();
        b.extend(32u32.to_le_bytes());
        b.extend(0u32.to_le_bytes());
        let mut name = [0u8; 24];
        name[..id.len()].copy_from_slice(id);
        b.extend(name);
        self.cmd(0x8000_0035, &b);
    }

    /// The 64-bit header over these commands.
    pub fn header(&self, filetype: u32, flags: u32, cpu: u32, sub: u32) -> Vec<u8> {
        let words =
            [0xFEED_FACF, cpu, sub, filetype, self.count, self.bytes.len() as u32, flags, 0];
        let mut h: Vec<u8> = words.iter().flat_map(|w: &u32| w.to_le_bytes()).collect();
        h.extend(&self.bytes);
        h
    }
}

fn name16(s: &[u8]) -> [u8; 16] {
    let mut n = [0u8; 16];
    n[..s.len()].copy_from_slice(s);
    n
}

/// The prelink plist: no extensions, the collection id, who made it.
pub fn plist(uid: &[u8; 16]) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>KMBuildVersion</key>\n\t<string>NONOS</string>\n\t<key>ManagerVersion</key>\n\t<integer>1</integer>\n\t<key>_PrelinkInfoDictionary</key>\n\t<array/>\n\t<key>_PrelinkKCID</key>\n\t<data>\n\t{}\n\t</data>\n</dict>\n</plist>\n",
        base64(uid)
    )
    .into_bytes()
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in b.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, &x)| n | (x as u32) << (16 - 8 * i));
        for i in 0..4 {
            s.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}
