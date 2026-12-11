// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the thread registers of the std layer and of libc.
//! `thread_regs` and `libc_entry` are their own files; `enter` and `leave`
//! stand in for the side of the kernel, and `unistd` for the exit of libc. The net
//! the wire files of tunnel (frames, SOCKS5, answers) are mounted as they are.

#[path = "../../../toolchain/nonos-std/sys/pal/nonos/thread_regs.rs"]
pub mod thread_regs;

#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/tunnel/answer.rs"]
pub mod tunnel_answer;
#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/tunnel/socks.rs"]
pub mod tunnel_socks;
#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/tunnel/wire.rs"]
pub mod tunnel_wire;

#[cfg(test)]
mod enter;
#[cfg(test)]
#[path = "../../libc/src/thread/entry.rs"]
mod libc_entry;
#[cfg(test)]
mod libc_entry_tests;
#[cfg(test)]
mod unistd {
    /// the thread exit of libc, here the bare Linux one.
    pub fn mk_exit(_status: i32) -> ! {
        crate::enter::leave()
    }
}
#[cfg(test)]
mod tls_tests;
#[cfg(test)]
mod trampoline_tests;
#[cfg(test)]
mod tunnel_answer_tests;
#[cfg(test)]
mod tunnel_socks_tests;
#[cfg(test)]
mod tunnel_wire_tests;
