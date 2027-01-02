// NONOS Operating System (AGPL-3.0-or-later)
//! The bring-up of the secondary CPUs, the index of a CPU, its tick and the
//! fast IPI of an Apple core: the files of the kernel, unmodified, over the
//! model cores of `cores`.

pub mod cpu {
    pub use crate::cores::idle_cpu;
}

/// The caches of the host are coherent.
pub mod cache_flush {
    pub fn flush_and_fence(_: u64, _: u64) {}
}

pub(crate) use aarch64::cpu::own_core_kind;

#[path = "../../../../src/arch/aarch64"]
pub mod aarch64 {
    pub mod boot {
        pub use crate::cores::{info, stack};

        pub mod multicore {
            mod ap_entry;
            pub mod checkin_wait;
            mod left_out;
            pub mod roll;
            pub mod roster;
            mod roster_fill;
            pub mod roster_order;
            mod start_cpus;
            mod start_record;
            pub mod start_step;
            mod state;
            mod stray;
            mod outside {
                pub use crate::cores::{park, park_outside_roster};
            }
            mod start_one {
                pub use crate::cores::start;
            }

            pub use ap_entry::aarch64_ap_entry;
            /// The start record, as the boot CPU reads it.
            pub mod record {
                pub fn prepare(
                    index: usize,
                    affinity: u64,
                    stack: u64,
                    release: u64,
                ) -> Option<u64> {
                    super::start_record::prepare(index, affinity, stack, release)
                }
                pub fn reached(index: usize, step: super::start_step::Step) {
                    super::start_record::reached(index, step);
                }
                pub fn last(
                    index: usize,
                ) -> (Option<super::start_step::Step>, Option<super::start_step::Fault>)
                {
                    super::start_record::last(index)
                }
                pub fn took_release(index: usize) -> bool {
                    super::start_record::took_release(index)
                }
                pub fn say_last_step(index: usize) {
                    super::left_out::say_last_step(index);
                }
                pub fn leave_stray(affinity: u64) {
                    super::stray::leave(affinity);
                }
                pub fn say_stray() {
                    super::stray::say();
                }
            }
            pub use outside::park_outside_roster;
            pub use start_cpus::start_secondary_cpus;
            pub use state::{is_left_out, online_cpu_count};

            /// The start of a machine: this tree latched, nobody checked in.
            pub fn latch(tree: &[u64]) {
                let roll: *const _ = &state::ROLL;
                // SAFETY: a roll is atomics and nothing else, so it may be
                // written behind a shared reference, and no core of an
                // earlier machine asks for its place once that one has ended.
                unsafe { roll.cast_mut().write(roll::Roll::new()) };
                roster::populate(tree);
            }
        }
    }

    pub mod cpu {
        mod core_kind;
        pub mod percpu;

        pub mod id {
            pub mod affinity;
            mod index;
            mod mpidr {
                pub use crate::cores::mpidr;
            }
            pub use crate::cores::implementer;
            pub use affinity::{cpu_affinity, mpidr_affinity, pack_affinity};
            pub use index::cpu_id;
        }

        pub(crate) use core_kind::own_core_kind;

        pub use id::{cpu_affinity, cpu_id, mpidr_affinity};

        pub fn init_cpu() {}
    }

    pub mod apple {
        pub mod core_type;
        pub mod fast_ipi;
        pub mod fiq_lost;
        pub mod fiq_sources;
        pub use crate::cores::sysregs;
    }

    pub mod interrupt_controller {
        pub use crate::cores::{bring_up, lines};

        mod apple_aic {
            mod fiq;
            mod ipi;
            mod reached;

            pub(super) use fiq::{take_fiq, Fiq};
            pub(super) use ipi::{broadcast_ipi, send_ipi};
            pub(super) use reached::say_reached;
        }

        pub fn send(target: u32, line: u32) {
            apple_aic::send_ipi(target, line).unwrap();
        }

        pub fn say_reached(line: u32) {
            apple_aic::say_reached(line);
        }

        pub fn broadcast(line: u32) {
            apple_aic::broadcast_ipi(line).unwrap();
        }

        /// The line of one FIQ, `None` when it named none.
        pub fn take_fiq() -> Option<u32> {
            match apple_aic::take_fiq() {
                apple_aic::Fiq::Line(line) => Some(line),
                apple_aic::Fiq::Withdrawn | apple_aic::Fiq::Unexplained => None,
            }
        }
    }

    pub mod timer {
        pub mod preemption {
            mod install;
            pub mod state;
            mod handler {
                pub use crate::cores::{timer_tick, TICK_PERIOD_NS};
            }

            pub use install::{arm_on_secondary, install_on_cpu};
            pub use state::{configure, tick_line};
        }

        pub use crate::clock as generic;
        pub use crate::cores::{current_time_ns, set_timer};
        pub use preemption::{arm_on_secondary, tick_line};

        pub fn init_timer_cpu() {}
    }

    pub mod exceptions {
        pub fn install_vbar_el1() {}
    }

    pub mod mmu {
        pub fn publish_for_secondaries() {}

        /// One to one, as before the MMU is on.
        pub mod pointer {
            pub fn ram<T>(pa: u64) -> Option<*mut T> {
                Some(pa as *mut T)
            }
        }
    }

    pub mod security {
        pub fn init_all() {}

        pub mod pac {
            pub fn secondary_key() -> Result<Option<[u64; 2]>, &'static str> {
                Ok(None)
            }
            pub fn bind_this_cpu() {}

            macro_rules! install_kernel_key {
                ($key:expr) => {{
                    let _: [u64; 2] = $key;
                }};
            }
            pub(crate) use install_kernel_key;
        }
    }
}
