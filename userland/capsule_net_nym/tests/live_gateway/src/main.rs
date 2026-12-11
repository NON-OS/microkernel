extern crate alloc;
#[path = "../../../src/ack/mod.rs"]
mod ack;
#[path = "../../../src/directory_sync/api/mod.rs"]
mod api;
#[path = "crypto_shim.rs"]
mod crypto;
mod gateway_client;
#[path = "../../../src/json/mod.rs"]
mod json;
#[path = "message_mod.rs"]
mod message;
#[cfg(test)]
mod message_vectors;
mod oracle;
#[path = "payload_mod.rs"]
mod payload;
#[cfg(test)]
mod payload_vectors;
#[cfg(test)]
mod real_api;
#[path = "reply_mod.rs"]
mod reply;
#[cfg(test)]
mod reply_vectors;
#[path = "sphinx_mod.rs"]
mod sphinx_root;
#[path = "surb_mod.rs"]
mod surb;
#[cfg(test)]
mod surb_vectors;
#[path = "topology_shim.rs"]
mod topology;
use sphinx_root::sphinx;
mod live_wire;
mod loopback;
mod send;

use ed25519_dalek::SigningKey;
use gateway_client::handshake::{run_handshake, Identity};
use live_wire::{claim_bandwidth, LiveWire};
use loopback::loopback;
use rand::RngCore;
use tungstenite::connect;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(|s| s.as_str()) == Some("oracle") {
        // Every route length the capsule can build, checked against the real
        // implementation before any of it is trusted on a live network.
        let mut all = true;
        for hops in 1..=5 {
            all &= oracle::run(hops);
        }
        all &= oracle::check_surb();
        if let Some(dir) = a.get(2) {
            all &= oracle::dump_message(dir);
            all &= oracle::dump_payload(dir);
        }
        println!(
            "\n{}",
            if all {
                "*** every route verified against the reference ***"
            } else {
                "*** the reference rejected at least one route ***"
            }
        );
        return;
    }
    let (host, gw_b58) = (&a[1], &a[2]);
    let gw_identity: [u8; 32] =
        bs58::decode(gw_b58).into_vec().expect("b58").try_into().expect("32 bytes");

    let mut seed = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut seed);
    let own_public = SigningKey::from_bytes(&seed).verifying_key().to_bytes();

    println!("gateway {}  identity {}", host, &gw_b58[..12]);
    let (sock, resp) = connect(format!("ws://{}", host)).expect("ws connect");
    println!("websocket connected, http {}", resp.status());

    let mut wire = LiveWire(sock);
    let id = Identity { own_seed: &seed, own_public: &own_public, gateway_public: &gw_identity };

    // The committed run_handshake drives the whole exchange.
    match run_handshake(&mut wire, &id, 3) {
        Ok(key) => {
            println!("registered, shared key derived");
            claim_bandwidth(&mut wire);
            if a.len() > 3 {
                loopback(&mut wire, &key, &own_public, &a[3]);
            } else {
                println!("\n*** run_handshake() COMPLETED: gateway accepted registration ***");
            }
        }
        Err(e) => println!("\nhandshake failed: {:?}", e),
    }
}
