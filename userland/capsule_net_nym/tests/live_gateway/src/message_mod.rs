//! The message module of the capsule, its parts mounted public so the vectors
//! can reach what the capsule keeps to itself.

#[path = "../../../src/message/fragment.rs"]
pub mod fragment;
#[path = "../../../src/message/fragment_parse.rs"]
pub mod fragment_parse;
#[path = "../../../src/message/plaintext.rs"]
pub mod plaintext;
#[path = "../../../src/message/prepare.rs"]
pub mod prepare;
#[path = "../../../src/message/read.rs"]
pub mod read;
#[path = "../../../src/message/repliable.rs"]
pub mod repliable;
#[path = "../../../src/message/types.rs"]
pub mod types;

pub use fragment::{Fragment, UNLINKED_HEADER_LEN};
pub use fragment_parse::parse;
pub use plaintext::{ACK_OVERHEAD, FRAGMENT_PER_PACKET, PLAINTEXT_PER_PACKET};
pub use prepare::{prepare_built, Prepared};
pub use repliable::{pad_to_packets, repliable_data, unpad};
pub use types::{
    SENDER_TAG_SIZE, SURB_BASE_BYTES, SURB_KEY_ROTATION_UNKNOWN, TAG_DATA, TYPE_REPLIABLE,
};

/// A request with its reply blocks, split into packets: what the capsule
/// sends, built from the two calls it makes.
pub fn prepare(
    sender_tag: &[u8; SENDER_TAG_SIZE],
    reply_surbs: &[Vec<u8>],
    request: &[u8],
    set_id: i32,
) -> Option<Prepared> {
    prepare_built(repliable_data(sender_tag, reply_surbs, request), set_id)
}
