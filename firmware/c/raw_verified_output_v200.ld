OUTPUT_FORMAT("elf32-fr30")
SECTIONS
{
    .raw_output 0xe70a8 : SUBALIGN(2) { *(.text*) *(.wire_crc) . = ALIGN(4); *(.rodata*) }
    .raw_ready 0xe7e00 : SUBALIGN(2) { *(.raw_ready) }
    /DISCARD/ : { *(.comment) *(.note*) }
}
ASSERT(tr_raw_output == 0xe70a8, "Output must start at the 2.00 callable entry")
ASSERT(SIZEOF(.raw_output) <= 0x0d58, "Output must fit before the input callback")
ASSERT(tr_raw_v200_wake_output == 0xe7e00, "Input callback must use the recorded entry")
ASSERT(SIZEOF(.raw_ready) <= 0x5c, "Input callback must fit before e7e5c")
ASSERT(SIZEOF(.data) == 0, "No writable data")
ASSERT(SIZEOF(.bss) == 0, "No BSS")
