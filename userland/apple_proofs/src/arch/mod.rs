// NONOS Operating System (AGPL-3.0-or-later)
//! The line API, the AIC lines and the handler table of the kernel, unmodified,
//! over the stand-ins of `irq_bench` for the registers and the CPU number.

pub use crate::apple::hid_take::{open as apple_hid_open, take as apple_hid_take};

#[path = "../../../../src/arch/aarch64"]
pub mod aarch64 {
    pub use crate::apple;
    pub use crate::irq_bench::{boot, cpu, pci_intx};

    pub mod iommu {
        pub use crate::dart;
    }

    pub mod mmu {
        pub mod pointer {
            pub use crate::dma_bench::{ram, ram_span};
        }
    }

    pub mod gic {
        pub mod intid;
        pub mod irq_handlers;

        pub use crate::irq_bench::gic::{configure_spi, disable_irq, enable_irq};
        pub use irq_handlers::{
            dispatch as dispatch_irq, holds_kernel_handler as irq_held_by,
            is_handled as irq_handled, register as register_irq_handler,
            register_for_capsule as register_irq_handler_for_capsule,
        };
    }

    pub mod interrupt_controller {
        mod gic_lines;
        pub mod lines;

        pub mod apple_aic {
            mod first_line;
            mod lines;
            mod service;
            mod setup {
                pub use crate::irq_bench::setup::*;
            }

            pub(super) use crate::irq_bench::setup::active;
            pub(super) use lines::{close, close_unclaimed, line_of, open, reaches, take_irq};
            pub(super) use service::{complete, enter, leave};
        }

        /// One interrupt as the vectors serve it: `None` when nothing is
        /// pending, else whether it was handled. `meanwhile` runs between
        /// the event read and the handler, as another CPU could.
        pub fn deliver(meanwhile: impl FnOnce()) -> Option<bool> {
            let line = apple_aic::take_irq()?;
            meanwhile();
            let outer = apple_aic::enter(line);
            let handled = lines::serve(line);
            apple_aic::complete();
            apple_aic::leave(outer);
            Some(handled)
        }

        /// The step of `lines::serve` after it found no handler, for a claim
        /// that lands between the two.
        pub fn after_no_handler(line: u32) -> bool {
            if apple_aic::active() {
                apple_aic::close_unclaimed(line)
            } else {
                gic_lines::close_unclaimed(line)
            }
        }
    }
}

pub mod fdt {
    pub mod find {
        pub mod platform {
            #[derive(Clone, Copy)]
            pub enum IrqSource {
                Spi(u32),
                Aic { die: u32, number: u32 },
            }
        }
    }
}
