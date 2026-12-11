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

// std::process on NONOS: a signed program started with MkProcSpawn as this
// the child of the process.
//
// A program is named by its store path without the extension, or by a bare
// name looked up under /capsules. Its four signed files are read and handed
// to the kernel, which verifies them as any capsule load and bounds the child
// inside the capabilities of this process; this process needs ProcessSpawn.
//
// The arguments of the child go behind the start header that carries its working
// directory and environment (args/nonos.rs reads it on the other side). The
// environment is inherited: those of the parent, with the changes of the Command.
//
// Spawning needs ProcessSpawn. A program without it is told so by spawn, as
// PermissionDenied, and never makes the call: the kernel ends a capsule that
// calls outside its manifest.
//
// The kernel routes each of the streams of a child from its first instruction
// (MkProcSpawn reserved word): its stdout and its stderr each into a pipe
// this process reads (MkProcOutput, MkProcError), on to this process
// stdout or stderr, or nowhere; its stdin from a pipe this process feeds with
// MkProcInput, or from the stdin of this process. Dropping the stdin pipe
// closes it. Reading the stdout of a child and stderr together, as output() does,
// takes from whichever has bytes, so a child blocked on a full stderr pipe
// is never left waiting behind a stdout read. A stream the kernel cannot
// route itself, a file, another child pipe or the other of this process
// streams, is given a pipe and carried by a relay thread (nonos/relay.rs).

use super::env::{CommandEnv, CommandEnvs};
pub use crate::ffi::OsString as EnvKey;
use crate::ffi::{OsStr, OsString};
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut, Read, Write};
use crate::num::NonZero;
use crate::path::{Path, PathBuf};
use crate::process::StdioPipes;
use crate::sys::fs::File;
use crate::sys::pal::local_spawn;
use crate::{fmt, mem};

mod relay;
use relay::{Relay, Sink, Source};

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_PROC_SPAWN: i64 = tag4(b"MSPN");
const N_MK_PROC_OUTPUT: i64 = tag4(b"MOUT");
const N_MK_PROC_ERROR: i64 = tag4(b"MERR");
const N_MK_PROC_INPUT: i64 = tag4(b"MPIN");
const N_MK_WAIT: i64 = tag4(b"MWAT");
const N_MK_KILL: i64 = tag4(b"MKIL");
const N_MK_PID_ALIVE: i64 = tag4(b"MPAL");
const N_MK_YIELD: i64 = tag4(b"MYLD");
const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");
const N_MK_GETPID: i64 = tag4(b"MGPD");
/// Capability::ProcessSpawn.
const PROCESS_SPAWN: u64 = 1 << 44;

const ETIMEDOUT: i64 = -110;
const ECHILD: i64 = -10;
const EBUSY: i64 = -16;
const SIGKILL: u64 = 9;

// The stdout route of the child, in the reserved word of MkProcSpawn (the kernel
// process::stdio_route): a pipe this process reads, this process
// stdout, or nowhere.
const ROUTE_PIPE: u32 = 1;
const ROUTE_PARENT: u32 = 2;
const ROUTE_NULL: u32 = 3;
// The stderr route of the child, in the same word bits 2-3: the same values
// but for 0, which sends stderr on along the stdout route of the child.
const STDERR_SHIFT: u32 = 2;
const STDERR_AS_STDOUT: u32 = 0;
// The stdin route of the child, in the same word bits 4-5: this process
// stdin, inherited.
const STDIN_PARENT: u32 = 1 << 4;
/// The kernel bound on the argument blob (ARGV_BYTES_MAX).
const ARGV_MAX: usize = 4096;
/// One MkProcOutput read; the kernel hands back whole messages.
const OUT_CHUNK: usize = 4096;
/// One MkProcInput write.
const IN_CHUNK: usize = 4096;

fn trap(n: i64, a: u64, b: u64, c: u64) -> i64 {
    unsafe { crate::sys::pal::trap::trap(n, a, b, c, 0, 0, 0) }
}

fn pause() {
    trap(N_MK_YIELD, 0, 0, 0);
}

