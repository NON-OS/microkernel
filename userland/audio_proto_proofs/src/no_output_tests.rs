// NONOS Operating System (AGPL-3.0-or-later)
//! Audio with nothing to play it on. With no driver, a tone, PCM block,
//! feed or stop is no device, not a malformed request. A stream fed while
//! the driver's stream stays stopped and the output says it cannot play
//! fills its ring, and the next feed is no device: the player stops waiting
//! and shows why, in a bounded number of feeds. A driver still coming up
//! is waited on as before, and the output is asked only once the ring is
//! full and stopped. The player turns a feed's no device into the output's
//! own words, as it does for an open.

use crate::server::proto::{E_AGAIN, E_INVAL, E_NODEV, E_OK};
use crate::server::proto::{OP_CLOSE, OP_FEED_PCM, OP_PAUSE, OP_PLAY_PCM, OP_PLAY_TONE};
use crate::server::proto::{OP_RESUME, OP_STOP};
use crate::server::proto::{OUTPUT_NOT_ANSWERING, OUTPUT_NO_DEVICE, OUTPUT_READY};
use crate::server::pump_rule::NO_ANSWER;
use crate::server::refuse_rule::{feed_status, forward_status, may_play, no_sink_status};
use crate::server::streams::StreamTable;

const PLAYER: &str = include_str!("../../capsule_audio_player/src/audio_client/call.rs");
const OWNER: u32 = 7;

#[test]
fn with_no_driver_what_plays_is_no_device_and_the_rest_invalid() {
    for op in [OP_PLAY_TONE, OP_PLAY_PCM, OP_FEED_PCM, OP_STOP] {
        assert_eq!(no_sink_status(op), E_NODEV, "op {op}");
    }
    for op in [OP_PAUSE, OP_RESUME, OP_CLOSE, 0, 0xFFFF] {
        assert_eq!(no_sink_status(op), E_INVAL, "op {op}: names nothing that plays");
    }
    let dispatch = include_str!("../../capsule_audio/src/server/dispatch.rs");
    assert!(dispatch.contains("op => proto::encode_reply(&req, no_sink_status(op), tx),"));
    assert!(dispatch.contains(
        "proto::OP_STREAM_OPEN => proto::encode_open_reply(&req, proto::E_NODEV, 0, tx),"
    ));
}

#[test]
fn a_feed_is_no_device_only_with_its_ring_full_the_driver_stopped_and_no_output() {
    let asked = core::cell::Cell::new(0);
    let ask = |code| {
        asked.set(asked.get() + 1);
        code
    };
    assert_eq!(feed_status(E_AGAIN, false, || ask(OUTPUT_NO_DEVICE)), E_NODEV);
    assert_eq!(feed_status(E_AGAIN, false, || ask(OUTPUT_READY)), E_AGAIN, "it may yet start");
    assert_eq!(feed_status(E_AGAIN, false, || ask(OUTPUT_NOT_ANSWERING)), E_AGAIN, "coming up");
    assert_eq!(asked.get(), 3);
    assert_eq!(feed_status(E_AGAIN, true, || ask(OUTPUT_NO_DEVICE)), E_AGAIN, "it drains");
    assert_eq!(feed_status(E_OK, false, || ask(OUTPUT_NO_DEVICE)), E_OK, "room in the ring");
    assert_eq!(feed_status(E_INVAL, false, || ask(OUTPUT_NO_DEVICE)), E_INVAL);
    assert_eq!(asked.get(), 3, "the output is asked only for a full, stopped ring");
    assert!(may_play(OUTPUT_READY) && may_play(OUTPUT_NOT_ANSWERING));
    for code in 1..7 {
        assert!(!may_play(code), "output {code} plays nothing");
    }
}

#[test]
fn a_stream_fed_with_no_output_ends_in_no_device_in_a_bounded_number_of_feeds() {
    let mut t = StreamTable::new();
    let id = t.open(OWNER).expect("a stream");
    let block = [0i16; 2048];
    let mut feeds = 0;
    let last = loop {
        feeds += 1;
        let s = feed_status(t.feed(id, OWNER, &block), false, || OUTPUT_NO_DEVICE);
        if s != E_OK {
            break s;
        }
        assert!(feeds < 1_000, "the ring never filled");
    };
    assert_eq!(last, E_NODEV, "told, after {feeds} feeds, instead of waiting for good");
}

#[test]
fn a_tone_the_driver_could_not_play_says_why() {
    assert_eq!(forward_status(0), E_OK);
    assert_eq!(forward_status(E_NODEV), E_NODEV, "the driver lost its device");
    assert_eq!(forward_status(NO_ANSWER), E_INVAL);
    assert_eq!(forward_status(-5), E_INVAL);
}

#[test]
fn the_player_shows_why_a_feed_was_refused() {
    assert!(PLAYER.contains("E_NODEV => Err(output_message(self.output_status().0)),"));
    let feed = &PLAYER[PLAYER.find("pub fn feed").expect("feed")..];
    let feed = &feed[..feed.find("pub fn pause").expect("pause")];
    assert!(feed.contains("E_NODEV => Err(output_message"), "{feed}");
}

#[test]
fn the_server_answers_feeds_and_tones_by_the_rule() {
    let ops = include_str!("../../capsule_audio/src/server/ops.rs");
    assert!(ops.contains("let status = feed_status(ring, pump.running, || {"));
    let serve = include_str!("../../capsule_audio/src/server/serve.rs");
    assert!(serve.contains("let status = forward_status(sink.write_pcm_status(&out, request_id));"));
}
