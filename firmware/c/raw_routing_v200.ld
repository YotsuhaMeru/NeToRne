OUTPUT_FORMAT("elf32-fr30")
SECTIONS
{
    .routing_early_tei 0xe1708 : { *(.routing_early_tei) }
    .routing_selected_class 0xe195e : { *(.routing_selected_class) }
    .routing_unknown_class 0xe19a8 : { *(.routing_unknown_class) }
    .routing_copy 0xe1b26 : { *(.routing_copy) }
    .af_skip_discard 0xe1c6a : { *(.af_skip_discard) }
    .af_finish_copy 0xe1ce6 : { *(.af_finish_copy) }
    .routing_duplicate 0xe1d58 : { *(.routing_duplicate) }
    .routing_empty_parser 0xe1f1e : { *(.routing_empty_parser) }
    .routing_empty_section 0xe1f76 : { *(.routing_empty_section) }
    /DISCARD/ : { *(.comment) *(.note*) }
}
ASSERT(SIZEOF(.routing_copy) == 36, "Bridge must fill the complete native discard leaf")
ASSERT(SIZEOF(.routing_early_tei) == 6, "Early TEI extent changed")
ASSERT(SIZEOF(.routing_selected_class) == 6, "Selected-class extent changed")
ASSERT(SIZEOF(.routing_unknown_class) == 6, "Unknown-class extent changed")
ASSERT(SIZEOF(.routing_duplicate) == 6, "Duplicate-CC extent changed")
ASSERT(SIZEOF(.routing_empty_parser) == 6, "Empty-parser extent changed")
ASSERT(SIZEOF(.routing_empty_section) == 6, "Empty-section extent changed")
ASSERT(SIZEOF(.af_skip_discard) == 6, "AF discard extent changed")
ASSERT(SIZEOF(.af_finish_copy) == 4, "AF return must retain the following delay slot")
ASSERT(SIZEOF(.data) == 0, "No writable data")
ASSERT(SIZEOF(.bss) == 0, "No BSS")
