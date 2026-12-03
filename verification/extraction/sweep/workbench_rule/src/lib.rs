// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root mirroring `src/security/workbench/rule`.
//!
//! The workbench's decisions, lowered to Lean so the refinement against
//! `formal/Formal/Workbench.lean` is about the code that runs. The forwarding
//! functions below exist because a Charon entry point names a crate-root item;
//! they add no logic, and the refinement proves each one is its function.

#[path = "../../../../../src/security/workbench/rule/mod.rs"]
pub mod rule;

pub use rule::label::SpawnLabel;
pub use rule::trailer::TrailerKind;

pub fn spawn_label(
    caller: Option<u64>,
    behalf: Option<u64>,
    launch: Option<u64>,
    by_shell: bool,
) -> SpawnLabel {
    rule::label::spawn_label(caller, behalf, launch, by_shell)
}

pub fn role_word(workbench_role: bool, requested: u64) -> u64 {
    rule::caps::role_word(workbench_role, requested)
}

pub fn member_caps(requested: u64, ceiling: u64, grants: u64) -> u64 {
    rule::caps::member_caps(requested, ceiling, grants)
}

pub fn may_send(
    sender: Option<u64>,
    receiver: Option<u64>,
    receiver_allowed: bool,
    receiver_revoked: bool,
) -> bool {
    rule::send::may_send(sender, receiver, receiver_allowed, receiver_revoked)
}

pub fn deliverable(stamped: u64, current: u64) -> bool {
    rule::send::deliverable(stamped, current)
}

pub fn needs_mark(owner: Option<u64>) -> bool {
    rule::mark::needs_mark(owner)
}

pub fn trailer_kind(trailer: &[u8]) -> TrailerKind {
    rule::trailer::trailer_kind(trailer)
}

pub use rule::record::{Record, Refusal};

pub fn record_grant(r: Record, grants: u64, grantable: u64) -> Result<Record, Refusal> {
    rule::record::grant(r, grants, grantable)
}

pub fn record_allow(r: Record, port: u32) -> Result<Record, Refusal> {
    rule::record::allow(r, port)
}

pub fn record_allows(r: Record, port: u32) -> bool {
    rule::record::allows(&r, port)
}

pub fn record_revoke(r: Record) -> Record {
    rule::record::revoke(r)
}

pub fn record_pause(r: Record) -> Record {
    rule::record::pause(r)
}

pub fn record_resume(r: Record) -> Result<Record, Refusal> {
    rule::record::resume(r)
}

pub fn spawn_word(workbench_role: bool, requested: u64, member_grants: Option<u64>) -> u64 {
    rule::caps::spawn_word(workbench_role, requested, member_grants)
}

pub fn record_admits_members(r: &rule::record::Record) -> bool {
    rule::record::admits_members(r)
}

pub fn may_reach(
    from: Option<u64>,
    to: Option<u64>,
    from_record: Option<&Record>,
    to_record: Option<&Record>,
    ports: &[u32],
) -> bool {
    rule::send::may_reach(from, to, from_record, to_record, ports)
}

pub fn record_grant_cred(r: Record, host: [u8; 32]) -> Result<Record, Refusal> {
    rule::record::grant_cred(r, host)
}

pub fn record_cred_granted(r: &Record, host: &[u8; 32]) -> bool {
    rule::record::cred_granted(r, host)
}

pub fn normal_host(raw: &[u8], out: &mut [u8; rule::host::MAX_HOST]) -> Option<usize> {
    rule::host::normal_host(raw, out)
}

pub use rule::answer::{Entry, Step};

pub fn answer_take(kind: u16, code: u32, asking: bool, held: u16) -> (bool, u16) {
    rule::answer::take(kind, code, asking, held)
}

pub fn answer_edit(e: Entry, code: u32) -> Step {
    rule::answer::edit(e, code)
}

pub fn answer_agrees(e: Entry, code: u32) -> bool {
    rule::answer::agrees(e, code)
}

pub fn answer_wait_ms(misses: u32) -> u64 {
    rule::answer::wait_ms(misses)
}

pub fn answer_code_of(draw: u32) -> u32 {
    rule::answer::code_of(draw)
}

pub use rule::answer::Route;

pub fn answer_route(trusted: bool, kind: u16, code: u32, asking: bool, held: u16) -> (Route, u16) {
    rule::answer::route(trusted, kind, code, asking, held)
}

pub fn answer_lapsed(now: u64, ends: u64) -> bool {
    rule::answer::lapsed(now, ends)
}
