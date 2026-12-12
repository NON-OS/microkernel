// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as the three documents capsule_market reads from outside: the
//! signed index, an entry document and a release document. Each is read or
//! refused, never a panic, and one read writes back to exactly its bytes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_marketplace_abi::{
    decode_entry_document, decode_index, decode_release_document, encode_entry_document,
    encode_index, encode_release_document, CURRENT_SCHEMA,
};

fuzz_target!(|b: &[u8]| {
    if let Ok(entry) = decode_entry_document(b) {
        assert_eq!(encode_entry_document(&entry), b, "entry document");
    }
    if let Ok(release) = decode_release_document(b) {
        assert_eq!(encode_release_document(&release).as_deref(), Some(b), "release document");
    }
    if let Ok(read) = decode_index(b) {
        // The signature always covers the very bytes read, whatever schema.
        assert!(b.starts_with(read.signed_bytes), "signed part is the input");
        // An older schema is read, but the encoder writes only the current one.
        if read.index.schema_version != CURRENT_SCHEMA {
            return;
        }
        let again = encode_index(&read.index).ok();
        assert_eq!(again.as_ref().map(|e| &e.blob[..]), Some(b), "index");
        assert_eq!(again.map(|e| e.signed_bytes), Some(read.signed_bytes.to_vec()), "signed part");
    }
});
