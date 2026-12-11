// NONOS Operating System (AGPL-3.0-or-later)
//! ElfError number and its words: the extracted `code` names each variant
//! apart from every other, whatever its payload, and the display side gives
//! each number the words a refusal prints.

use crate::elf::errors::ElfError;

#[test]
fn every_variant_has_its_own_code_and_a_payload_moves_none() {
    use ElfError::*;
    let all = [
        InvalidMagic,
        InvalidClass,
        InvalidEndian,
        InvalidVersion,
        InvalidMachine,
        InvalidType,
        InvalidHeaderSize,
        InvalidProgramHeaderSize,
        InvalidSectionHeaderSize,
        FileTooSmall,
        ProgramHeadersOutOfBounds,
        SectionHeadersOutOfBounds,
        SegmentDataOutOfBounds,
        MemoryAllocationFailed,
        MemoryMappingFailed,
        RelocationFailed,
        UnsupportedRelocation(0),
        InterpreterNotFound,
        InterpreterInvalidUtf8,
        TlsSectionError,
        DynamicSectionError,
        SymbolTableError,
        SymbolNotFound,
        StringTableError,
        StringTableOutOfBounds,
        UnknownFormat,
        NotInitialized,
        AddressOverflow,
        AlignmentError,
        InvalidIndex,
        InvalidHash,
        InvalidAddress,
        InvalidState,
        LibraryNotFound,
        LibraryAlreadyLoaded,
        CircularDependency,
        CacheFull,
        StackTooSmall,
        WXViolation,
        Other("x"),
    ];
    for (i, e) in all.iter().enumerate() {
        assert_eq!(e.code() as usize, i, "{e:?}");
    }
    assert_eq!(UnsupportedRelocation(7).code(), UnsupportedRelocation(0).code());
    assert_eq!(Other("a").code(), Other("b").code());
}

#[test]
fn the_words_are_the_ones_a_refusal_prints() {
    assert_eq!(ElfError::InvalidMagic.as_str(), "Invalid ELF magic number");
    assert_eq!(ElfError::CacheFull.as_str(), "Image cache full");
    assert_eq!(
        ElfError::WXViolation.as_str(),
        "Segment requested both writable and executable permissions"
    );
    assert_eq!(ElfError::Other("bad note").as_str(), "bad note");
    assert_eq!(shown(ElfError::UnsupportedRelocation(37)), "Unsupported relocation type: 37");
    assert_eq!(shown(ElfError::StackTooSmall), "Stack size too small");
}

fn shown(e: ElfError) -> String {
    format!("{e}")
}
