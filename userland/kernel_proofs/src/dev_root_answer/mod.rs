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

//! MkDevRootConfirm reads its answer as the 32-bit code the console showed:
//! an argument with any bit above them is EINVAL, refused before the
//! pending enrolment is asked, so it neither spends that request nor counts
//! as a miss.

#[cfg(test)]
mod tests {
    const CALL: &str = include_str!("../../../../src/syscall/microkernel/enrol_dev_root.rs");

    #[test]
    fn an_answer_past_32_bits_is_refused_before_the_enrolment_is_asked() {
        let narrow =
            CALL.find("let Ok(answer) = u32::try_from(answer) else {").expect("the narrowing");
        let refused =
            CALL[narrow..].find("return ERRNO_INVAL;").map(|i| i + narrow).expect("EINVAL");
        let asked = CALL.find("confirm_dev_root(caps, answer)").expect("the enrolment");
        assert!(narrow < refused && refused < asked);
        assert!(!CALL.contains("answer as u32"), "an answer is never cut down to 32 bits");
    }
}
