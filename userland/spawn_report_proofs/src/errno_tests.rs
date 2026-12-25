// NONOS Operating System (AGPL-3.0-or-later)
//! What a program that starts another is told when the start fails, through
//! the kernel's own errno maps (proc_spawn/errno.rs for MkProcSpawn,
//! capsule_load/errno.rs for the capsule load). With no memory for the
//! capability table of the new process the answer is ENOMEM; every other
//! refusal answers what it answered before, the refusals of authority
//! EACCES among them. Every spawn error is listed (a new one does not build
//! here until it is), and the no-memory refusal of the table is wired from
//! where it is made to where the map reads it.

use crate::kernel_core::process_spawn::capsule_spawn::{LoadError, SpawnError};
use crate::process::core::start_env::EnvRefused;
use crate::security::capsule_manifest::ManifestVerifyError;
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::syscall::microkernel::capsule_load::load_errno;
use crate::syscall::microkernel::errnos::*;
use crate::syscall::microkernel::proc_spawn::spawn_errno as errno;

const ENOEXEC: i64 = -8;

/// Every spawn error, each with what MkProcSpawn and the capsule load
/// answer it. The match lists them all, so one added fails to build here.
fn answers(e: SpawnError) -> (i64, i64) {
    use SpawnError::*;
    match e {
        NoMemory => (ERRNO_NOMEM, ERRNO_NOMEM),
        Argv => (ERRNO_INVAL, ERRNO_INVAL),
        Killed => (ERRNO_SRCH, ERRNO_SRCH),
        ElfLoad => (ENOEXEC, ERRNO_ACCES),
        EndpointCollision => (ERRNO_ACCES, ERRNO_EXIST),
        #[cfg(feature = "nonos-staged-load")]
        ParentEnded => (ERRNO_ACCES, ERRNO_PERM),
        FeatureDisabled
        | ProcessCreation
        | AddressSpace
        | InboxName
        | NonosIdCertRejected(_)
        | ManifestRejected(_)
        | AttestationRejected
        | ProfileRefused
        | ImageCeiling
        | NoPeerList
        | ToolNamespace
        | WorkbenchStopped
        | StartHeader => (ERRNO_ACCES, ERRNO_ACCES),
    }
}

const ALL: &[SpawnError] = &[
    SpawnError::FeatureDisabled,
    SpawnError::ElfLoad,
    SpawnError::ProcessCreation,
    SpawnError::NoMemory,
    SpawnError::AddressSpace,
    SpawnError::EndpointCollision,
    SpawnError::InboxName,
    SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy),
    SpawnError::ManifestRejected(ManifestVerifyError::PayloadHash),
    SpawnError::AttestationRejected,
    SpawnError::ProfileRefused,
    SpawnError::ImageCeiling,
    SpawnError::NoPeerList,
    SpawnError::ToolNamespace,
    SpawnError::Killed,
    SpawnError::WorkbenchStopped,
    SpawnError::StartHeader,
    SpawnError::Argv,
    #[cfg(feature = "nonos-staged-load")]
    SpawnError::ParentEnded,
];

#[test]
fn no_memory_for_the_table_answers_enomem() {
    let e = LoadError::Spawn(SpawnError::NoMemory);
    assert_eq!(errno(e), ERRNO_NOMEM, "MkProcSpawn");
    assert_eq!(load_errno(e), ERRNO_NOMEM, "capsule load");
}

#[test]
fn every_other_spawn_error_answers_as_before() {
    for &e in ALL {
        let (spawn, load) = answers(e);
        assert_eq!(errno(LoadError::Spawn(e)), spawn, "MkProcSpawn {e:?}");
        assert_eq!(load_errno(LoadError::Spawn(e)), load, "capsule load {e:?}");
    }
    // A create refused for any reason but memory is still EACCES.
    assert_eq!(errno(LoadError::Spawn(SpawnError::ProcessCreation)), ERRNO_ACCES);
    assert_eq!(load_errno(LoadError::Spawn(SpawnError::ProcessCreation)), ERRNO_ACCES);
}

#[test]
fn the_refusals_before_a_spawn_answer_as_before() {
    use LoadError::*;
    let rows: &[(LoadError, i64, i64)] = &[
        (Manifest, ERRNO_INVAL, ERRNO_INVAL),
        (EmptyImage, ERRNO_INVAL, ERRNO_INVAL),
        (FileRoot, ERRNO_INVAL, ERRNO_INVAL),
        (Args, ERRNO_INVAL, ERRNO_INVAL),
        (ReservedName, ERRNO_PERM, ERRNO_PERM),
        (BeyondParent, ERRNO_PERM, ERRNO_PERM),
        (BeyondCeiling, ERRNO_PERM, ERRNO_PERM),
        (Busy, ERRNO_BUSY, ERRNO_BUSY),
        (Limit, ERRNO_AGAIN, ERRNO_AGAIN),
        (CopyEndpoint, ERRNO_NOTSUP, ERRNO_PERM),
        (TrustAnchor, ERRNO_ACCES, ERRNO_ACCES),
        (NotLocalBuild, ERRNO_ACCES, ERRNO_ACCES),
        (NotAdmittedCopy, ERRNO_ACCES, ERRNO_ACCES),
        (StartEnv(EnvRefused::Malformed), -22, -22),
        (StartEnv(EnvRefused::TooBig), -7, -7),
    ];
    for &(e, spawn, load) in rows {
        assert_eq!(errno(e), spawn, "MkProcSpawn {e:?}");
        assert_eq!(load_errno(e), load, "capsule load {e:?}");
    }
}

/// The refusal is made where the table could not open, and kept to the map
/// on every install form; the other create refusals are left as they were.
#[test]
fn the_no_memory_refusal_reaches_the_map_on_every_install_form() {
    use crate::source::code as read;
    let held = read("../../src/capabilities/held.rs");
    crate::source::order(
        &held,
        &["pub fn open_process(", "room_open(held, pid, OPEN_SLOTS)", "return false;"],
    );
    let enter = read("../../src/process/core/table/enter.rs");
    crate::source::order(
        &enter,
        &[
            "pub(crate) enum Refused {",
            "NoMemory,",
            "Create(&'static str),",
            "Refused::NoMemory => \"no memory for the capability table\",",
        ],
    );
    let create = read("../../src/process/core/table/create.rs");
    crate::source::order(
        &create,
        &[
            "crate::capabilities::held::open_process(pid, key, caps)",
            ".ok_or_else(|| no_table(pid))?;",
            "fn no_table(pid: Pid) -> Refused {",
            "Refused::NoMemory",
        ],
    );
    let live =
        read("../../src/kernel_core/process_spawn/capsule_spawn/runner/install/parent_live.rs");
    crate::source::order(
        &live,
        &[
            "pub(super) fn refused(why: Refused) -> SpawnError {",
            "Refused::NoMemory => SpawnError::NoMemory,",
            "Refused::Create(_) => SpawnError::ProcessCreation,",
            "pub(super) fn unmade(why: Refused) -> SpawnError {",
            "Refused::NoMemory => SpawnError::NoMemory,",
            "_ => SpawnError::ProcessCreation,",
        ],
    );
    crate::source::order(
        &read("../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"),
        &["match create_installing(", "return Err(super::parent_live::refused(why));"],
    );
    for form in [
        read("../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local.rs"),
        read("../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs"),
    ] {
        crate::source::order(
            &form,
            &["create_installing", ".map_err(super::parent_live::unmade)?;"],
        );
    }
}
