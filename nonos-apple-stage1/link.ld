/* NONOS first stage for Apple silicon: linked at 0, loaded raw wherever
 * iBoot puts it, relocated by itself (src/relocate.rs).
 *
 * The EL2 vector table is the image's first 2 KiB. A secondary core leaves
 * reset at RVBAR, which iBoot locks to the image's first byte, so entry 0
 * of the table is also the secondary cores' reset path. The booting core
 * enters 0x800 in, the --entry-point given to kmutil. */
ENTRY(_start)

SECTIONS
{
    . = 0;
    __image_start = .;
    .vectors : {
        KEEP(*(.vectors))
    }
    . = 0x800;
    .text : {
        KEEP(*(.text.entry))
        *(.text .text.*)
    }
    .rodata : ALIGN(16) { *(.rodata .rodata.*) }
    .rela.dyn : ALIGN(8) {
        __rela_start = .;
        *(.rela .rela.*)
        __rela_end = .;
    }
    .data : ALIGN(16) { *(.data .data.*) *(.got .got.*) }
    __load_end = .;
    .bss (NOLOAD) : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.* COMMON)
        . = ALIGN(16);
        __bss_end = .;
    }
    . = ALIGN(0x4000);
    __image_end = .;

    /DISCARD/ : { *(.comment) *(.note .note.*) *(.eh_frame*) *(.interp) }
}
