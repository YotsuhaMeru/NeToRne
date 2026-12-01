use crate::crypto::decrypt_media;
use anyhow::{bail, ensure, Result};
use serde::Serialize;

const FRAME_SIZE: usize = 192;
const PACKET_SIZE: usize = 188;
const PREFIX_SIZE: usize = FRAME_SIZE - PACKET_SIZE;
const INITIAL_SYNC_LIMIT: usize = 64 * 1024;

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut index = 0;
    while index < table.len() {
        let mut crc = index as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ ((crc & 1).wrapping_neg() & 0xedb8_8320);
            bit += 1;
        }
        table[index] = crc;
        index += 1;
    }
    table
};

fn packet_crc(packet: &[u8]) -> u32 {
    !packet.iter().fold(u32::MAX, |crc, byte| {
        (crc >> 8) ^ CRC_TABLE[((crc as u8) ^ byte) as usize]
    })
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub packets: u64,
    pub media_encrypted_packets: u64,
    pub crc_verified_packets: u64,
    pub trailing_bytes: usize,
    #[serde(skip_serializing_if = "is_zero")]
    pub initial_discarded_bytes: usize,
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

pub struct Converter {
    key: Vec<u8>,
    iv: Vec<u8>,
    preserve_scrambling: bool,
    framing_locked: bool,
    seek_startup_prefix: bool,
    pub pending: Vec<u8>,
    pub stats: Stats,
}
impl Converter {
    pub fn new(key: Vec<u8>, iv: Vec<u8>, preserve_scrambling: bool) -> Result<Self> {
        ensure!(
            key.len() == 16 && iv.len() == 16,
            "Media AES requires a 16-byte key and IV"
        );
        Ok(Self {
            key,
            iv,
            preserve_scrambling,
            framing_locked: !preserve_scrambling,
            seek_startup_prefix: false,
            pending: Vec::new(),
            stats: Stats::default(),
        })
    }

    pub fn seek_initial_sync(&mut self) {
        self.framing_locked = false;
        self.seek_startup_prefix = true;
    }

    pub fn feed(&mut self, chunk: &[u8]) -> Result<Vec<u8>> {
        self.pending.extend_from_slice(chunk);
        if !self.framing_locked && self.seek_startup_prefix {
            // USB streams on 2.00 can begin inside a frame. Require four
            // valid headers once and keep strict validation after that.
            let scan = &self.pending[..self.pending.len().min(INITIAL_SYNC_LIMIT)];
            let offset = scan.windows(4 * FRAME_SIZE).position(|frames| {
                frames.chunks_exact(FRAME_SIZE).all(|frame| {
                    let packet = &frame[PREFIX_SIZE..];
                    let control = (packet[3] >> 4) & 3;
                    packet[0] == 0x47
                        && control != 0
                        && (control & 2 == 0 || 5 + packet[4] as usize <= PACKET_SIZE)
                })
            });
            let Some(offset) = offset else {
                ensure!(
                    scan.len() < INITIAL_SYNC_LIMIT,
                    "Initial media framing not found within 64 KiB"
                );
                self.stats.trailing_bytes = self.pending.len();
                return Ok(Vec::new());
            };
            self.pending.drain(..offset);
            self.stats.initial_discarded_bytes = offset;
            self.framing_locked = true;
        }
        if !self.framing_locked {
            // A new session can start partway through a packet from the old session.
            if self.pending.len() < 3 * FRAME_SIZE + PREFIX_SIZE {
                self.stats.trailing_bytes = self.pending.len();
                return Ok(Vec::new());
            }
            let offset = (0..FRAME_SIZE)
                .find(|offset| {
                    (0..3).all(|n| self.pending[offset + n * FRAME_SIZE + PREFIX_SIZE] == 0x47)
                })
                .ok_or_else(|| anyhow::anyhow!("Media packet sync not found"))?;
            self.pending.drain(..offset);
            self.framing_locked = true;
        }
        let complete = self.pending.len() / FRAME_SIZE * FRAME_SIZE;
        let mut out = Vec::with_capacity(complete / FRAME_SIZE * PACKET_SIZE);
        for frame in self.pending[..complete].chunks_exact_mut(FRAME_SIZE) {
            let (prefix, packet) = frame.split_at_mut(PREFIX_SIZE);
            ensure!(packet[0] == 0x47, "Media packet sync lost");
            let control = (packet[3] >> 4) & 3;
            ensure!(
                self.preserve_scrambling || control != 0,
                "Invalid adaptation-field control"
            );
            let start = 4 + if control & 2 != 0 {
                1 + packet[4] as usize
            } else {
                0
            };
            if self.preserve_scrambling {
                // The USB transport wraps payloads with media AES independently of
                // the broadcast scrambling flag. Preserve that flag for a B25 decoder.
                let pid = u16::from_be_bytes([packet[1] & 0x1f, packet[2]]);
                if pid != 0x1fff && control != 2 && start < PACKET_SIZE {
                    decrypt_media(&mut packet[start..], &self.key, &self.iv)?;
                    self.stats.media_encrypted_packets += 1;
                }
                ensure!(
                    packet_crc(packet) == u32::from_be_bytes(prefix.try_into().unwrap()),
                    "Media packet CRC mismatch"
                );
                self.stats.crc_verified_packets += 1;
            } else {
                ensure!(start <= PACKET_SIZE, "Adaptation field exceeds packet");
                match packet[3] >> 6 {
                    1 if control & 1 != 0 => {
                        decrypt_media(&mut packet[start..], &self.key, &self.iv)?;
                        packet[3] &= 0x3f;
                        self.stats.media_encrypted_packets += 1;
                    }
                    2 | 3 => bail!("Unexpected broadcast scrambling in remuxed TS"),
                    _ => (),
                }
            }
            out.extend_from_slice(packet);
            self.stats.packets += 1;
        }
        self.pending.drain(..complete);
        self.stats.trailing_bytes = self.pending.len();
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::cbc;
    fn frame() -> Vec<u8> {
        let mut f = vec![0; 192];
        f[4] = 0x47;
        f[7] = 0x10;
        f
    }
    #[test]
    fn arbitrary_usb_boundaries_and_encryption() {
        let mut encrypted = frame();
        let key = vec![3; 16];
        let iv = vec![7; 16];
        encrypted[7] = 0x70; // media scramble=1, adaptation + payload
        encrypted[8] = 7; // payload length 176, exactly eleven AES blocks
        for (n, b) in encrypted[16..].iter_mut().enumerate() {
            *b = n as u8;
        }
        let mut expected = encrypted[4..].to_vec();
        expected[3] &= 0x3f;
        cbc(&mut encrypted[16..], &key, &iv, true).unwrap();
        let mut converter = Converter::new(key, iv, false).unwrap();
        let mut actual = Vec::new();
        for chunk in encrypted.chunks(7) {
            actual.extend(converter.feed(chunk).unwrap());
        }
        assert_eq!(actual, expected);
        assert_eq!(converter.stats.packets, 1);
        assert_eq!(converter.stats.media_encrypted_packets, 1);
        assert_eq!(converter.stats.trailing_bytes, 0);
    }
    #[test]
    fn v200_acquires_framing_once() {
        let mut stream = vec![0x22; 128];
        stream.extend(frame().repeat(4));
        let mut converter = Converter::new(vec![0; 16], vec![0; 16], false).unwrap();
        converter.seek_initial_sync();
        let mut output = Vec::new();
        for chunk in stream.chunks(7) {
            output.extend(converter.feed(chunk).unwrap());
        }
        assert_eq!(output, frame()[PREFIX_SIZE..].repeat(4));
        assert_eq!(converter.stats.initial_discarded_bytes, 128);
        assert!(converter.feed(&[0; FRAME_SIZE]).is_err());

        let mut converter = Converter::new(vec![0; 16], vec![0; 16], false).unwrap();
        converter.seek_initial_sync();
        assert!(converter.feed(&vec![0; INITIAL_SYNC_LIMIT]).is_err());
    }

    #[test]
    fn reject_bad_packets() {
        for field in [0x00, 0x90, 0xd0] {
            let mut f = frame();
            f[7] = field;
            assert!(Converter::new(vec![0; 16], vec![0; 16], false)
                .unwrap()
                .feed(&f)
                .is_err());
        }
        let mut f = frame();
        f[7] = 0x30;
        f[8] = 184;
        assert!(Converter::new(vec![0; 16], vec![0; 16], false)
            .unwrap()
            .feed(&f)
            .is_err());
    }

    #[test]
    fn raw_frames_preserve_broadcast_scrambling_and_verify_crc() {
        let key = vec![3; 16];
        let iv = vec![7; 16];
        let mut wrapped = frame();
        wrapped[7] = 0xb0;
        wrapped[8] = 7; // adaptation field plus 176 bytes of payload
        wrapped[16..].fill(42);
        let packet = wrapped[PREFIX_SIZE..].to_vec();
        wrapped[..PREFIX_SIZE].copy_from_slice(&packet_crc(&packet).to_be_bytes());
        cbc(&mut wrapped[16..], &key, &iv, true).unwrap();

        let mut stream = vec![0; 23];
        stream.extend(wrapped.repeat(4));
        for extended_sync in [false, true] {
            let mut converter = Converter::new(key.clone(), iv.clone(), true).unwrap();
            if extended_sync {
                converter.seek_initial_sync();
            }
            let mut actual = Vec::new();
            for chunk in stream.chunks(43) {
                actual.extend(converter.feed(chunk).unwrap());
            }
            assert_eq!(actual, packet.repeat(4));
            assert_eq!(converter.stats.crc_verified_packets, 4);
            assert_eq!(converter.stats.trailing_bytes, 0);

            let mut damaged = wrapped.clone();
            damaged[0] ^= 1;
            let err = converter.feed(&damaged).unwrap_err();
            assert!(err.to_string().contains("CRC"));
        }
    }
}
