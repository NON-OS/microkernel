// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A program as the loader of the kernel takes it: an x86_64 ELF64 static
//! position-independent executable, no interpreter, no library needed, and
//! every dynamic relocation relative (IRELATIVE too, which a static glibc
//! of the Linux reference carries). The same test as cc-test (cc/elf.c).

const ET_REL: u16 = 1;
const ET_DYN: u16 = 3;
const EM_X86_64: u16 = 62;
const PT_DYNAMIC: u32 = 2;
const PT_INTERP: u32 = 3;
const SHT_RELA: u32 = 4;
const SHT_REL: u32 = 9;
const DT_NEEDED: u64 = 1;
const R_X86_64_RELATIVE: u64 = 8;
const R_X86_64_IRELATIVE: u64 = 37;

fn int(b: &[u8], at: usize, len: usize) -> Result<u64, String> {
    let raw = b.get(at..at + len).ok_or("the file ends inside a header")?;
    Ok(raw.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x)))
}

/// The ELF64 x86_64 header of `path`: its bytes and its type.
fn header(path: &str) -> Result<(Vec<u8>, u16), String> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if b.get(..6) != Some(b"\x7fELF\x02\x01".as_slice()) {
        return Err("not an ELF64 little-endian file".into());
    }
    if int(&b, 18, 2)? != u64::from(EM_X86_64) {
        return Err("not x86_64".into());
    }
    let ty = int(&b, 16, 2)? as u16;
    Ok((b, ty))
}

/// `path` is an x86_64 relocatable object.
pub fn relocatable(path: &str) -> Result<String, String> {
    match header(path)? {
        (_, ET_REL) => Ok("an x86_64 relocatable object".into()),
        (_, ty) => Err(format!("ELF type {ty}, not a relocatable object")),
    }
}

/// `path` is a static PIE whose relocations are all relative.
pub fn static_pie(path: &str) -> Result<String, String> {
    let (b, ty) = header(path)?;
    if ty != ET_DYN {
        return Err(format!("ELF type {ty}, not a position-independent executable"));
    }
    let (phoff, phent, phnum) =
        (int(&b, 32, 8)? as usize, int(&b, 54, 2)? as usize, int(&b, 56, 2)?);
    for i in 0..phnum as usize {
        let p = phoff + i * phent;
        match int(&b, p, 4)? as u32 {
            PT_INTERP => return Err("it names an interpreter".into()),
            PT_DYNAMIC => {
                let (off, size) = (int(&b, p + 8, 8)? as usize, int(&b, p + 32, 8)? as usize);
                for d in (off..off + size).step_by(16) {
                    if int(&b, d, 8)? == DT_NEEDED {
                        return Err("it needs a library".into());
                    }
                }
            }
            _ => {}
        }
    }
    let (shoff, shent, shnum) =
        (int(&b, 40, 8)? as usize, int(&b, 58, 2)? as usize, int(&b, 60, 2)?);
    let mut relocs = 0;
    for i in 0..shnum as usize {
        let s = shoff + i * shent;
        let kind = int(&b, s + 4, 4)? as u32;
        if kind != SHT_RELA && kind != SHT_REL {
            continue;
        }
        let (off, size, ent) =
            (int(&b, s + 24, 8)? as usize, int(&b, s + 32, 8)? as usize, int(&b, s + 56, 8)?);
        if ent == 0 {
            return Err("a relocation section of entries of no size".into());
        }
        for r in (off..off + size).step_by(ent as usize) {
            let ty = int(&b, r + 8, 8)? & 0xffff_ffff;
            if ty != R_X86_64_RELATIVE && ty != R_X86_64_IRELATIVE {
                return Err(format!("a relocation of type {ty}, not relative"));
            }
            relocs += 1;
        }
    }
    Ok(format!("static PIE, {relocs} relocations, relative or IRELATIVE"))
}