// Whether this process holds ProcessSpawn. Asked before MkProcSpawn, because
// a capsule that makes a call its signed manifest does not declare is ended,
// and a program without the bit should see PermissionDenied from spawn, the
// way a refused fork reads elsewhere, not die.
fn holds_spawn() -> bool {
    let pid = trap(N_MK_GETPID, 0, 0, 0);
    pid > 0 && trap(N_MK_CAP_CHECK, pid as u64, PROCESS_SPAWN, 0) == 1
}

fn errno(rc: i64, what: &'static str) -> io::Error {
    let kind = match rc {
        -1 => io::ErrorKind::PermissionDenied,
        -2 => io::ErrorKind::NotFound,
        -11 => io::ErrorKind::QuotaExceeded,
        -12 => io::ErrorKind::OutOfMemory,
        -13 => io::ErrorKind::PermissionDenied,
        -16 => io::ErrorKind::ResourceBusy,
        -22 => io::ErrorKind::InvalidInput,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, what)
}

#[repr(C)]
struct SpawnRequest {
    elf_ptr: u64,
    cert_ptr: u64,
    manifest_ptr: u64,
    trailer_ptr: u64,
    requested_caps: u64,
    args_ptr: u64,
    elf_len: u32,
    cert_len: u32,
    manifest_len: u32,
    trailer_len: u32,
    args_len: u32,
    reserved: u32,
}

////////////////////////////////////////////////////////////////////////////////
// Command
////////////////////////////////////////////////////////////////////////////////

pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    env: CommandEnv,
    cwd: Option<OsString>,
    stdin: Option<Stdio>,
    stdout: Option<Stdio>,
    stderr: Option<Stdio>,
}

pub enum Stdio {
    Inherit,
    Null,
    MakePipe,
    ParentStdout,
    ParentStderr,
    /// A file, carried by a relay.
    File(File),
    /// The pipe of Another child, carried by a relay.
    Pipe(ChildPipe),
    /// An io::pipe end. NONOS has no io::pipe (sys/pipe stays unsupported),
    /// so no value of one exists to be given here.
    Unopened(&'static str),
}

impl fmt::Debug for Stdio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stdio::Inherit => "Inherit",
            Stdio::Null => "Null",
            Stdio::MakePipe => "MakePipe",
            Stdio::ParentStdout => "ParentStdout",
            Stdio::ParentStderr => "ParentStderr",
            Stdio::File(_) => "File",
            Stdio::Pipe(_) => "Pipe",
            Stdio::Unopened(_) => "Unopened",
        })
    }
}

impl Command {
    pub fn new(program: &OsStr) -> Command {
        Command {
            program: program.to_owned(),
            args: vec![program.to_owned()],
            env: Default::default(),
            cwd: None,
            stdin: None,
            stdout: None,
            stderr: None,
        }
    }

    pub fn arg(&mut self, arg: &OsStr) {
        self.args.push(arg.to_owned());
    }

    pub fn env_mut(&mut self) -> &mut CommandEnv {
        &mut self.env
    }

    pub fn cwd(&mut self, dir: &OsStr) {
        self.cwd = Some(dir.to_owned());
    }

    pub fn stdin(&mut self, stdin: Stdio) {
        self.stdin = Some(stdin);
    }

    pub fn stdout(&mut self, stdout: Stdio) {
        self.stdout = Some(stdout);
    }

    pub fn stderr(&mut self, stderr: Stdio) {
        self.stderr = Some(stderr);
    }

    pub fn get_program(&self) -> &OsStr {
        &self.program
    }

