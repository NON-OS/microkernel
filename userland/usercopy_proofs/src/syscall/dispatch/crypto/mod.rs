// NONOS Operating System (AGPL-3.0-or-later)
//! The user copies of the crypto calls as they ship, the readers every one of
//! those calls takes its arguments through, and a view for the tests.

#[path = "../../../../../../src/syscall/dispatch/crypto/aead/copy.rs"]
mod aead_copy;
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
