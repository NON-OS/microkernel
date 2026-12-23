// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's own path from a device interrupt to the holder of its source.

#[path = "../../../src/arch/riscv64/interrupts/handlers/external.rs"]
mod external;

mod fatal {
    pub fn fatal() -> ! {
        panic!("the hart halted")
    }
}

pub fn take_interrupt() {
    external::handle_external()
}