    pub fn get_args(&self) -> CommandArgs<'_> {
        let mut iter = self.args.iter();
        iter.next();
        CommandArgs { iter }
    }

    pub fn get_envs(&self) -> CommandEnvs<'_> {
        self.env.iter()
    }

    pub fn get_env_clear(&self) -> bool {
        self.env.does_clear()
    }

    pub fn get_current_dir(&self) -> Option<&Path> {
        self.cwd.as_ref().map(|cs| Path::new(cs))
    }

    // The store path the four files share of the program, without extension. A
    // program named by its image (current_exe /capsules/<name>.elf) is the
    // same program.
    fn base(&self) -> PathBuf {
        let p = Path::new(&self.program);
        let p = if p.extension().is_some_and(|e| e == "elf") { &p.with_extension("") } else { p };
        let p = if p.components().count() > 1 || p.is_absolute() {
            p.to_path_buf()
        } else {
            Path::new("/capsules").join(p)
        };
        crate::sys::pal::cwd::absolute(&p)
    }

    // A the file root of local build, sent in place of a manifest: NONOS_FILE_ROOT
    // as the child will see it, or else its working directory. The kernel
    // holds it inside the root of this process, and refuses one outside.
    fn file_root(&self) -> Vec<u8> {
        let named = self.env.capture().remove(OsStr::new(local_spawn::FILE_ROOT_VAR));
        let dir = match named {
            Some(v) => crate::sys::pal::cwd::absolute(Path::new(&v)),
            None => match &self.cwd {
                Some(dir) => crate::sys::pal::cwd::absolute(Path::new(dir)),
                None => crate::sys::pal::cwd::get(),
            },
        };
        dir.into_os_string().into_encoded_bytes()
    }

    fn start_blob(&self) -> io::Result<Vec<u8>> {
        let cwd = match &self.cwd {
            Some(dir) => crate::sys::pal::cwd::absolute(Path::new(dir)),
            None => crate::sys::pal::cwd::get(),
        };
        let mut words: Vec<Vec<u8>> = Vec::new();
        words.push(b"\x01nonos-start/1".to_vec());
        let mut w = b"cwd=".to_vec();
        w.extend_from_slice(cwd.as_os_str().as_encoded_bytes());
        words.push(w);
        for (k, v) in self.env.capture() {
            let mut w = b"env=".to_vec();
            w.extend_from_slice(k.as_encoded_bytes());
            w.push(b'=');
            w.extend_from_slice(v.as_encoded_bytes());
            words.push(w);
        }
        words.push(b"\x01".to_vec());
        for a in &self.args {
            words.push(a.as_encoded_bytes().to_vec());
        }
        if words.iter().any(|w| w.contains(&0)) {
            return Err(io::const_error!(io::ErrorKind::InvalidInput, "argument holds a NUL byte"));
        }
        let blob = words.join(&0u8);
        if blob.len() > ARGV_MAX {
            return Err(io::const_error!(
                io::ErrorKind::ArgumentListTooLong,
                "arguments and environment exceed 4096 bytes"
            ));
        }
        Ok(blob)
    }

    pub fn spawn(
        &mut self,
        default: Stdio,
        needs_stdin: bool,
    ) -> io::Result<(Process, StdioPipes)> {
        let stdin = self.stdin.take().unwrap_or(if needs_stdin { Stdio::Inherit } else { Stdio::Null });
        let stdout = self.stdout.take().unwrap_or(match default {
            Stdio::MakePipe => Stdio::MakePipe,
            Stdio::Null => Stdio::Null,
            _ => Stdio::Inherit,
        });
        let stderr = self.stderr.take().unwrap_or(match default {
            Stdio::MakePipe => Stdio::MakePipe,
            Stdio::Null => Stdio::Null,
            _ => Stdio::Inherit,
        });
        let (in_pipe, out_pipe, err_pipe) = (
            matches!(stdin, Stdio::MakePipe),
            matches!(stdout, Stdio::MakePipe),
            matches!(stderr, Stdio::MakePipe),
        );
        // Where the child stdout and stderr go, which the kernel applies
        // from its first instruction: a pipe, this process stream of
        // that name, or nowhere. Anything else goes into a pipe a relay
        // carries on. stderr sent to the stdout of this process follows the
        // child stdout while that goes there too.
        let (out, out_sink) = route_out(stdout)?;
        let (err, err_sink) = match stderr {
            Stdio::ParentStdout if out == ROUTE_PARENT => (STDERR_AS_STDOUT, None),
            Stdio::ParentStdout => (ROUTE_PIPE, Some(Sink::ParentStdout)),
            Stdio::ParentStderr => (ROUTE_PARENT, None),
            other => route_out(other)?,
        };
        let (input, in_source) = match stdin {
            // The child reads what this process reads, as a Unix child shares
            // the stdin of its parent.
            Stdio::Inherit => (STDIN_PARENT, None),
            Stdio::File(file) => (0, Some(Source::File(file))),
            Stdio::Pipe(pipe) if pipe.is_output() => (0, Some(Source::Child(pipe))),
            Stdio::Pipe(_) => {
                return Err(io::const_error!(
                    io::ErrorKind::InvalidInput,
                    "a child's stdin pipe cannot be read as another child's stdin"
                ));
            }
            Stdio::Unopened(what) => return Err(io::Error::new(io::ErrorKind::Unsupported, what)),
            // A pipe this side feeds, or nothing: the stdin of the child.
            Stdio::MakePipe | Stdio::Null | Stdio::ParentStdout | Stdio::ParentStderr => (0, None),
        };

        if !holds_spawn() {
            return Err(io::const_error!(
                io::ErrorKind::PermissionDenied,
                "this program does not hold ProcessSpawn"
            ));
        }
        let base = self.base();
        let read = |ext: &str| -> io::Result<Vec<u8>> {
            let mut p = base.clone().into_os_string();
            p.push(ext);
            crate::fs::read(&p)
        };
        let args = self.start_blob()?;
        // A signed program carries its certificate, manifest and trailer
        // beside it. One with no certificate is a program this machine built
        // (cargo build scripts and tests): with LocalSign it is vouched for
        // here and started in the local form, held to a file root; without,
        // it is not this process to start.
        let (elf, cert, manifest, trailer, requested) = match read(".nonos_id_cert.bin") {
            Ok(cert) => {
                (read(".elf")?, cert, read(".manifest.bin")?, read(".zk_trailer.bin")?, 0)
            }
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    && local_spawn::holds(local_spawn::LOCAL_SIGN) =>
            {
                let elf = match read(".elf") {
                    Ok(elf) => elf,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => crate::fs::read(&base)?,
                    Err(e) => return Err(e),
                };
                let caps = local_spawn::caps();
                let refused = |rc| errno(rc, "MkLocalSign refused the program");
                let trailer = local_spawn::tag(&elf, caps).map_err(refused)?;
                (elf, Vec::new(), self.file_root(), trailer, caps)
            }
            Err(e) => return Err(e),
        };
        let route = out | (err << STDERR_SHIFT) | input;
        let req = SpawnRequest {
            elf_ptr: elf.as_ptr() as u64,
            cert_ptr: cert.as_ptr() as u64,
            manifest_ptr: manifest.as_ptr() as u64,
            trailer_ptr: trailer.as_ptr() as u64,
            requested_caps: requested,
            args_ptr: args.as_ptr() as u64,
            elf_len: elf.len() as u32,
            cert_len: cert.len() as u32,
            manifest_len: manifest.len() as u32,
            trailer_len: trailer.len() as u32,
            args_len: args.len() as u32,
            reserved: route,
        };
        let rc = trap(N_MK_PROC_SPAWN, &req as *const SpawnRequest as u64, 0, 0);
        if rc < 0 {
            return Err(errno(rc, "MkProcSpawn refused the program"));
        }
        let pid = rc as u32;

        let mut process = Process { pid, status: None, relays: Vec::new() };
        let mut pipes = StdioPipes { stdin: None, stdout: None, stderr: None };
        if in_pipe {
            pipes.stdin = Some(ChildPipe::input(pid));
        } else if in_source.is_none() && input != STDIN_PARENT {
            close_input(pid);
        }
        if out_pipe {
            pipes.stdout = Some(ChildPipe::output(pid));
        }
        if err_pipe {
            pipes.stderr = Some(ChildPipe::error(pid));
        }
        let started = [
            out_sink.map(|to| (Source::Child(ChildPipe::output(pid)), to)),
            err_sink.map(|to| (Source::Child(ChildPipe::error(pid)), to)),
            in_source.map(|from| (from, Sink::Child(ChildPipe::input(pid)))),
        ];
        for (from, to) in started.into_iter().flatten() {
            match relay::start(from, to) {
                Ok(r) => process.relays.push(r),
                Err(e) => {
                    // A child with a stream nobody carries would block on it:
                    // it is ended, and the relays already started end with it.
                    process.kill()?;
                    return Err(e);
                }
            }
        }
        Ok((process, pipes))
    }
}

