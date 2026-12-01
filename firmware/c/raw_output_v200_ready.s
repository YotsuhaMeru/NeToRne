.section .raw_ready, "ax"
.global tr_raw_v200_wake_output
tr_raw_v200_wake_output:
    st rp,@-r15
    /* Preserve the original clock/stream event handler, then wake the
     * generic-only scheduler without waiting for a dedicated ES lane. */
    ldi:20 #0xa1142,r12
    call @r12
    ldi:20 #0xa2853,r12
    ldub @r12,r0
    cmp #1,r0
    beq .Lwake
    cmp #2,r0
    bne .Ldone
.Lwake:
    ldi:20 #0x40000,r12
    or r12,r4
.Ldone:
    ld @r15+,rp
    ret
