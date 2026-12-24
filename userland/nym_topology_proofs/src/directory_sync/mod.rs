// NONOS Operating System (AGPL-3.0-or-later)
//! The capsule's directory code that turns the validator's described nodes
//! into exits. The TLS fetch is the one piece that needs a network; its
//! stand-in here always fails, so a test can only pass through the parser.

pub mod api;
/// Whether the clock can judge a certificate (clock_tests).
#[path = "../../../capsule_net_nym/src/directory_sync/clock.rs"]
pub mod clock;
#[path = "../../../capsule_net_nym/src/directory_sync/described.rs"]
pub mod described;
#[path = "../../../capsule_net_nym/src/directory_sync/exit_address.rs"]
pub mod exit_address;
/// The reader of the directory's HTTP answer, as the capsule ships it.
#[path = "../../../capsule_net_nym/src/directory_sync/http"]
pub mod http {
    pub mod chunked;
    pub mod number;
    pub mod parse;
}
pub mod https;
/// Why a node list was not taken, in words (list_words_tests).
#[path = "../../../capsule_net_nym/src/directory_sync/list_words.rs"]
pub mod list_words;
pub mod live;
#[path = "../../../capsule_net_nym/src/directory_sync/requesters.rs"]
pub mod requesters;
/// Why a TLS session was refused, in words (tls_words_tests).
#[path = "../../../capsule_net_nym/src/directory_sync/tls_words.rs"]
pub mod tls_words;
