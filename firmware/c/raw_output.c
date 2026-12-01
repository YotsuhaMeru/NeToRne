#include "raw_output.h"
#include "raw_output_layout.h"

typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;
typedef char word_size_must_be_four[(sizeof(u32) == 4) ? 1 : -1];
typedef char halfword_size_must_be_two[(sizeof(u16) == 2) ? 1 : -1];
#ifdef TR_OUTPUT_TEST
#define R8(a) tr_output_read8(a)
#define R16(a) tr_output_read16(a)
#define R32(a) tr_output_read32(a)
#define W8(a,v) tr_output_write8(a,(u8)(v))
#define W16(a,v) tr_output_write16(a,(u16)(v))
#define W32(a,v) tr_output_write32(a,(u32)(v))
#else
#define R8(a) (*(volatile u8 *)(a))
#define R16(a) (*(volatile u16 *)(a))
#define R32(a) (*(volatile u32 *)(a))
#define W8(a,v) (*(volatile u8 *)(a) = (u8)(v))
#define W16(a,v) (*(volatile u16 *)(a) = (u16)(v))
#define W32(a,v) (*(volatile u32 *)(a) = (u32)(v))
#endif

#ifndef TR_OUTPUT_PACKET_PREFIX
#define TR_OUTPUT_PACKET_PREFIX(packet, timestamp) (timestamp)
#endif

/* Keep the existing event masks / ring / USB media DMA handshake, but select
 * only the next generic TS packet. No ES packetization, PSI regeneration,
 * PCR rewrite, timestamp sorting between streams, or synthetic NULL source.
 * The companion C packet preparer supplies only classes 0 (TS) / 4 (stop).
 * No new card, descrambler, cipher key, IRQ or shared-memory allocation. */
