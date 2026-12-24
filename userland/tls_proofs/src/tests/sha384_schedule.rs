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

//! The key schedule over SHA-384, as TLS_AES_256_GCM_SHA384 runs it:
//! HMAC-SHA-384 against RFC 4231, HKDF-SHA-384 and HKDF-Expand-Label
//! against what OpenSSL 3's HKDF and TLS13-KDF derive from the same input,
//! and the schedule's secrets the hash's length, its keys the cipher's.

use crate::digest::Hash;

fn hex(s: &str) -> Vec<u8> {
    let s: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn hmac_sha384_and_sha256_match_rfc_4231_case_2() {
    let data: &[u8] = b"what do ya want for nothing?";
    let t384 = crate::hmac::tag(Hash::Sha384, b"Jefe", &[&data[..9], &data[9..]]).unwrap();
    assert_eq!(
        &*t384,
        &hex(concat!(
            "af45d2e376484031617f78d2b58a6b1b9c7ef464f5a01b47e42ec3736322445e",
            "8e2240ca5e69e2c78b3239ecfab21649"
        ))[..]
    );
    let t256 = crate::hmac::tag(Hash::Sha256, b"Jefe", &[data]).unwrap();
    let want = hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    assert_eq!(&*t256, &want[..]);
    assert!(crate::hmac::verify(Hash::Sha384, b"Jefe", &[data], &t384));
    assert!(!crate::hmac::verify(Hash::Sha384, b"Jefe", &[data], &t256));
}

#[test]
fn hkdf_sha384_matches_openssl() {
    let ikm = [0x0bu8; 22];
    let salt = hex("000102030405060708090a0b0c");
    let info = hex("f0f1f2f3f4f5f6f7f8f9");
    let mut prk = [0u8; 48];
    assert!(crate::hkdf::extract(Hash::Sha384, &salt, &ikm, &mut prk));
    assert_eq!(
        prk.to_vec(),
        hex(concat!(
            "704b39990779ce1dc548052c7dc39f303570dd13fb39f7acc564680bef80e8de",
            "c70ee9a7e1f3e293ef68eceb072a5ade"
        ))
    );
    let mut okm = [0u8; 70];
    assert!(crate::hkdf::expand(Hash::Sha384, &prk, &info, &mut okm));
    assert_eq!(
        okm.to_vec(),
        hex(concat!(
            "9b5097a86038b805309076a44b3a9f38063e25b516dcbf369f394cfab43685f7",
            "48b6457763e4f0204fc5d95d1da3e62587b22eb8943d0fab6bb631a2fe9df1a6",
            "8c6ce5d56116"
        ))
    );
    // The wrong length for the hash is refused, not cut or padded.
    assert!(!crate::hkdf::extract(Hash::Sha384, &salt, &ikm, &mut [0u8; 32]));
}

#[test]
fn expand_label_over_sha384_matches_openssl_tls13_kdf() {
    let base = [0x11u8; 48];
    let mut out = [0u8; 48];
    assert!(crate::expand_label::expand_label(
        Hash::Sha384,
        &base,
        b"c hs traffic",
        &[0x22; 48],
        &mut out
    ));
    assert_eq!(
        out.to_vec(),
        hex(concat!(
            "c35d6bb97e3e93a8fa9dfb3a7ad11b89f1698a9b4329134de5b083df2c29a53e",
            "4700cd30e23540201f3d3ddca51a8473"
        ))
    );
    let secret = [0x33u8; 48];
    let mut key = [0u8; 32];
    assert!(crate::schedule::key(Hash::Sha384, &secret, 0x1302, &mut key));
    assert_eq!(
        key.to_vec(),
        hex("18025705c83037f037fcedcb9ba83ec21d657c02e716d703a0ae66a8a60eac81")
    );
    let mut iv = [0u8; 12];
    assert!(crate::schedule::iv(Hash::Sha384, &secret, &mut iv));
    assert_eq!(iv.to_vec(), hex("3d557e700f645fb9f6ab3941"));
    let fk = crate::finished_key::finished_key(Hash::Sha384, &secret).unwrap();
    assert_eq!(
        &*fk,
        &hex(concat!(
            "18058876d627df0c3a2a0e735e3a89a80bda68c4ee5f7480f087c602a9d5215c",
            "15a450bda981c8c879e2710ac7d2d0eb"
        ))[..]
    );
}

#[test]
fn the_suite_names_its_hash_and_the_schedule_keeps_its_lengths() {
    assert_eq!(Hash::of(0x1302), Hash::Sha384);
    assert_eq!(Hash::of(0x1301), Hash::Sha256);
    assert_eq!(Hash::of(0x1303), Hash::Sha256);
    use sha2::Digest as _;
    assert_eq!(&*Hash::Sha384.empty(), &sha2::Sha384::digest([])[..]);
    assert_eq!(&*Hash::Sha256.empty(), &sha2::Sha256::digest([])[..]);
    let (shared, th) = ([5u8; 32], [6u8; 48]);
    let keys = crate::schedule::handshake_keys(&shared, &th, 0x1302).expect("keys");
    assert_eq!(keys.handshake_secret().len(), 48);
    assert_eq!(keys.client_secret().len(), 48);
    assert_ne!(keys.client_secret(), keys.server_secret());
    assert!(keys.client_key.iter().any(|b| *b != 0), "a 32-byte AES-256 key");
    // A SHA-256 suite's transcript hash is the wrong length for this one.
    assert!(crate::schedule::handshake_keys(&shared, &th[..32], 0x1302).is_none());
    let app = crate::app_keys::app_keys(&keys, &th).expect("application keys");
    assert_eq!(app.client_secret().len(), 48);
    let fin = crate::client_finished::client_finished(&keys, &th).expect("sealed");
    let open = crate::record_open::open(0x1302, &keys.client_key, &keys.client_iv, 0, &fin);
    let plain = open.expect("opens");
    let (inner, kind) = crate::inner_plain::split(&plain).expect("inner");
    assert_eq!((kind, &inner[..4]), (22, &[20, 0, 0, 48][..]), "a 48-byte Finished");
}

// Every suite is sealed and opened by its own cipher; one no arm names, by
// none. Before, any suite but AES-128-GCM was taken for ChaCha20-Poly1305.
#[test]
fn each_suite_seals_by_its_own_cipher_and_an_unknown_one_by_none() {
    let (key, iv) = ([9u8; 32], [3u8; 12]);
    let mut sealed = Vec::new();
    for suite in [0x1301, 0x1302, 0x1303] {
        let r = crate::record_seal::seal(suite, &key, &iv, 0, 23, b"body").expect("seals");
        assert_eq!(
            crate::record_open::open(suite, &key, &iv, 0, &r).expect("opens")[..4],
            *b"body"
        );
        sealed.push(r);
    }
    assert!(sealed[0] != sealed[1] && sealed[1] != sealed[2] && sealed[0] != sealed[2]);
    assert!(crate::record_open::open(0x1303, &key, &iv, 0, &sealed[1]).is_none());
    for unknown in [0x1304, 0x1305, 0xc02f, 0] {
        assert!(crate::record_seal::seal(unknown, &key, &iv, 0, 23, b"body").is_none());
        assert!(crate::record_open::open(unknown, &key, &iv, 0, &sealed[2]).is_none());
    }
}
