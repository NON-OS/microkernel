// NONOS Operating System (AGPL-3.0-or-later)
//! The stack pointer a process first enters EL0 with: 16-byte aligned on
//! aarch64 and riscv64, 8 below the boundary on x86_64, inside the stack.

#[path = "../../../src/arch/context/entry_stack.rs"]
mod entry_stack;

use entry_stack::{
    entry_sp_for, entry_sp_valid, entry_sp_valid_for, entry_stack_pointer, Isa, BUILT,
};

/// Stack tops as the spawn maps them: page boundaries, the highest user
/// stack top among them.
const TOPS: [u64; 4] = [0x1000, 0x7FFF_FFFF_F000, 0x0000_7FFF_FFFF_0000, 0x10_0000];

#[test]
fn aarch64_and_riscv64_enter_on_a_sixteen_byte_boundary() {
    for top in TOPS {
        for isa in [Isa::Aarch64, Isa::Riscv64] {
            let sp = entry_sp_for(isa, top);
            assert_eq!(sp % 16, 0, "{isa:?} {top:#x}");
            assert_eq!(sp, top, "{isa:?} {top:#x}");
        }
    }
}

#[test]
fn x86_64_enters_as_a_called_function_inside_the_stack() {
    for top in TOPS {
        let sp = entry_sp_for(Isa::X86_64, top);
        assert_eq!((sp + 8) % 16, 0, "{top:#x}");
        assert!(sp < top, "{top:#x}");
    }
}

#[test]
fn the_build_rule_is_the_rule_of_its_own_instruction_set() {
    for top in TOPS {
        assert_eq!(entry_stack_pointer(top), entry_sp_for(BUILT, top));
    }
}

#[test]
fn aarch64_and_riscv64_refuse_a_stack_off_the_boundary() {
    for top in TOPS {
        for isa in [Isa::Aarch64, Isa::Riscv64] {
            assert!(entry_sp_valid_for(isa, top), "{isa:?} {top:#x}");
            for off in [4u64, 8, 12] {
                assert!(!entry_sp_valid_for(isa, top - off), "{isa:?} {top:#x} -{off}");
            }
        }
    }
}

#[test]
fn every_entry_the_rule_gives_is_one_its_check_takes() {
    for top in TOPS {
        for isa in [Isa::X86_64, Isa::Aarch64, Isa::Riscv64] {
            assert!(entry_sp_valid_for(isa, entry_sp_for(isa, top)), "{isa:?} {top:#x}");
        }
        assert!(entry_sp_valid(entry_stack_pointer(top)));
    }
}
