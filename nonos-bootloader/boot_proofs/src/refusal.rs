// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The words of every refusal (src/display/boot/refusal), the real source,
//! and that none sends a person round in a circle.

#[path = "../../src/display/boot/refusal/advice.rs"]
pub mod advice;
#[path = "../../src/display/boot/refusal/kernel.rs"]
pub mod kernel;
#[path = "../../src/display/boot/refusal/platform.rs"]
pub mod platform;
#[path = "../../src/display/boot/refusal/policy.rs"]
pub mod policy;

/// Under a saved Hardened policy the menu entry is not the cause, so the
/// remedy names what is: the four refusals of a machine short of Hardened.
#[test]
fn a_refusal_under_a_saved_policy_names_the_policy() {
    use advice::advice;
    let mut changed = 0;
    let tables = [&kernel::KERNEL[..], &platform::PLATFORM[..], &policy::POLICY[..]];
    for (reason, _) in tables.into_iter().flatten() {
        let (plain, saved) = (advice(reason, false), advice(reason, true));
        assert_eq!((plain.title, plain.what), (saved.title, saved.what));
        let circle = plain.remedy.windows(5).any(|w| w == b"ready");
        assert_eq!(plain.remedy != saved.remedy, circle, "{}", String::from_utf8_lossy(reason));
        if circle {
            changed += 1;
            let words = String::from_utf8_lossy(saved.remedy).into_owned();
            assert!(words.contains("press K in the boot menu to change the saved policy"));
        }
    }
    assert_eq!(changed, 4);
}
