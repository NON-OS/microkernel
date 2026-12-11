//! The six NOX answers of a swap read in the layout of the final token: the slot,
//! fees, feeExempt(from), autoSwapThreshold, maxAutoSwapChunk and the fees the
//! token holds.

use super::state;
use crate::evm::network::Network;
use crate::evm::reply::Answer;
use nonos_nox_config::NOX_FINAL_IMPLEMENTATION;

const E18: u128 = 1_000_000_000_000_000_000;

fn word(n: u128) -> String {
    format!("{:064x}", n)
}

fn answer(hex: &str) -> Answer {
    Answer::Result(format!("\"0x{hex}\""))
}

fn answers(implementation: &[u8; 20], exempt: bool) -> Vec<Answer> {
    let slot: String = implementation.iter().map(|b| format!("{b:02x}")).collect();
    let fees: String = [0u128, 300, 0, 1_000, 9_000, 0, 0].map(word).concat();
    vec![
        answer(&format!("{:024x}{slot}", 0)),
        answer(&fees),
        answer(&word(u128::from(exempt))),
        answer(&word(50_000 * E18)),
        answer(&word(500_000 * E18)),
        answer(&word(119_766 * E18)),
    ]
}

#[test]
fn the_final_token_sells_its_fees_at_its_threshold_and_chunk() {
    let chain = Network::Mainnet.chain();
    let s = state(&chain, &answers(&NOX_FINAL_IMPLEMENTATION, false)).unwrap().unwrap();
    assert_eq!(
        (s.token, s.buy_bps, s.sell_bps, s.burn_share_bps),
        (chain.nox_token, 0, 300, 1_000)
    );
    assert!(!s.exempt);
    assert_eq!(s.fee_sale, Some((50_000 * E18, 500_000 * E18, 119_766 * E18)));
    let exempt = state(&chain, &answers(&NOX_FINAL_IMPLEMENTATION, true)).unwrap().unwrap();
    assert!(exempt.exempt);
}

#[test]
fn an_implementation_other_than_the_final_one_stops_the_swap() {
    let chain = Network::Mainnet.chain();
    let v3_1 = [
        0x9b, 0xf9, 0xd1, 0xdc, 0x66, 0xc7, 0xc5, 0x71, 0xb5, 0x9f, 0x5a, 0x91, 0x95, 0xf4, 0x6d,
        0x2d, 0x19, 0xcd, 0xfb, 0x3c,
    ];
    for other in [v3_1, [0u8; 20]] {
        let why = state(&chain, &answers(&other, false)).unwrap().unwrap_err();
        assert!(why.starts_with("NOX's contract changed"), "{why}");
    }
}

#[test]
fn a_reverted_or_missing_answer_is_a_reply_shape_error() {
    let chain = Network::Mainnet.chain();
    let mut a = answers(&NOX_FINAL_IMPLEMENTATION, false);
    a[2] = Answer::Reverted(Vec::new());
    assert!(state(&chain, &a).is_err());
    let mut short = answers(&NOX_FINAL_IMPLEMENTATION, false);
    short.pop();
    assert!(state(&chain, &short).is_err());
}
