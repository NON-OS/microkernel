// NONOS Operating System (AGPL-3.0-or-later)
//! What a CPU records of itself outside `arch`: its per-CPU block and its
//! descriptor, kept with the model core that recorded them.

pub const MAX_CPUS: usize = 16;

pub fn register_secondary(index: usize, hw_id: u32) {
    crate::cores::own(|core| core.registered = Some((index, hw_id)));
}

pub mod percpu {
    pub fn init_ap(index: usize) {
        crate::cores::own(|core| core.block = Some(index));
    }
}