/// The route for the stdout of a child, or its stderr when that does not follow
/// stdout, and what a relay carries it on to when the kernel cannot.
fn route_out(to: Stdio) -> io::Result<(u32, Option<Sink>)> {
    Ok(match to {
        Stdio::MakePipe => (ROUTE_PIPE, None),
        Stdio::Null => (ROUTE_NULL, None),
        Stdio::Inherit | Stdio::ParentStdout => (ROUTE_PARENT, None),
        Stdio::ParentStderr => (ROUTE_PIPE, Some(Sink::ParentStderr)),
        Stdio::File(file) => (ROUTE_PIPE, Some(Sink::File(file))),
        Stdio::Pipe(pipe) if !pipe.is_output() => (ROUTE_PIPE, Some(Sink::Child(pipe))),
        Stdio::Pipe(_) => {
            return Err(io::const_error!(
                io::ErrorKind::InvalidInput,
                "a child's output pipe cannot be written as another child's output"
            ));
        }
        Stdio::Unopened(what) => return Err(io::Error::new(io::ErrorKind::Unsupported, what)),
    })
}

pub fn output(cmd: &mut Command) -> io::Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    let (mut process, mut pipes) = cmd.spawn(Stdio::MakePipe, false)?;
    drop(pipes.stdin.take());
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    match (pipes.stdout.take(), pipes.stderr.take()) {
        (Some(out), Some(err)) => read_output(out, &mut stdout, err, &mut stderr)?,
        (Some(mut out), None) => {
            out.read_to_end(&mut stdout)?;
        }
        (None, Some(mut err)) => {
            err.read_to_end(&mut stderr)?;
        }
        (None, None) => {}
    }
    let status = process.wait()?;
    Ok((status, stdout, stderr))
}

