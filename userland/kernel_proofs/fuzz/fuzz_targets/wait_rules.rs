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

//! Any timeouts and clock readings through the kernel's wait rules, mounted
//! by path as the kernel builds them: an IRQ wait is never zero and never
//! past MAX_WAIT_MS, and a receive with nothing queued either tries again,
//! times out once its time has passed, or sleeps no later than its start
//! plus its timeout.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/irq/bound.rs"]
mod bound;
#[path = "../../../../src/syscall/microkernel/ipc/wait_rule.rs"]
mod wait_rule;

use wait_rule::Next;

fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(core::array::from_fn(|j| *b.get(i * 8 + j).unwrap_or(&0)))
}

fuzz_target!(|data: &[u8]| {
    let (timeout, start, elapsed) = (word(data, 0), word(data, 1), word(data, 2));
    let ms = bound::wait_ms(timeout);
    assert!(ms > 0 && ms <= bound::MAX_WAIT_MS);
    assert_eq!(
        ms,
        if timeout == 0 { bound::DEFAULT_WAIT_MS } else { timeout.min(bound::MAX_WAIT_MS) }
    );
    match wait_rule::after_empty(timeout, start, elapsed) {
        Next::Again => assert_eq!(timeout, wait_rule::NO_WAIT),
        Next::TimedOut => {
            assert!(timeout != wait_rule::NO_WAIT && timeout > 0 && elapsed >= timeout)
        }
        Next::SleepUntil(at) => {
            assert!(timeout != wait_rule::NO_WAIT && (timeout == 0 || elapsed < timeout));
            assert_eq!(at, if timeout == 0 { u64::MAX } else { start.saturating_add(timeout) });
        }
    }
});
