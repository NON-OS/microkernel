// NONOS Operating System (AGPL-3.0-or-later)
//! The list in the trackpad image, written as the `HIDF` file the kernel
//! reads. The form is that of AsahiLinux/asahi-installer at 0259acb983e7,
//! asahi_firmware/multitouch.py, plist_to_bin_trackpad: each value in a form
//! like CBOR, strings with a closing zero, data at a multiple of four, one
//! byte left for the number of the interface, and 32 bytes of header with
//! where that byte is. What that code refuses or cannot write is refused.

use super::plist::{bytes, number, Node, Plist, Value};
use super::Why;

/// The trackpad of the MacBook Air M5, as its device tree names it.
pub const PERSONALITY: &str = "C1FD1,4";
/// The longest file the first stage and the kernel take.
pub const MAX_FILE: usize = 1 << 20;
const HEADER: usize = 32;
const NUMBER: &str = "bInterfaceNumber";

const FORM: Why = "the trackpad firmware holds something this installer does not know";

/// The file for the trackpad, from the text of the image.
pub fn file(text: &[u8]) -> Result<Vec<u8>, Why> {
    let end = text.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let text = std::str::from_utf8(&text[..end]).ok().filter(|t| t.is_ascii()).ok_or(FORM)?;
    let list = Plist::parse(text)?;
    let ours = list
        .root()
        .get(PERSONALITY)
        .ok_or("the trackpad image holds no firmware for the trackpad of this Mac")?;
    let mut out = Out { bytes: vec![0; HEADER], interfaces: interfaces(&ours)?, number: None };
    out.value(ours)?;
    let at = out.number.ok_or(FORM)?;
    let len = out.bytes.len() - HEADER;
    let words = [u32::from_le_bytes(*b"HIDF"), 1, HEADER as u32, len as u32, at as u32];
    for (to, w) in out.bytes.chunks_exact_mut(4).zip(words) {
        to.copy_from_slice(&w.to_le_bytes());
    }
    Ok(out.bytes)
}

/// The places of the dicts that take the number of the interface: those
/// under `Interface Config` of each step of type `Config`, bar the recorder.
fn interfaces(steps: &Value) -> Result<Vec<usize>, Why> {
    let mut out = Vec::new();
    for step in steps.items().ok_or(FORM)? {
        let kind = step.get("Type").ok_or(FORM)?;
        if kind.text() != Some("Config") {
            continue;
        }
        let list = step.get("Config").and_then(|c| c.get("Interface Config"));
        for i in list.and_then(|l| l.items()).ok_or(FORM)? {
            if !matches!(i.node(), Node::Dict(_)) {
                return Err(FORM);
            }
            if i.get("HIDRecorder Descriptor").is_none() {
                out.push(i.place());
            }
        }
    }
    Ok(out)
}

struct Out {
    bytes: Vec<u8>,
    interfaces: Vec<usize>,
    /// Where the number of the interface goes, past the header.
    number: Option<usize>,
}

impl Out {
    fn put(&mut self, b: &[u8]) -> Result<(), Why> {
        if b.len() > MAX_FILE - self.bytes.len() {
            return Err("the trackpad firmware is larger than the kernel takes");
        }
        self.bytes.extend_from_slice(b);
        Ok(())
    }

    /// The lists end at 32 deep (plist.rs), and a value that comes again
    /// holds none that does, so this goes no deeper than twice that; each
    /// step writes a byte, so it ends.
    fn value(&mut self, v: Value) -> Result<(), Why> {
        match v.node() {
            Node::Bool(true) => self.put(&[0xf5]),
            // The code cited writes false as the number 0.
            Node::Bool(false) => self.put(&[0]),
            Node::Integer(d) => match number(d).ok_or(FORM)? {
                n @ 0..=0x17 => self.put(&[n as u8]),
                n @ 0x18..=0xff => self.put(&[0x18, n as u8]),
                n @ 0x100..=0xffff => {
                    self.put(&[0x19])?;
                    self.put(&(n as u16).to_be_bytes())
                }
                n => {
                    self.put(&[0x1a])?;
                    self.put(&n.to_be_bytes())
                }
            },
            Node::Text(t) => self.text(t),
            Node::Data(d) => {
                let d = bytes(d).ok_or(FORM)?;
                let len = u16::try_from(d.len()).map_err(|_| FORM)?;
                // The bytes start at a multiple of four, past their three.
                while !(self.bytes.len() + 3).is_multiple_of(4) {
                    self.put(&[0xd3])?;
                }
                self.put(&[0x59])?;
                self.put(&len.to_be_bytes())?;
                self.put(&d)
            }
            Node::Array(a) => {
                self.count(a.len(), 0x80, 0x18)?;
                a.iter().try_for_each(|&i| self.value(v.at(i)))
            }
            Node::Dict(d) => {
                let takes = self.interfaces.contains(&v.place());
                let added = takes && v.get(NUMBER).is_none();
                self.count(d.len() + usize::from(added), 0xa0, 0x10)?;
                for (key, i) in d {
                    self.text(key)?;
                    if takes && key == NUMBER {
                        self.interface()?;
                    } else {
                        self.value(v.at(*i))?;
                    }
                }
                if added {
                    self.text(NUMBER)?;
                    self.interface()?;
                }
                Ok(())
            }
            Node::Other => Err(FORM),
        }
    }

    fn count(&mut self, n: usize, kind: u8, below: usize) -> Result<(), Why> {
        if n >= below {
            return Err(FORM);
        }
        self.put(&[kind + n as u8])
    }

    /// The byte the kernel puts the number of the interface in, only one.
    fn interface(&mut self) -> Result<(), Why> {
        if self.number.replace(self.bytes.len() - HEADER).is_some() {
            return Err(FORM);
        }
        self.put(&[0])
    }

    fn text(&mut self, t: &str) -> Result<(), Why> {
        match u8::try_from(t.len() + 1).map_err(|_| FORM)? {
            n @ 0..=0x17 => self.put(&[0x60 + n])?,
            n => self.put(&[0x78, n])?,
        }
        self.put(t.as_bytes())?;
        self.put(&[0])
    }
}
