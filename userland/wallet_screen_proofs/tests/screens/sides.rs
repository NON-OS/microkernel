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

//! The screens of the two wallets on the new frame, each at the three
//! sizes a display gives the 1280 by 720 window (4, 6 and 12 quarters:
//! 1280x720, 1920x1080, 3840x2160) and at the Large Text size on 1080p.
//! States are built in side_states.rs; no node is reached.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::ttf::text_scale::set_steps;
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::state::State;

use crate::golden::check;
use nonos_nox_config::SEPOLIA_SHIELD;

use crate::shot::Shot;
use crate::side_states::{self, private_home, public_home, split, untagged, welcome};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
/// The Text size steps of the usual and the Large size (text_scale).
pub const USUAL: u8 = 1;
const LARGE: u8 = 3;

pub fn shot(state: &State, quarters: u32, steps: u8) -> Shot {
    set_scale(quarters);
    set_steps(steps);
    let (w, h) = (scale().px(WIDTH), scale().px(HEIGHT));
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint(state, &mut fb);
    set_steps(USUAL);
    Shot { w, h, px }
}

/// Every screen of the new frame, by golden name. A build with the older pool
/// draws what that pool adds; the rest is drawn as a release has it.
fn screens() -> Vec<(&'static str, State)> {
    if SEPOLIA_SHIELD {
        return vec![("side_41_activity_sepolia", crate::activity_states::through_the_shield())];
    }
    vec![
        ("side_01_welcome", welcome()),
        ("side_02_home_private", private_home()),
        ("side_03_home_public", public_home()),
        ("side_04_home_unread", side_states::unread()),
        ("side_05_send_public", crate::send_states::empty()),
        ("side_06_send_public_filled", crate::send_states::filled()),
        ("side_07_review_public", crate::send_states::review()),
        ("side_08_review_public_held", crate::send_states::half_held()),
        ("side_09_review_public_nox", crate::send_states::review_nox()),
        ("side_10_send_private", crate::private_states::empty()),
        ("side_11_send_private_filled", crate::private_states::filled()),
        ("side_12_send_private_proving", crate::private_states::proving()),
        ("side_13_review_private", crate::private_states::review()),
        ("side_14_receive_private", crate::receive_states::private()),
        ("side_15_receive_public", crate::receive_states::public()),
        ("side_16_receive_fresh", crate::receive_states::fresh()),
        ("side_17_settings", crate::settings_states::settings()),
        ("side_18_settings_no_account", crate::settings_states::no_account()),
        ("side_19_notes", crate::notes_states::notes()),
        ("side_20_notes_inserting", crate::notes_states::inserting()),
        ("side_21_deposit", crate::pool_forms::deposit()),
        ("side_22_withdraw", crate::pool_forms::withdraw()),
        ("side_26_deposit_on_way", crate::pool_forms::on_way()),
        ("side_25_review_deposit_nox", crate::pool_forms::nox_call(0)),
        ("side_23_activity_empty", crate::activity_states::empty()),
        ("side_24_activity", crate::activity_states::filled()),
        ("side_36_activity_received", crate::activity_states::received()),
        ("side_37_activity_older", crate::activity_states::older()),
        ("side_25_backup", crate::backup_states::form()),
        ("side_26_backup_filled", crate::backup_states::filled()),
        ("side_27_backup_making", crate::backup_states::making()),
        ("side_28_backup_saved", crate::backup_states::saved()),
        ("side_84_backup_short", crate::backup_states::short()),
        ("side_85_backup_other", crate::backup_states::other()),
        ("side_60_backup_retype", crate::backup_states::retype()),
        ("side_61_backup_opens", crate::backup_states::opens()),
        ("side_62_restore_pick", crate::restore_states::pick()),
        ("side_63_restore_none", crate::restore_states::none()),
        ("side_64_restore_password", crate::restore_states::password()),
        ("side_65_restore_wrong", crate::restore_states::wrong()),
        ("side_66_restore_confirm", crate::restore_states::confirm()),
        ("side_67_restore_beside", crate::restore_states::beside()),
        ("side_68_restore_another", crate::restore_states::another()),
        ("side_50_notes_sepolia", crate::older_pool::notes()),
        ("side_51_notes_kept", crate::claim_states::kept()),
        ("side_52_review_claim", crate::claim_states::review()),
        ("side_53_notes_kept_unread", crate::claim_states::unread()),
        ("side_54_activity_payouts", crate::claim_states::activity()),
        ("side_86_activity_failed", crate::activity_states::failed()),
        ("side_87_withdraw_too_much", crate::pool_forms::too_much()),
        ("side_88_notes_refused", crate::notes_states::refused()),
        ("side_89_settings_refused", crate::settings_states::refused()),
        ("side_72_words_again", crate::finish_states::words_again()),
        ("side_70_making", crate::finish_states::making()),
        ("side_73_unfinished", crate::finish_states::unfinished()),
        ("side_74_unfinished_remove", crate::finish_states::removing()),
        ("side_71_words", crate::finish_states::words()),
        ("side_90_home_split", split(private_home())),
        ("side_91_home_untagged", untagged()),
        ("side_92_home_no_route", side_states::no_route(public_home())),
        ("side_93_home_live", side_states::live(private_home())),
        ("side_94_send_no_fee", crate::send_states::no_fee()),
        ("side_95_review_split", split(crate::send_states::review())),
        ("side_96_review_no_route", side_states::no_route(crate::send_states::review())),
        ("side_97_review_private_split", split(crate::private_states::review())),
        ("side_98_send_private_refused", crate::private_states::refused()),
        ("side_30_review_stake", crate::armed_states::staking()),
        ("side_38_review_stake_held", crate::armed_states::staking_held()),
        ("side_39_export_held", crate::armed_states::export_held()),
        ("side_46_remove_asking", crate::remove_states::asking()),
        ("side_47_remove_proved", crate::remove_states::proved()),
        ("side_48_remove_unsettled", crate::remove_states::unsettled()),
        ("side_49_remove_unread", crate::remove_states::unread()),
        ("side_42_accounts_looking", crate::scan_states::running()),
        ("side_43_accounts_none_used", crate::scan_states::none_used()),
        ("side_44_accounts_no_room", crate::scan_states::no_room()),
        ("side_45_accounts_unread", crate::scan_states::unread()),
        ("side_40_review_unlisted", crate::send_states::unlisted()),
        ("side_31_review_unstake", crate::armed_states::unstaking()),
        ("side_32_review_bond", crate::armed_states::bond()),
        ("side_33_bond_sent", crate::armed_states::bond_sent()),
        ("side_34_review_purchase", crate::armed_states::consent()),
        ("side_99_receive_private_failed", crate::receive_states::failed()),
    ]
}

