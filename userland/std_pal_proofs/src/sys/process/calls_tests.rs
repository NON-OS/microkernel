// NONOS Operating System (AGPL-3.0-or-later)
//! What std calls the kernel by (process/nonos/calls.rs and
//! pal/nonos/local_spawn.rs) is what the kernel answers to: each call
//! number the tag of abi/syscalls.toml, each capability its bit in
//! src/capabilities/types/defs.rs, each errno the one of
//! src/syscall/microkernel/errnos.rs. holds_spawn asks MkCapCheck of
//! ProcessSpawn of this pid, and pause asks MkYield.

use super::calls::*;
use crate::fake_kernel::{self, Kernel};
use crate::sys::pal::local_spawn::{IPC, LOCAL_SIGN};

const SYSCALLS: &str = include_str!("../../../../../abi/syscalls.toml");
const CAPS: &str = include_str!("../../../../../src/capabilities/types/defs.rs");
const ERRNOS: &str = include_str!("../../../../../src/syscall/microkernel/errnos.rs");

/// The value after `key` on the line that starts with it.
fn after<'a>(text: &'a str, key: &str) -> &'a str {
    let line = text.lines().map(str::trim).find(|l| l.starts_with(key));
    line.map_or("", |l| l[key.len()..].trim_end_matches([',', ';']))
}

#[test]
fn every_call_number_is_its_tag() {
    let calls = [
        ("MSPN", N_MK_PROC_SPAWN),
        ("MOUT", N_MK_PROC_OUTPUT),
        ("MERR", N_MK_PROC_ERROR),
        ("MPIN", N_MK_PROC_INPUT),
        ("MWAT", N_MK_WAIT),
        ("MKIL", N_MK_KILL),
        ("MPAL", N_MK_PID_ALIVE),
        ("MYLD", N_MK_YIELD),
        ("MCCK", N_MK_CAP_CHECK),
        ("MGPD", N_MK_GETPID),
    ];
    for (name, number) in calls {
        let tag = after(SYSCALLS, &format!("{name} = 0x"));
        assert_eq!(i64::from_str_radix(tag, 16), Ok(number), "{name}");
    }
}

#[test]
fn every_capability_and_errno_is_the_kernel_one() {
    for (name, bit) in [("ProcessSpawn", PROCESS_SPAWN), ("IPC", IPC), ("LocalSign", LOCAL_SIGN)] {
        assert_eq!(
            after(CAPS, &format!("{name} = 1 << ")).parse::<u32>().map(|b| 1u64 << b),
            Ok(bit)
        );
    }
    for (name, errno) in [("CHILD", ECHILD), ("BUSY", EBUSY), ("TIMEDOUT", ETIMEDOUT)] {
        assert_eq!(after(ERRNOS, &format!("pub const ERRNO_{name}: i64 = ")).parse(), Ok(errno));
    }
    assert_eq!(SIGKILL, 9);
}

#[test]
fn holds_spawn_asks_process_spawn_of_this_pid() {
    for (held, holds) in [(PROCESS_SPAWN, true), (PROCESS_SPAWN >> 1, false)] {
        fake_kernel::set(Kernel { pid: 9, held, ..Kernel::default() });
        assert_eq!(holds_spawn(), holds, "holding {held:#x}");
    }
    fake_kernel::set(Kernel { pid: 0, held: PROCESS_SPAWN, ..Kernel::default() });
    assert!(!holds_spawn(), "no pid holds nothing");
    pause();
    assert_eq!(fake_kernel::take().calls.last(), Some(&N_MK_YIELD));
}
