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

use nonos_settle_proto::{approve_spender, kind_of};

#[test]
fn a_selector_belongs_to_its_kind_only() {
    let close = [&0x39c79e0cu32.to_be_bytes()[..], &[8; 32]].concat();
    assert_eq!(kind_of(15, &close).map(|k| k.id), Some(15));
    assert_eq!(kind_of(14, &close), None, "close is no topUp");
    assert_eq!(kind_of(15, &close[..35]), None, "a cut word");
    assert_eq!(kind_of(20, &close), None, "close is no Shield claim");
    assert_eq!(kind_of(0, &close), None);
    let fund_from = [&0xaba72c43u32.to_be_bytes()[..], &[0; 480]].concat();
    assert_eq!(kind_of(9, &fund_from).map(|k| k.id), Some(9), "fundFrom is a Fund");
    let mut approve = [&0x095ea7b3u32.to_be_bytes()[..], &[0; 64]].concat();
    approve[16..36].copy_from_slice(&[5; 20]);
    assert_eq!(kind_of(1, &approve).map(|k| k.id), Some(1));
    assert_eq!(approve_spender(&approve), Some([5; 20]));
    approve[15] = 1;
    assert_eq!(approve_spender(&approve), None, "a dirty spender word");
}

#[test]
fn the_work_calls_belong_to_their_kinds() {
    let buy = [&0x0ddeb632u32.to_be_bytes()[..], &[0; 64]].concat();
    assert_eq!(kind_of(22, &buy).map(|k| k.id), Some(22));
    assert_eq!(kind_of(21, &buy), None, "a purchase is no listing");
    let vote = [&0x8748cb63u32.to_be_bytes()[..], &[0; 128]].concat();
    assert_eq!(kind_of(29, &vote).map(|k| k.contract), Some(nonos_nox_config::Contract::Jury));
    assert_eq!(kind_of(30, &vote), None, "a vote is no registry call");
    assert_eq!(kind_of(32, &vote), None, "a vote is no TPM challenge call");
    assert_eq!(kind_of(33, &vote), None, "no kind 33");
    let challenge = [&0xcffd46dcu32.to_be_bytes()[..], &[0; 32]].concat();
    assert_eq!(
        kind_of(32, &challenge).map(|k| k.contract),
        Some(nonos_nox_config::Contract::TpmChallenge)
    );
    assert_eq!(kind_of(29, &challenge), None, "a challenge is no jury call");
    let seal = [&0x58df6d38u32.to_be_bytes()[..], &[0; 32 * 12]].concat();
    assert_eq!(
        kind_of(31, &seal).map(|k| k.contract),
        Some(nonos_nox_config::Contract::ProofBounty)
    );
    assert_eq!(kind_of(30, &seal), None, "a seal is no registry call");
    let attest = [&0x83c30871u32.to_be_bytes()[..], &[0; 96]].concat();
    assert_eq!(
        kind_of(30, &attest).map(|k| k.contract),
        Some(nonos_nox_config::Contract::ReleaseRegistry)
    );
    let appeal = [&0xece1de44u32.to_be_bytes()[..], &[0; 32]].concat();
    assert_eq!(kind_of(29, &appeal).map(|k| k.id), Some(29), "an appeal is a jury call");
    assert_eq!(kind_of(28, &appeal), None, "an appeal is no bond call");
    let warm = [&0xaafcbb76u32.to_be_bytes()[..], &[0; 32]].concat();
    assert_eq!(kind_of(28, &warm).map(|k| k.id), Some(28), "warm is a bond call");
    let credit = [&0x6c8cc9d9u32.to_be_bytes()[..], &[0; 32]].concat();
    assert_eq!(kind_of(29, &credit).map(|k| k.contract), Some(nonos_nox_config::Contract::Jury));
}
