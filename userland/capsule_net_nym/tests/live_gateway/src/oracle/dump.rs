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

//! The message and one packet payload the capsule would send, written out
//! for the code of Nym to read.

use sphinx_packet::crypto::PublicKey;

use super::fixture::{address, random_secret};

/// Write out the message this capsule would send, fragment by fragment.
///
/// Every layer below this has been checked against the reference in
/// isolation, and each one passes. What has never been read by Nym
/// code is the message itself: the thing the exit actually parses before it
/// decides whether to answer. Dumping it lets that parser say what is wrong.
pub fn dump_message(dir: &str) -> bool {
    use crate::message::prepare;
    use crate::surb::{build_surb, surb_bytes};

    let hops: Vec<crate::sphinx::node::Node> = (0..4)
        .map(|i| crate::sphinx::node::Node {
            address: address(i as u8),
            pub_key: PublicKey::from(&random_secret()).to_bytes(),
        })
        .collect();
    let delays = vec![[0u8; 8]; hops.len()];
    let mut surbs = Vec::new();
    for _ in 0..8 {
        match build_surb(&hops, &delays, &[9u8; 32]) {
            Ok(surb) => surbs.push(surb_bytes(&surb)),
            Err(e) => {
                println!("  build_surb failed: {e:?}");
                return false;
            }
        }
    }
    let request = b"\x03\x00\x00\x00\x00\x00\x00\x00\x01\x00\x10icanhazip.com:80";
    let Some(prepared) = prepare(&[7u8; 16], &surbs, request, 0x1234) else {
        println!("  prepare refused the message");
        return false;
    };
    for (i, fragment) in prepared.fragments.iter().enumerate() {
        let path = format!("{dir}/fragment-{i}.bin");
        if std::fs::write(&path, fragment).is_err() {
            println!("  could not write {path}");
            return false;
        }
    }
    println!("  wrote {} fragments to {dir}", prepared.fragments.len());
    true
}

/// Write out one packet payload, with the secret of the recipient alongside it.
///
/// This is the last link nothing has checked: the recipient derives the key
/// for the fragment of net.nym by repeating a Diffie-Hellman with the public half
/// net.nym sends, then a KDF over the result. If any of that disagrees, it
/// decrypts the fragment into noise and drops the message, and still returns the
/// acknowledgement, because the acknowledgement is read out of the payload
/// in the clear before any of this happens.
pub fn dump_payload(dir: &str) -> bool {
    use crate::payload::build_payload;

    let recipient_secret = random_secret();
    let recipient_public = PublicKey::from(&recipient_secret);

    // The ack occupies a fixed span the recipient skips over; its contents do
    // not take part in the encryption, so a marker pattern is enough.
    // Any fixed span will do: the ack takes no part in the encryption, and
    // the reference is told where it ends.
    let ack = vec![0xABu8; 418];
    let fragment = b"the fragment the recipient must recover unchanged".to_vec();

    let payload = match build_payload(&ack, &recipient_public.to_bytes(), &fragment) {
        Ok(payload) => payload,
        Err(e) => {
            println!("  our build_payload failed: {e:?}");
            return false;
        }
    };
    let ok = std::fs::write(format!("{dir}/recipient-secret.bin"), recipient_secret.to_bytes())
        .is_ok()
        && std::fs::write(format!("{dir}/payload.bin"), &payload).is_ok()
        && std::fs::write(format!("{dir}/fragment-plain.bin"), &fragment).is_ok()
        && std::fs::write(format!("{dir}/ack-len.txt"), ack.len().to_string()).is_ok();
    if !ok {
        println!("  could not write the payload files");
        return false;
    }
    println!("  wrote a {} byte payload for the reference to open", payload.len());
    true
}