impl From<ChildPipe> for Stdio {
    fn from(pipe: ChildPipe) -> Stdio {
        Stdio::Pipe(pipe)
    }
}

impl From<crate::sys::pipe::Pipe> for Stdio {
    fn from(_pipe: crate::sys::pipe::Pipe) -> Stdio {
        Stdio::Unopened("NONOS has no io::pipe")
    }
}

impl From<io::Stdout> for Stdio {
    fn from(_: io::Stdout) -> Stdio {
        Stdio::ParentStdout
    }
}

impl From<io::Stderr> for Stdio {
    fn from(_: io::Stderr) -> Stdio {
        Stdio::ParentStderr
    }
}

impl From<File> for Stdio {
    fn from(file: File) -> Stdio {
        Stdio::File(file)
    }
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref cwd) = self.cwd {
            write!(f, "cd {cwd:?} && ")?;
        }
        for (key, value_opt) in self.get_envs() {
            if let Some(value) = value_opt {
                write!(f, "{}={value:?} ", key.to_string_lossy())?;
            }
        }
        write!(f, "{:?}", self.args[0])?;
        for arg in &self.args[1..] {
            write!(f, " {:?}", arg)?;
        }
        Ok(())
    }
}

////////////////////////////////////////////////////////////////////////////////
// Exit status
////////////////////////////////////////////////////////////////////////////////

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub struct ExitStatus(i32);

impl ExitStatus {
    pub fn exit_ok(&self) -> Result<(), ExitStatusError> {
        match NonZero::new(self.0) {
            None => Ok(()),
            Some(code) => Err(ExitStatusError(code)),
        }
    }

    pub fn code(&self) -> Option<i32> {
        Some(self.0)
    }
}

impl fmt::Display for ExitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "exit status: {}", self.0)
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct ExitStatusError(NonZero<i32>);

impl Into<ExitStatus> for ExitStatusError {
    fn into(self) -> ExitStatus {
        ExitStatus(self.0.get())
    }
}

