# The shared buffer of the SMC

A value of four bytes or less comes in the answer of the SMC itself. What a key
is, and every write, passes through a buffer in the memory of the SMC. This
page covers where that buffer lies on the M5 and what the kernel does with it.
Nothing here has run on an M5 under NONOS.

## Where it lies

`iop-smc-nub`, below the SMC in the device tree, names a region by
`region-base` and `region-size`, 0x38de00000 and 0x120000 on a MacBook Air M5
(macOS 26.7.3, 25G342). macOS uses the base with no bus translation, holds the
address the SMC gives to it, and maps one page of 16 KiB there.

| Step | What is held |
|---|---|
| The stage reads both properties ([`region`](../../nonos-apple-stage1/src/kernel_tree_smc.rs#L49 "region")) | whole pages of 16 KiB, clear of the RAM; else the region is left out and the SMC stays |
| It is the second window of `apple,smc`, `sram` as in the Linux binding, and the kernel reads it back ([`region`](../../src/arch/fdt/find/smc.rs#L46 "region")) | whole pages; else there is no region |
| The link takes it ([`within`](../../src/arch/aarch64/apple/smc_link_infos.rs#L29 "within")) | clear of every RAM region of the machine |
| The SMC answers INITIALIZE ([`in_its_page`](../../src/arch/aarch64/apple/smc_region.rs#L24 "in_its_page")) | a whole page is left in the region, and the buffer lies in one page |
| The kernel maps that page, as device memory ([`map`](../../src/arch/aarch64/apple/smc_shared.rs#L38 "map")) | nothing else of the region |

The memory type macOS maps it with is not known. A buffer out of its region
is not used, and the battery, lid and power button are read as before.

## No key is written

An SMC reached this way is an [`only_read`](../../src/arch/aarch64/apple/smc.rs#L59 "only_read") one: any command but a read and a
question about a key is refused before a message exists
([`ReadOnly`](../../src/arch/aarch64/apple/smc_types.rs#L60 "ReadOnly")). That holds for MBSE too, which power off and restart would
write ([`MBSE`](../../src/arch/aarch64/apple/smc_power.rs#L74 "MBSE")), and for the line that resets the trackpad.

## What it is used for

After the first readings the kernel asks once what some keys are: `gP1c`, the
reset line of the trackpad ([`PAD_LINE`](../../src/arch/aarch64/apple/smc_infos.rs#L30 "PAD_LINE")), and each key that gave no value. The
answer is six bytes in the buffer: the size, the type with its first character
first, and the flags (AsahiLinux/linux at 201be96, macsmc.c,
`apple_smc_get_key_info`). Each is one line
([`info`](../../src/arch/aarch64/apple/smc_first_read.rs#L66 "info")), such as:

    [SMC] key gP1c type ui32 flags 0xD4 size 0x04

The first question without an answer in half a second is the last, as the
other keys wait meanwhile ([`turn`](../../src/arch/aarch64/apple/smc_infos.rs#L64 "turn")).

## What is shown

On the host, against a model of the SMC:

| Property | Shown by |
|---|---|
| The line of the trackpad and each silent key are asked about once | [`smc_infos_tests.rs:67`](../../userland/apple_proofs/src/smc_infos_tests.rs#L67 "the_line_of_the_pad_and_each_silent_key_are_asked_about_once") |
| A question never answered is the last | [`smc_infos_tests.rs:82`](../../userland/apple_proofs/src/smc_infos_tests.rs#L82 "a_question_never_answered_is_the_last_and_the_keys_are_read_on") |
| A buffer out of its region or across pages is not used | [`smc_infos_tests.rs:93`](../../userland/apple_proofs/src/smc_infos_tests.rs#L93 "a_buffer_out_of_its_region_or_across_pages_is_not_used") |
| A region in RAM is none | [`smc_infos_tests.rs:109`](../../userland/apple_proofs/src/smc_infos_tests.rs#L109 "a_region_in_ram_or_none_is_no_region") |
| No key is written, MBSE included | [`smc_infos_tests.rs:119`](../../userland/apple_proofs/src/smc_infos_tests.rs#L119 "no_key_of_an_smc_that_is_only_read_is_written") |
| The region reaches the kernel as the device tree has it | [`adt_smc_region_tests.rs:36`](../../userland/apple_stage1_proofs/src/tests/adt_smc_region_tests.rs#L36 "the_region_goes_to_the_kernel_as_the_adt_has_it") |
| One out of form is left out | [`adt_smc_region_tests.rs:42`](../../userland/apple_stage1_proofs/src/tests/adt_smc_region_tests.rs#L42 "a_region_out_of_form_is_left_out_and_the_smc_stays") |
| No message writes a key, whatever the SMC answers | fuzz target [`smc_infos`](../../userland/apple_proofs/fuzz/fuzz_targets/smc_infos.rs) |
