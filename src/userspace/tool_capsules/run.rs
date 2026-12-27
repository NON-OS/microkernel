// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Starting a tool by its service name, for boot and for `MkToolRun`.

use super::linux_terminal::spawn_errno;
use super::registry::{embedded_tools, LINUX_TOOL};
use crate::kernel_core::process_spawn::capsule_spawn::tool_parent;
use crate::process::core::start_env::{EnvRefused, StartEnv};
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::tree_of_name;
use crate::sys::boot_log;
use crate::syscall::microkernel::errnos::{
    ERRNO_ACCES, ERRNO_EXIST, ERRNO_INVAL, ERRNO_NOENT, ERRNO_PERM, ERRNO_ROFS,
};
use crate::userspace::capsule_linux::{LINUX_CAPS, LINUX_MANIFEST_BYTES};

/// The name a terminal starts a Qwen tier by. It names no embedded tool: it
/// is the Linux personality, run as the child of the caller on its terminal.
const QWEN_TOOL: &[u8] = b"tool.qwen";

/// Run the embedded tool whose service name matches `name`, parented to the
/// caller so it can drive the tool stdin and stdout. `argv` is the NUL
/// separated argument blob. Returns the pid of the tool, or why not as a negative
/// errno: ENOENT for a name nothing answers to, EEXIST for a tool already
/// running, EACCES for one setup turned off, EROFS for the installer where
/// kernel setup keeps nothing on a disk, EPERM for a tool of a tool tree
/// to a caller not holding LocalSign and ProcessSpawn itself or not started
/// with the Terminal holder. Tools run on demand, not at boot.
///
/// Three names are not embedded tools. `tool.linux` is the personality the
/// terminal `linux` command runs. `tool.qwen` takes the tier word, or
/// `window` and the tier word, and is refused with whatever
/// `capsule_linux::run_qwen_for_caller` refused with; a queued window run is
/// `Ok(0)`, since init starts it later and there is no pid to give.
/// `tool.model-fetch` is the first-party model fetcher. `env` reaches an
/// embedded tool alone: the three are no program that reads a start header.
///
/// # Errors
/// The negative errno of why the tool was not started, as above.
pub fn run_named(name: &[u8], argv: &[u8], env: StartEnv) -> Result<u32, i64> {
    /* Each of the three needs the Linux personality, which setup may turn off. */
    if crate::userspace::init::app_tool_off(name) {
        return Err(ERRNO_ACCES);
    }
    if name == INSTALL_CLI_TOOL && crate::boot::handoff::setup().keeps_nothing() {
        return Err(ERRNO_ROFS);
    }
    if name == LINUX_TOOL || name == QWEN_TOOL {
        super::bound::check(LINUX_MANIFEST_BYTES, LINUX_CAPS, name)?;
    }
    if name == LINUX_TOOL {
        return super::linux_terminal::run(argv);
    }
    if name == super::linux_box::TOOL {
        return super::linux_box::run(argv);
    }
    if name == super::model_fetch::TOOL {
        super::bound::check(super::model_fetch::MANIFEST, super::model_fetch::REQUEST, name)?;
        return super::model_fetch::run_for_caller(argv);
    }
    if name == QWEN_TOOL {
        return crate::userspace::capsule_linux::run_qwen_for_caller(argv);
    }
    /* Only a process started with the Terminal holder and holding both
     * bits itself starts a tool of a tool tree, asked before the entry is
     * looked up so the answer is one with or without it (tool_parent.rs). */
    let tree = core::str::from_utf8(name).ok().and_then(tree_of_name);
    if tree.is_some() && !tool_parent::holds(crate::process::current_process_id()) {
        return Err(ERRNO_PERM);
    }
    let tool = embedded(name)?;
    super::bound::check(tool.manifest, super::release_strip::start_request(tool.caps), name)?;
    let pid = spawn(&tool, argv, env, StartedBy::Caller).inspect_err(|&e| {
        if e == ERRNO_EXIST {
            super::runs::note_busy(name);
        }
    })?;
    /* The run ends with its caller, and its unfed stdin after a bound
     * (runs_rule.rs, NKA-2026-139). */
    super::runs::record(tool.name, pid, crate::process::current_process_id().unwrap_or(0));
    /* The command-line installer writes disks: its pid is kept for
     * The installer check of MkTpmOwner (capsule_install/identity.rs). */
    if name == INSTALL_CLI_TOOL {
        crate::userspace::capsule_install::record_cli(pid);
    }
    Ok(pid)
}

/// The service name of the command-line installer.
const INSTALL_CLI_TOOL: &[u8] = b"tool.install";

/// The ELF of the embedded tool `name`, the bytes the spawn gate measures.
pub fn embedded_elf(name: &[u8]) -> Option<&'static [u8]> {
    embedded(name).ok().map(|t| {
        let elf: &'static [u8] = t.elf;
        elf
    })
}

/// The service names of the tools this image embeds, in registry order: the
/// desktop shell is told them at its spawn, so the Launchpad shows a tile
/// only for a tool that is here.
pub fn embedded_names() -> alloc::vec::Vec<&'static str> {
    embedded_tools().into_iter().map(|t| t.name).collect()
}

/// The kernel run of an embedded tool, for init boot self-test: the
/// kernel is the spawner, as for every boot spawn, so no caller mask
/// bounds it and no parent is asked to hold anything; a tool of a tool tree
/// it starts is started by the kernel, which the start rule refuses every
/// start. Never reached from `MkToolRun`, which takes `run_named`.
#[cfg(feature = "nonos-tool-selftest")]
pub fn run_embedded_for_kernel(name: &[u8], argv: &[u8]) -> Result<u32, i64> {
    spawn(&embedded(name)?, argv, StartEnv::default(), StartedBy::Kernel)
}

fn embedded(name: &[u8]) -> Result<super::spec::ToolCapsule, i64> {
    embedded_tools().into_iter().find(|t| t.name.as_bytes() == name).ok_or(ERRNO_NOENT)
}

fn spawn(
    tool: &super::spec::ToolCapsule,
    argv: &[u8],
    env: StartEnv,
    by: StartedBy,
) -> Result<u32, i64> {
    // The header is the kernel alone, the words text, the bound on them.
    let words = super::tool_argv::tool_words(argv).map_err(|_| ERRNO_INVAL)?;
    if !env.fits_with(&words) {
        return Err(EnvRefused::TooBig.errno());
    }
    tool.spawn_with_args(env.start_words(words), by).map_err(|e| {
        boot_log::error("tool capsule spawn failed");
        spawn_errno(&e)
    })
}