impl ExitStatusError {
    pub fn code(self) -> Option<NonZero<i32>> {
        Some(self.0)
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct ExitCode(u8);

impl ExitCode {
    pub const SUCCESS: ExitCode = ExitCode(0);
    pub const FAILURE: ExitCode = ExitCode(1);

    pub fn as_i32(&self) -> i32 {
        self.0 as i32
    }
}

impl From<u8> for ExitCode {
    fn from(code: u8) -> Self {
        Self(code)
    }
}

////////////////////////////////////////////////////////////////////////////////
// Process
////////////////////////////////////////////////////////////////////////////////

pub struct Process {
    pid: u32,
    status: Option<ExitStatus>,
    /// The threads carrying streams the kernel could not route.
    relays: Vec<Relay>,
}

impl Process {
    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn kill(&mut self) -> io::Result<()> {
        if self.status.is_some() {
            return Ok(());
        }
        let rc = trap(N_MK_KILL, self.pid as u64, SIGKILL, 0);
        if rc < 0 && alive(self.pid) {
            return Err(errno(rc, "MkKill refused"));
        }
        Ok(())
    }

    fn poll(&mut self, timeout_ms: u64) -> io::Result<Option<ExitStatus>> {
        if let Some(status) = self.status {
            return Ok(Some(status));
        }
        let rc = trap(N_MK_WAIT, self.pid as u64, timeout_ms, 0);
        if rc == ETIMEDOUT {
            return Ok(None);
        }
        if rc == ECHILD {
            return Err(io::const_error!(io::ErrorKind::NotFound, "no such child"));
        }
        // The exit code itself, which a program may set negative too.
        let status = ExitStatus(rc as i32);
        self.status = Some(status);
        // Everything the child wrote reaches its file before the wait
        // returns, and an error carrying it is that of this wait.
        relay::join(&mut self.relays)?;
        let _ = io::stdout().flush();
        Ok(Some(status))
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        loop {
            if let Some(status) = self.poll(20)? {
                return Ok(status);
            }
        }
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.poll(0)
    }
}

fn alive(pid: u32) -> bool {
    trap(N_MK_PID_ALIVE, pid as u64, 0, 0) > 0
}

fn close_input(pid: u32) {
    let _ = trap(N_MK_PROC_INPUT, pid as u64, 0, 0);
}

////////////////////////////////////////////////////////////////////////////////
// Pipes
////////////////////////////////////////////////////////////////////////////////

pub struct ChildPipe {
    kind: PipeKind,
}

enum PipeKind {
    Input { pid: u32 },
    /// A child stdout (MkProcOutput) or stderr (MkProcError): `call` reads
    /// one queued message into `buf`.
    Output { pid: u32, call: i64, buf: Vec<u8>, at: usize, done: bool },
    Empty,
}

/// What one look at an output pipe found.
enum Fill {
    /// Bytes are buffered to be read.
    Ready,
    /// The stream has ended: the child is gone and nothing is left.
    Done,
    /// Nothing yet, and the child still runs.
    Pending,
}

impl ChildPipe {
    fn input(pid: u32) -> ChildPipe {
        ChildPipe { kind: PipeKind::Input { pid } }
    }

    fn output(pid: u32) -> ChildPipe {
        ChildPipe { kind: PipeKind::Output { pid, call: N_MK_PROC_OUTPUT, buf: Vec::new(), at: 0, done: false } }
    }

    /// A child stdout or stderr, read here; not its stdin.
    fn is_output(&self) -> bool {
        matches!(self.kind, PipeKind::Output { .. })
    }

    fn error(pid: u32) -> ChildPipe {
        ChildPipe { kind: PipeKind::Output { pid, call: N_MK_PROC_ERROR, buf: Vec::new(), at: 0, done: false } }
    }

    /// One look, without waiting: bytes buffered, the end of the stream, or
    /// nothing yet. Only an output pipe is ever asked.
    fn fill(&mut self) -> Fill {
        let PipeKind::Output { pid, call, buf, at, done } = &mut self.kind else {
            return Fill::Done;
        };
        if *at < buf.len() {
            return Fill::Ready;
        }
        if *done {
            return Fill::Done;
        }
        buf.resize(OUT_CHUNK, 0);
        let n = trap(*call, *pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
        *at = 0;
        if n > 0 {
            buf.truncate(n as usize);
            return Fill::Ready;
        }
        buf.clear();
        if n < 0 {
            *done = true;
            return Fill::Done;
        }
        // Nothing queued: the stream ends once the child is gone and a last
        // read after that finds nothing left.
        if alive(*pid) {
            return Fill::Pending;
        }
        buf.resize(OUT_CHUNK, 0);
        let n = trap(*call, *pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
        if n > 0 {
            buf.truncate(n as usize);
            return Fill::Ready;
        }
        buf.clear();
        *done = true;
        Fill::Done
    }

    /// Take what `fill` buffered, as much as `out` holds.
    fn take(&mut self, out: &mut [u8]) -> usize {
        let PipeKind::Output { buf, at, .. } = &mut self.kind else {
            return 0;
        };
        let n = out.len().min(buf.len() - *at);
        out[..n].copy_from_slice(&buf[*at..*at + n]);
        *at += n;
        n
    }

    /// Everything `fill` buffered, onto the end of `out`.
    fn take_all(&mut self, out: &mut Vec<u8>) {
        if let PipeKind::Output { buf, at, .. } = &mut self.kind {
            out.extend_from_slice(&buf[*at..]);
            *at = buf.len();
        }
    }

    pub fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        match self.kind {
            PipeKind::Output { .. } => {}
            PipeKind::Empty => return Ok(0),
            PipeKind::Input { .. } => {
                return Err(io::const_error!(io::ErrorKind::Unsupported, "a child's stdin is write only"));
            }
        }
        loop {
            match self.fill() {
                Fill::Ready => return Ok(self.take(out)),
                Fill::Done => return Ok(0),
                Fill::Pending => pause(),
            }
        }
    }

    pub fn read_buf(&mut self, mut cursor: BorrowedCursor<'_>) -> io::Result<()> {
        let n = self.read(cursor.ensure_init().init_mut())?;
        cursor.advance(n);
        Ok(())
    }

    pub fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        match bufs.iter_mut().find(|b| !b.is_empty()) {
            Some(b) => self.read(b),
            None => Ok(0),
        }
    }

    pub fn is_read_vectored(&self) -> bool {
        false
    }

    pub fn read_to_end(&mut self, out: &mut Vec<u8>) -> io::Result<usize> {
        let start = out.len();
        let mut chunk = [0u8; OUT_CHUNK];
        loop {
            let n = self.read(&mut chunk)?;
            if n == 0 {
                return Ok(out.len() - start);
            }
            out.extend_from_slice(&chunk[..n]);
        }
    }

    pub fn write(&self, data: &[u8]) -> io::Result<usize> {
        let PipeKind::Input { pid } = self.kind else {
            return Err(io::const_error!(io::ErrorKind::Unsupported, "a child's output is read only"));
        };
        if data.is_empty() {
            return Ok(0);
        }
        let n = data.len().min(IN_CHUNK);
        loop {
            let rc = trap(N_MK_PROC_INPUT, pid as u64, data.as_ptr() as u64, n as u64);
            if rc >= 0 {
                return Ok(n);
            }
            if rc != EBUSY {
                return Err(io::const_error!(io::ErrorKind::BrokenPipe, "the child's stdin is gone"));
            }
            if !alive(pid) {
                return Err(io::const_error!(io::ErrorKind::BrokenPipe, "the child has exited"));
            }
            pause();
        }
    }

    pub fn write_vectored(&self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        match bufs.iter().find(|b| !b.is_empty()) {
            Some(b) => self.write(b),
            None => Ok(0),
        }
    }

    pub fn is_write_vectored(&self) -> bool {
        false
    }
}

impl Drop for ChildPipe {
    fn drop(&mut self) {
        if let PipeKind::Input { pid } = mem::replace(&mut self.kind, PipeKind::Empty) {
            close_input(pid);
        }
    }
}

/// Both of the output pipes of a child to their ends, taking from whichever has
/// bytes. Reading one to its end first would leave the child blocked on the
/// other once that filled, and the read waiting on a child that never ends.
pub fn read_output(
    mut out: ChildPipe,
    stdout: &mut Vec<u8>,
    mut err: ChildPipe,
    stderr: &mut Vec<u8>,
) -> io::Result<()> {
    let (mut out_done, mut err_done) = (false, false);
    while !(out_done && err_done) {
        let mut moved = false;
        for (pipe, into, done) in [(&mut out, &mut *stdout, &mut out_done), (&mut err, &mut *stderr, &mut err_done)] {
            if *done {
                continue;
            }
            match pipe.fill() {
                Fill::Ready => {
                    pipe.take_all(into);
                    moved = true;
                }
                Fill::Done => *done = true,
                Fill::Pending => {}
            }
        }
        if !moved && !(out_done && err_done) {
            pause();
        }
    }
    Ok(())
}

pub struct CommandArgs<'a> {
    iter: crate::slice::Iter<'a, OsString>,
}

impl<'a> Iterator for CommandArgs<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.iter.next().map(|os| &**os)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a> ExactSizeIterator for CommandArgs<'a> {
    fn len(&self) -> usize {
        self.iter.len()
    }
    fn is_empty(&self) -> bool {
        self.iter.is_empty()
    }
}

impl<'a> fmt::Debug for CommandArgs<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter.clone()).finish()
    }
}
