use anyhow::{Context, Result, ensure};

const HEADER_SIZE: usize = 36;
const SOURCE: u32 = 0x4841_5645;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Packet {
    pub message_type: u16,
    pub payload: Vec<u8>,
}

pub(super) fn encode(
    target: [u8; 8],
    sequence: u8,
    message_type: u16,
    payload: &[u8],
    acknowledge: bool,
) -> Result<Vec<u8>> {
    let size = HEADER_SIZE
        .checked_add(payload.len())
        .context("LIFX packet size overflow")?;
    ensure!(size <= u16::MAX as usize, "LIFX packet was too large");
    let mut packet = vec![0_u8; size];
    packet[0..2].copy_from_slice(&(size as u16).to_le_bytes());
    packet[2..4].copy_from_slice(&0x1400_u16.to_le_bytes());
    packet[4..8].copy_from_slice(&SOURCE.to_le_bytes());
    packet[8..16].copy_from_slice(&target);
    packet[22] = if acknowledge { 0b10 } else { 0b01 };
    packet[23] = sequence;
    packet[32..34].copy_from_slice(&message_type.to_le_bytes());
    packet[HEADER_SIZE..].copy_from_slice(payload);
    Ok(packet)
}

pub(super) fn decode(bytes: &[u8]) -> Result<Packet> {
    ensure!(bytes.len() >= HEADER_SIZE, "LIFX packet was truncated");
    let declared = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
    ensure!(
        (HEADER_SIZE..=bytes.len()).contains(&declared),
        "LIFX packet size was invalid"
    );
    Ok(Packet {
        message_type: u16::from_le_bytes([bytes[32], bytes[33]]),
        payload: bytes[HEADER_SIZE..declared].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_round_trips_with_target_and_payload() {
        let bytes = encode([1, 2, 3, 4, 5, 6, 0, 0], 7, 102, &[9, 8, 7], true).expect("encode");
        assert_eq!(&bytes[8..16], &[1, 2, 3, 4, 5, 6, 0, 0]);
        assert_eq!(bytes[23], 7);
        assert_eq!(
            decode(&bytes).expect("decode"),
            Packet {
                message_type: 102,
                payload: vec![9, 8, 7]
            }
        );
    }
}
