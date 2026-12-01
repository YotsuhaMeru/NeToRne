    /* Image 7. Keep the native PID/continuity checks and send an original
     * packet to the generic DMA when the selected parser would discard it. */
    .section .routing_copy,"ax",@progbits
    .globl tr_routing_copy_v200
tr_routing_copy_v200:
    ldi:20 #0xa255c,r4
    ldi:20 #0xa25a3,r1
    ldi:8 #0,r0
    stb r0,@r1
    ldi:20 #0xa25a9,r1
    stb r0,@r1
    /* r5 is a local class in 2.00. Preserve the global PID slot, event
     * bits and frame. The native class-2 path programs the 188-byte DMA. */
    ldi:8 #2,r5
    ldi:20 #0xe1fa2,r12
    jmp @r12
    .rept 5
    nop
    .endr

    .macro reuse_copy section
    .section \section,"ax",@progbits
    ldi:20 #tr_routing_copy_v200,r12
    jmp @r12
    .endm

    reuse_copy .routing_early_tei
    reuse_copy .routing_selected_class
    reuse_copy .routing_unknown_class
    reuse_copy .routing_duplicate
    reuse_copy .routing_empty_parser
    reuse_copy .routing_empty_section

    /* For adaptation-only TS, run the native continuity check and cache
     * update before copying. Only replace the destination of the final
     * delayed jump. Its original cache write is still the delay slot. */
    .section .af_skip_discard,"ax",@progbits
    ldi:20 #0xe1cae,r12
    jmp @r12
    .section .af_finish_copy,"ax",@progbits
    ldi:20 #tr_routing_copy_v200,r12
