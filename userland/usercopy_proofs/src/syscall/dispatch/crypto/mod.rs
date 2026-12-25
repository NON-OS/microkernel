// NONOS Operating System (AGPL-3.0-or-later)
//! The user copies of the crypto calls as they ship, the readers every one of
//! those calls takes its arguments through, and a view for the tests.

#[path = "../../../../../../src/syscall/dispatch/crypto/aead/mod.rs"]
pub mod aead;
#[path = "../../../../../../src/syscall/dispatch/crypto/aead/copy.rs"]
mod aead_copy;
#[path = "../../../../../../src/syscall/dispatch/crypto/error.rs"]
mod error;
#[path = "../../../../../../src/syscall/dispatch/crypto/primitives/mod.rs"]
pub mod primitives;
#[path = "../../../../../../src/syscall/dispatch/crypto/primitives/copy.rs"]
mod primitives_copy;

/// The 32 bytes at `ptr` through each of the two array readers: they must
/// agree as to whether it reads, and each answers a copy.
pub fn read_array32(ptr: u64) -> [Result<[u8; 32], i64>; 2] {
    [
        primitives_copy::read_array::<32>(ptr).map_err(|e| e.value),
        aead_copy::read_array::<32>(ptr).map_err(|e| e.value),
    ]
}

/// The `len` bytes at `ptr`, at most `max`, through each vector reader.
pub fn read_vec(ptr: u64, len: u64, max: usize) -> [Result<Vec<u8>, i64>; 2] {
    [
        primitives_copy::read_vec(ptr, len, max).map_err(|e| e.value),
        aead_copy::read_vec(ptr, len, max).map_err(|e| e.value),
    ]
}

/// `bytes` to `ptr` through each result writer; the values they answer.
pub fn write(ptr: u64, bytes: &[u8]) -> [i64; 2] {
    [primitives_copy::write(ptr, bytes).value, aead_copy::write_result(ptr, bytes).value]
}

/// What an array reader answered, and the wipes it made: how many, the
/// last one's length, and whether each then read all zero.
pub type Answered = (Result<[u8; 32], i64>, (usize, usize, bool));

/// The wipes each array reader makes as it refuses a read of 32 bytes at
/// `ptr`, the array reader of primitives first, then that of aead.
pub fn wipes_of_a_refused_read(ptr: u64) -> [Answered; 2] {
    crate::crypto::take_wipes();
    let p = primitives_copy::read_array::<32>(ptr).map_err(|e| e.value);
    let pw = crate::crypto::take_wipes();
    let a = aead_copy::read_array::<32>(ptr).map_err(|e| e.value);
    let aw = crate::crypto::take_wipes();
    [(p, pw), (a, aw)]
}

/// What a vector reader answered, by the length it read, and the wipes it
/// made: how many, the last one's length, and whether each read all zero.
pub type AnsweredVec = (Result<usize, i64>, (usize, usize, bool));

/// The wipes each vector reader makes as it reads `len` bytes at `ptr`, at
/// most `max`, the reader of primitives first, then that of aead; `arm`
/// runs before each read.
pub fn wipes_of_a_vec_read(ptr: u64, len: u64, max: usize, arm: &dyn Fn()) -> [AnsweredVec; 2] {
    arm();
    crate::crypto::take_wipes();
    let p = primitives_copy::read_vec(ptr, len, max).map(|v| v.len()).map_err(|e| e.value);
    let pw = crate::crypto::take_wipes();
    arm();
    let a = aead_copy::read_vec(ptr, len, max).map(|v| v.len()).map_err(|e| e.value);
    let aw = crate::crypto::take_wipes();
    [(p, pw), (a, aw)]
}
