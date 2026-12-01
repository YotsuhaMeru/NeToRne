#ifndef TORNE_RAW_OUTPUT_LAYOUT_H
#define TORNE_RAW_OUTPUT_LAYOUT_H

/* Local FR30 worker storage, separate from the USB register address space.
 * The output ABI is shared by image 8 and image 9 of each version. */
#ifdef TR_OUTPUT_V200
#define TR_OUTPUT_CLOCK_STATE       0xa299cu
#define TR_OUTPUT_FEED_STATE        0xa25fau
#define TR_OUTPUT_FEED_CAPACITY     0xa2608u
#define TR_OUTPUT_FEED_POSITION     0xa260cu
#define TR_OUTPUT_FEED_RESERVE      0xa2610u
#define TR_OUTPUT_PACKET_BASE       0xa2604u
#define TR_OUTPUT_STATE             0xa2884u
#define TR_OUTPUT_PACKET_READY      0xa2853u
#define TR_OUTPUT_PACKET_CLASS      0xa28f3u
#define TR_OUTPUT_PACKET_FINAL      0xa28f5u
#define TR_OUTPUT_CLEAR_SIZE        0xa28f6u
#define TR_OUTPUT_CIPHER_SIZE       0xa28f7u
#define TR_OUTPUT_CIPHER_CONTROL    0xa26c0u
#define TR_OUTPUT_SOURCE            0xa285du
#define TR_OUTPUT_PRESERVE_PCR      0xa285cu
#define TR_OUTPUT_SCHEDULED         0xa287cu
#define TR_OUTPUT_EMITTED           0xa2878u
#define TR_OUTPUT_INPUT_TIME        0xa2834u
#define TR_OUTPUT_TIMESTAMP         0xa2864u
#define TR_OUTPUT_TIMESTAMP_FLAGS   0xa2888u
#define TR_OUTPUT_TIMESTAMP_MASK    0xa288cu
#define TR_OUTPUT_NEXT_TIME         0xa2838u
#define TR_OUTPUT_SELECTED_TIME     0xa2860u
#define TR_OUTPUT_LAST_TIME         0xa2868u
#define TR_OUTPUT_CLOCK_RESET       0xa286cu
#define TR_OUTPUT_CLOCK_ORIGIN      0xa29a0u
#define TR_OUTPUT_CLOCK_JUMP        0xa2854u
#define TR_OUTPUT_CLOCK_STEP        0xa2894u
#define TR_OUTPUT_USB_WRITE_POS     0xa2880u
#else
#define TR_OUTPUT_CLOCK_STATE       0xa294cu
#define TR_OUTPUT_FEED_STATE        0xa25f6u
#define TR_OUTPUT_FEED_CAPACITY     0xa2604u
#define TR_OUTPUT_FEED_POSITION     0xa2608u
#define TR_OUTPUT_FEED_RESERVE      0xa260cu
#define TR_OUTPUT_PACKET_BASE       0xa2600u
#define TR_OUTPUT_STATE             0xa2850u
#define TR_OUTPUT_PACKET_READY      0xa2823u
#define TR_OUTPUT_PACKET_CLASS      0xa28afu
#define TR_OUTPUT_PACKET_FINAL      0xa28b1u
#define TR_OUTPUT_CLEAR_SIZE        0xa28b2u
#define TR_OUTPUT_CIPHER_SIZE       0xa28b3u
#define TR_OUTPUT_CIPHER_CONTROL    0xa26b4u
#define TR_OUTPUT_SOURCE            0xa282du
#define TR_OUTPUT_PRESERVE_PCR      0xa282cu
#define TR_OUTPUT_SCHEDULED         0xa284cu
#define TR_OUTPUT_EMITTED           0xa2848u
#define TR_OUTPUT_INPUT_TIME        0xa2804u
#define TR_OUTPUT_TIMESTAMP         0xa2834u
#define TR_OUTPUT_TIMESTAMP_FLAGS   0xa2854u
#define TR_OUTPUT_TIMESTAMP_MASK    0xa2858u
#define TR_OUTPUT_NEXT_TIME         0xa2808u
#define TR_OUTPUT_SELECTED_TIME     0xa2830u
#define TR_OUTPUT_LAST_TIME         0xa2838u
#define TR_OUTPUT_CLOCK_RESET       0xa283cu
#define TR_OUTPUT_CLOCK_ORIGIN      0xa2950u
#define TR_OUTPUT_CLOCK_JUMP        0xa2824u
#define TR_OUTPUT_CLOCK_STEP        0xa2860u
#endif

#endif
