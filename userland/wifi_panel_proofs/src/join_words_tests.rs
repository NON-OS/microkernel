// NONOS Operating System (AGPL-3.0-or-later)
//! Every line a failed join shows (nonos_wifi_client join_text.rs) is in
//! words a person can act on: within the panel's 72 bytes, and none of the
//! protocol's own words, which say nothing to someone joining a network.

const SRC: &str = include_str!("../../nonos_wifi_client/src/driver/join_text.rs");
const JARGON: [&str; 6] =
    ["malformed", "association", "beacon", "randomness", "install", "request"];

fn lines() -> Vec<&'static str> {
    SRC.lines()
        .filter(|l| l.contains("=> \""))
        .map(|l| l.split('"').nth(1).expect("a quoted line"))
        .collect()
}

#[test]
fn every_join_line_fits_the_panel_and_says_no_protocol_word() {
    let all = lines();
    assert!(all.len() >= 18, "every code has its line");
    for line in all {
        assert!(line.len() <= 72, "{line}");
        let low = line.to_ascii_lowercase();
        for word in JARGON {
            assert!(!low.contains(word), "{line}: {word}");
        }
    }
}

#[test]
fn a_card_or_access_point_failure_says_what_to_do() {
    let all = lines();
    for want in [
        "The Wi-Fi card is not ready to join; turn Wi-Fi off and on",
        "The Wi-Fi card did not take the network's keys; join again",
        "The access point refused to let this computer join",
        "No secure random numbers were ready; wait a moment, then join again",
    ] {
        assert!(all.contains(&want), "{want}");
    }
}

const STAGES: &str = include_str!("../../nonos_wifi_client/src/driver/stage_kind.rs");

#[test]
fn every_stage_line_fits_the_panel_and_says_no_hardware_word() {
    let all: Vec<&str> = STAGES
        .lines()
        .filter(|l| l.contains("DriverStage::") && l.contains("=> \""))
        .map(|l| l.split('"').nth(1).expect("a quoted line"))
        .collect();
    assert!(all.len() >= 12, "the stages, each on its line");
    for line in all {
        assert!(line.len() <= 72, "{line}");
        let low = line.to_ascii_lowercase();
        for word in ["register", "dma", "mmio", "drawn", "read back"] {
            assert!(!low.contains(word), "{line}: {word}");
        }
    }
    for want in [
        "The card did not answer; turn the computer off and on",
        "Not enough memory for the Wi-Fi card; restart the computer",
        "No private Wi-Fi address could be made; restart the computer",
    ] {
        assert!(STAGES.contains(want), "{want}");
    }
}
