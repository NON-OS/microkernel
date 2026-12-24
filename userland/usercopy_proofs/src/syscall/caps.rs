// NONOS Operating System (AGPL-3.0-or-later)
//! The rights of the caller, as a call asks for them: each thread holds
//! StoreWrite, UserFiles, StreamImport and the rights of both drive roles unless a test
//! takes them, and the capability bits a test gives it, none at first.

use std::cell::Cell;

thread_local! {
    static STORE_WRITE: Cell<bool> = const { Cell::new(true) };
    static DRIVE_ROLES: Cell<u8> = const { Cell::new(0b110) };
    static USER_FILES: Cell<bool> = const { Cell::new(true) };
    static STREAM_IMPORT: Cell<bool> = const { Cell::new(true) };
    static PERMISSIONS: Cell<u64> = const { Cell::new(0) };
}

pub struct Caps {
    /// The capability bits held, as `capabilities::caps_to_bits` reads them.
    pub permissions: u64,
}

impl Caps {
    pub fn can_store_write(&self) -> bool {
        STORE_WRITE.with(Cell::get)
    }

    pub fn can_drive_role(&self, role: u8) -> bool {
        role < 8 && DRIVE_ROLES.with(Cell::get) & (1 << role) != 0
    }

    pub fn can_user_files(&self) -> bool {
        USER_FILES.with(Cell::get)
    }

    pub fn can_stream_import(&self) -> bool {
        STREAM_IMPORT.with(Cell::get)
    }
}

pub fn current_caps_or_default() -> Caps {
    Caps { permissions: PERMISSIONS.with(Cell::get) }
}

/// Give this thread StoreWrite, or take it away.
pub fn hold_store_write(on: bool) {
    STORE_WRITE.with(|s| s.set(on));
}

/// The drive roles this thread may read, one bit a role.
pub fn hold_drive_roles(bits: u8) {
    DRIVE_ROLES.with(|d| d.set(bits));
}

/// Give this thread UserFiles, or take it away.
pub fn hold_user_files(on: bool) {
    USER_FILES.with(|u| u.set(on));
}

/// The capability bits this thread holds.
pub fn hold_permissions(bits: u64) {
    PERMISSIONS.with(|p| p.set(bits));
}

/// Give this thread StreamImport, or take it away.
pub fn hold_stream_import(on: bool) {
    STREAM_IMPORT.with(|u| u.set(on));
}
