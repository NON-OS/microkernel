//! The eight answers of a NOX send read in order: the slot, paused, fees,
//! isPair(from), isPair(to), feeExempt(from), feeExempt(to), the simulation.

use super::rules;
use crate::evm::network::Network;
use crate::evm::nox::READS;
use crate::evm::nox_rules::Rules;
use crate::evm::reply::Answer;
use nonos_nox_config::NOX_FINAL_IMPLEMENTATION;

fn answer(hex: &str) -> Answer {
    Answer::Result(format!("\"0x{hex}\""))
}

fn flag(on: bool) -> Answer {
    answer(&format!("{:064x}", u8::from(on)))
}

fn answers(implementation: &[u8; 20], pair_to: bool, exempt_to: bool) -> Vec<Answer> {
    let slot: String = implementation.iter().map(|b| format!("{b:02x}")).collect();
    let fees: String = [0u16, 300, 0, 1_000, 9_000, 0, 0].map(|b| format!("{b:064x}")).concat();
    vec![
        answer(&format!("{:024x}{slot}", 0)),
        flag(false),
        answer(&fees),
        flag(false),
        flag(pair_to),
        flag(false),
        flag(exempt_to),
        answer(""),
    ]
}

#[test]
fn the_final_token_reads_in_eight_answers() {
    let chain = Network::Mainnet.chain();
    let a = answers(&NOX_FINAL_IMPLEMENTATION, true, false);
    assert_eq!(a.len(), READS);
    let want =
        Rules { paused: false, fees: [0, 300, 0], pair_from: false, pair_to: true, exempt: false };
    assert_eq!(rules(&chain, &a).unwrap(), Some(want));
    let exempt = rules(&chain, &answers(&NOX_FINAL_IMPLEMENTATION, false, true)).unwrap();
    assert_eq!(exempt.map(|r| (r.pair_to, r.exempt)), Some((false, true)));
}

#[test]
fn an_implementation_other_than_the_final_one_stops_mainnet_sends() {
    let chain = Network::Mainnet.chain();
    let v3_1 = [
        0x9b, 0xf9, 0xd1, 0xdc, 0x66, 0xc7, 0xc5, 0x71, 0xb5, 0x9f, 0x5a, 0x91, 0x95, 0xf4, 0x6d,
        0x2d, 0x19, 0xcd, 0xfb, 0x3c,
    ];
    assert_eq!(rules(&chain, &answers(&v3_1, false, false)).unwrap(), None);
    assert_eq!(rules(&chain, &answers(&[0; 20], false, false)).unwrap(), None);
}