unsigned int tr_raw_output(unsigned int events)
{
    u32 result = 0;
    u32 ready, used, producer, consumer, time, delta, packet;
    u8 output;

    if (events & 4u) {
        if (R8(TR_OUTPUT_CLOCK_STATE) == 2u) {
            W8(TR_OUTPUT_CLOCK_STATE, 3);
            W16(0x5020, (R32(0x5000) & 0x40000000u) ? 0x101u : 1u);
        }
        if (R8(TR_OUTPUT_FEED_STATE) == 2u) {
            W8(TR_OUTPUT_FEED_STATE, 1);
            events |= 0x20000000u;
        }
    }

    /* Feed the existing generic input ring, respecting its reserve. */
    if ((events & 0x20000000u) && R8(TR_OUTPUT_FEED_STATE) == 1u) {
        /* Original e7004..e700e uses lduh, not word loads. Reading the
         * adjacent halfword changes both the pointer and MMIO access. */
        consumer = R16(0x10058);
        producer = R16(0x10068);
        /* The legacy DMA ring uses equal pointers for a full capacity,
         * not zero bytes. Preserve its strict comparison (FR_e6d62).
         * Treating startup equal pointers as empty prevents the first feed. */
        used = producer > consumer ? producer - consumer
                                   : producer + R32(TR_OUTPUT_FEED_CAPACITY) - consumer;
        if (R32(TR_OUTPUT_FEED_RESERVE) < used) {
            W32(0x1078, R32(TR_OUTPUT_FEED_POSITION));
            W32(0x1068, 0x01000000u);
        } else {
            W8(TR_OUTPUT_FEED_STATE, 2);
        }
    }

    /* DMA-space event: disarm its interrupt until another wait is needed. */
    if (events & 8u) {
        W32(0xa2404, R32(0xa2404) & ~8u);
        W32(0x40, R32(0x40) & ~8u);
        W8(TR_OUTPUT_STATE, 3);
        events |= 0x40000u;
    }

    if (events & 0x40000u) {
        output = R8(TR_OUTPUT_STATE);
        if (output == 0u) {
            W8(TR_OUTPUT_STATE, 1);
            W32(0x5004, 0x01000000u);
            output = 1;
        }
        ready = R8(TR_OUTPUT_PACKET_READY);
        if (output == 1u && ready != 0u) {
            W8(TR_OUTPUT_STATE, 2);
            output = 2;
        }
        if (output == 2u && ready == 1u) {
            /* A non-raw class must never silently emit a remuxed packet. */
            if (R8(TR_OUTPUT_PACKET_CLASS) != 0u && R8(TR_OUTPUT_PACKET_CLASS) != 4u) return result;
            W8(TR_OUTPUT_SOURCE, 3);
            /* Keep the main-core progress counter observable, including a
             * queued stop marker. */
            W32(TR_OUTPUT_SCHEDULED, R32(TR_OUTPUT_SCHEDULED) + 1u);
            W32(0xa3918, R32(TR_OUTPUT_SCHEDULED));
            W8(TR_OUTPUT_PRESERVE_PCR, R8(TR_OUTPUT_PACKET_CLASS) == 0u ? 1u : 0u);
            W32(0x200c, R8(TR_OUTPUT_PACKET_CLASS) == 0u ? 0x01000000u : 0u);
            W32(0x20, 8);
            if (R8(TR_OUTPUT_PACKET_CLASS) == 0u) {
                time = R32(TR_OUTPUT_INPUT_TIME);
                if (R8(TR_OUTPUT_CLOCK_RESET) != 0u) {
                    W32(TR_OUTPUT_TIMESTAMP, R32(TR_OUTPUT_CLOCK_ORIGIN));
                    W8(TR_OUTPUT_CLOCK_RESET, 0);
                    W8(TR_OUTPUT_CLOCK_JUMP, 0);
                } else {
                    delta = R8(TR_OUTPUT_CLOCK_JUMP) == 0u
                          ? (time - R32(TR_OUTPUT_LAST_TIME)) & 0x3fffffffu
                          : R32(TR_OUTPUT_CLOCK_STEP);
                    W8(TR_OUTPUT_CLOCK_JUMP, 0);
                    W32(TR_OUTPUT_TIMESTAMP, R32(TR_OUTPUT_TIMESTAMP) + delta);
                }
                W32(TR_OUTPUT_NEXT_TIME, time + R32(TR_OUTPUT_CLOCK_STEP));
                W32(TR_OUTPUT_SELECTED_TIME, time);
                W32(TR_OUTPUT_LAST_TIME, time);
                W32(0xa3914, time);
            }
            if (!(R32(0x20) & 8u)) {
                W8(TR_OUTPUT_STATE, 5);
                W32(0xa2404, R32(0xa2404) | 8u);
                W32(0x40, R32(0x40) | 8u);
                return result;
            }
            W8(TR_OUTPUT_STATE, 3);
            output = 3;
        }
        if (output == 3u && R8(TR_OUTPUT_PACKET_READY) == 1u) {
#ifdef TR_OUTPUT_V200
            /* 2.00 checks its independent 4 KiB USB output ring in a15e4
             * before submitting anything. Equal pointers mean a full span.
             * Keep the prepared packet borrowed until the native reserve fits. */
            producer = R32(TR_OUTPUT_USB_WRITE_POS);
            consumer = R16(0x3004);
            used = consumer > producer ? consumer - producer
                                       : consumer + 0x1000u - producer;
            if (used <= 0x100u) return result | 0x40000u;
#endif
            /* Only the 4-byte framing prefix is replaced. The following
             * 188 bytes stay intact before the existing media cipher. */
            if (R8(TR_OUTPUT_PACKET_CLASS) == 0u) {
                packet = (u32)R16(0x10078) + R32(TR_OUTPUT_PACKET_BASE);
                W32(packet, TR_OUTPUT_PACKET_PREFIX(
                    packet, R32(TR_OUTPUT_TIMESTAMP_FLAGS) |
                    (R32(TR_OUTPUT_TIMESTAMP) & R32(TR_OUTPUT_TIMESTAMP_MASK))));
#ifdef TR_OUTPUT_V200
                if ((R32(packet + 4u) & 0x001fff00u) == 0x001fff00u) {
                    W32(0x2004, 191u);
                    W32(0x2000, 0x0d000041u);
                } else
#endif
                {
                    W32(0x2004, (u32)R8(TR_OUTPUT_CLEAR_SIZE) - 1u);
                    if (R8(TR_OUTPUT_CIPHER_SIZE) == 0u) {
                        W32(0x2000, 0x0d000041u);
                    } else {
                        /* Submit the clear prefix before the cipher tail. */
                        W32(0x2000, 0x0c000041u);
                        W32(0x2004, (u32)R8(TR_OUTPUT_CIPHER_SIZE) - 1u);
                        W32(0x2000, R32(TR_OUTPUT_CIPHER_CONTROL) | 0x05000041u);
                    }
                }
                W32(TR_OUTPUT_EMITTED, R32(TR_OUTPUT_EMITTED) + 1u);
#ifdef TR_OUTPUT_V200
                /* Stock e7da0 advances only after a TS packet, not a stop. */
                W32(TR_OUTPUT_USB_WRITE_POS, (producer + 192u) & 0xfffu);
#endif
                if (R8(TR_OUTPUT_CLOCK_STATE) == 1u) {
                    W8(TR_OUTPUT_CLOCK_STATE, 2);
                    W16(0x5028, 0);
                    W32(0x5030, R32(TR_OUTPUT_TIMESTAMP) & R32(TR_OUTPUT_TIMESTAMP_MASK));
                    W16(0x5024, 1);
                }
            } else if (R8(TR_OUTPUT_PACKET_CLASS) == 4u) {
                W32(0x2004, 191);
                W32(0x2000, 0x01000041u);
            } else {
                return result;
            }
            if (R8(TR_OUTPUT_PACKET_FINAL) == 0u) {
                W8(TR_OUTPUT_PACKET_READY, 0);
                W8(TR_OUTPUT_STATE, 1);
                result |= 0x20000u;
            } else {
                W8(TR_OUTPUT_PACKET_READY, 2);
                W8(TR_OUTPUT_STATE, 2);
                result |= 0x40000u;
            }
        }
        /* The generic stop marker closes this single source. Unlike the
         * former remux scheduler, no disabled ES sources have to be awaited. */
        if (R8(TR_OUTPUT_PACKET_READY) == 2u && R8(0xa2420) != 4u) {
            W8(TR_OUTPUT_STATE, 6);
            W32(0x20, 1);
            if (!(R32(0x2000) & 7u)) events |= 4u;
        }
    }
    if ((events & 4u) && R8(TR_OUTPUT_STATE) == 6u) {
        if (R32(0x2000) & 7u) return result;
        W32(0xa2404, R32(0xa2404) | 1u);
        W32(0x40, R32(0x40) | 1u);
    }
    if ((events & 1u) && R8(TR_OUTPUT_STATE) == 6u) {
        W8(0xa2420, 3);
        W8(TR_OUTPUT_STATE, 7);
        W32(0xa2404, R32(0xa2404) & ~1u);
        W32(0x40, R32(0x40) & ~1u);
        W32(0xa3910, R32(TR_OUTPUT_EMITTED));
        W16(0xc0, 0x20);
        result |= 0x80000u;
    }
    return result;
}
