// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Parse device command arguments and read the independently supplied roots.

use nonos_attest_path::root_words;

use crate::run::Reader;

pub(super) struct Request {
    boot: Option<String>,
    kernel: Option<String>,
    nonce: Option<[u8; 32]>,
    entries: Vec<String>,
}

pub(super) struct Options {
    pub(super) boot_root: Option<[u8; 32]>,
    pub(super) kernel_root: Option<[u8; 32]>,
    pub(super) nonce: Option<[u8; 32]>,
}

impl Request {
    pub(super) fn parse(args: &[String]) -> Result<Self, String> {
        let mut req = Self { boot: None, kernel: None, nonce: None, entries: Vec::new() };
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            let mut value = || it.next().cloned().ok_or_else(|| format!("{arg} needs a value"));
            match arg.as_str() {
                "--boot-root" => set(&mut req.boot, arg, value()?)?,
                "--kernel-root" => set(&mut req.kernel, arg, value()?)?,
                "--nonce" => {
                    let bytes = crate::hex32(&value()?)
                        .map_err(|_| "--nonce must hold 64 hex digits".to_string())?;
                    set(&mut req.nonce, arg, bytes)?;
                }
                "--json" => {}
                "--" => req.entries.extend(it.by_ref().cloned()),
                _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
                _ => req.entries.push(arg.clone()),
            }
        }
        if req.entries.is_empty() {
            return Err("device needs a proof entry".into());
        }
        Ok(req)
    }

    pub(super) fn load(self, read: Reader) -> Result<(Options, Vec<String>), String> {
        let boot_root = self.boot.as_deref().map(|path| root(read, path)).transpose()?;
        let kernel_root = self.kernel.as_deref().map(|path| root(read, path)).transpose()?;
        let options = Options { boot_root, kernel_root, nonce: self.nonce };
        Ok((options, self.entries))
    }
}

fn root(read: Reader, path: &str) -> Result<[u8; 32], String> {
    let bytes: [u8; 32] = read(path)?.try_into().map_err(|_| "a root must hold 32 bytes")?;
    root_words(&bytes).ok_or("a root must hold four canonical words")?;
    Ok(bytes)
}

fn set<T>(slot: &mut Option<T>, flag: &str, value: T) -> Result<(), String> {
    if slot.replace(value).is_some() {
        return Err(format!("{flag} given twice"));
    }
    Ok(())
}
