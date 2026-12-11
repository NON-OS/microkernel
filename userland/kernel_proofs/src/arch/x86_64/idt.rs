// NONOS Operating System (AGPL-3.0-or-later)

/*
 * An IDT gate holds the address of its entry stub. The gate constructors
 * once took any `Copy` value and read eight bytes from it; a stub passed by
 * name is a fn item, which is zero-sized, so the gate held whatever lay
 * past it. They now take the stub as a fn pointer.
 */

#[path = "../../../../../src/arch/x86_64/idt/constants.rs"]
pub mod constants;
#[path = "../../../../../src/arch/x86_64/idt/entry_frame.rs"]
pub mod entry_frame;
#[path = "../../../../../src/arch/x86_64/idt/entry_idt.rs"]
pub mod entry_idt;
#[path = "../../../../../src/arch/x86_64/idt/entry_types.rs"]
pub mod entry_types;

#[cfg(test)]
mod tests {
    use super::constants::{DPL_KERNEL, DPL_USER, KERNEL_CS};
    use super::entry_idt::IdtEntry;

    // Bodies that differ: a release build merges identical functions, and
    // two empty stubs would then share one address.
    extern "C" fn stub_a() {
        core::hint::black_box(1u8);
    }
    extern "C" fn stub_b() {
        core::hint::black_box(2u8);
    }

    /// A gate built from a stub named directly holds that the address of the stub.
    #[test]
    fn a_gate_holds_the_address_of_the_stub_it_names() {
        let a = IdtEntry::interrupt_gate(stub_a, KERNEL_CS, 0, DPL_KERNEL);
        let b = IdtEntry::trap_gate(stub_b, KERNEL_CS, 0, DPL_USER);
        assert_eq!(a.handler(), stub_a as *const () as usize as u64);
        assert_eq!(b.handler(), stub_b as *const () as usize as u64);
        assert_ne!(a.handler(), b.handler());
        assert!(a.is_present() && !a.is_trap() && b.is_trap());
        assert_eq!(b.dpl(), DPL_USER);
    }
}
