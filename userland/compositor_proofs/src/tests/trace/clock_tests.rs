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

//! The clock of the trace: the cycle counter at the rate the kernel clock page
//! gives wherever the page lets user code read it, so every stage is timed
//! in true nanoseconds from the first frame and the header names the clock;
//! milliseconds only where there is no counter to read.

const CLOCK: &str = include_str!("../../../../compositor/src/frame_pacer/trace/clock.rs");
const TRACER: &str = include_str!("../../../../compositor/src/frame_pacer/trace/tracer.rs");

#[test]
fn the_counter_is_taken_at_the_pages_rate_wherever_the_page_allows() {
    let at = CLOCK.find("pub fn source() -> Source {").expect("the x86-64 source");
    let first = &CLOCK[at..at + 200];
    assert!(
        first.contains("if nonos_libc::time::counter_hz().is_some() {"),
        "the page is asked first"
    );
    assert!(CLOCK.contains("Source::Tsc => nonos_libc::time::counter_hz().map(|hz| hz / 1000)"));
    assert!(CLOCK.contains("Source::Millis => Some(1),"));
    assert!(TRACER.contains("self.per_ms = clock::page_per_ms(self.src);"));
    assert!(
        TRACER.contains("emit(&line::header(self.src.name(), r));"),
        "the header names the clock"
    );
}

#[test]
fn a_frames_stages_are_nanoseconds_at_the_rate() {
    use crate::frame_pacer::trace::line::ns;
    assert_eq!(ns(2_400, 2_400_000), 1_000, "2400 ticks at 2.4 GHz are 1000 ns");
    assert_eq!(ns(1, 1), 1_000_000, "a tick of the millisecond clock is a millisecond");
}