/// The screens whose golden name holds `only`, at the smallest size, or with
/// "pins" the rules of pins.rs: a quick look while a screen is worked on.
pub fn check_only(only: &str) {
    if only == "pins" {
        return crate::pins::pins_all();
    }
    if only == "rules" {
        return rules();
    }
    #[cfg(feature = "dev-chain")]
    if only == "row" {
        return crate::row_walk::the_row_presses_what_it_means_to();
    }
    for (name, state) in screens().iter().filter(|(n, _)| n.contains(only)) {
        on_its_network(name);
        check(name, &shot(state, 4, USUAL));
    }
    chain::pick(false);
}

/// A screen of Sepolia says so in its name.
fn on_its_network(name: &str) {
    chain::pick(name.ends_with("_sepolia"));
}

/* What the presses do and the words say, with no picture compared. */
fn rules() {
    crate::side_keys::home_presses();
    crate::side_keys::column_keys();
    crate::send_keys::send_presses();
    crate::send_keys::sepolia_nox();
    crate::send_keys::private_presses();
    crate::receive_states::receive_presses();
    crate::settings_states::settings_presses();
    crate::notes_states::notes_presses();
    crate::pool_forms::form_presses();
    crate::pool_forms::deposit_review();
    crate::activity_states::activity_presses();
    crate::activity_states::recorded();
    crate::notes_states::queue_words();
    crate::notes_states::landed_words();
    crate::claim_states::claim_rules();
    crate::private_states::review_rows();
    crate::pool_forms::on_way_says();
    crate::finish_states::finish_presses();
    crate::backup_states::backup_presses();
    crate::backup_states::backup_flow();
    crate::backup_states::check_again();
    crate::restore_states::restore_flow();
    crate::restore_states::restore_rules();
    crate::input::a_letter_with_ctrl_or_alt_held_types_nothing_into_the_words();
    crate::scroll_rules::scroll_all();
    crate::pins::pins_all();
}

/// Each screen at each size and at Large Text; called from the one test
/// of views.rs, as the scale is one setting for the process.
pub fn check_all() {
    rules();
    for (name, state) in &screens() {
        on_its_network(name);
        for q in [4, 6, 12] {
            check(name, &shot(state, q, USUAL));
        }
        check(&format!("{name}_large"), &shot(state, 6, LARGE));
    }
    chain::pick(false);
}
