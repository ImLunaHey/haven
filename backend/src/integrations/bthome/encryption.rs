use aes::Aes128;
use ccm::{
    Ccm,
    aead::{AeadInPlace, KeyInit, Nonce, Tag},
    consts::{U4, U13},
};

use super::{ObservedCapability, decode_bthome_v2};

/// Authenticates and decodes an encrypted BTHome v2 service-data value.
pub fn decode(
    data: &[u8],
    mac: &[u8; 6],
    key: &[u8; 16],
) -> Option<(u32, Vec<ObservedCapability>)> {
    type BthomeCipher = Ccm<Aes128, U4, U13>;
    if data.len() < 10 || data[0] & 0b1110_0001 != 0b0100_0001 {
        return None;
    }
    let counter_start = data.len() - 8;
    let mic_start = data.len() - 4;
    let counter_bytes: [u8; 4] = data[counter_start..mic_start].try_into().ok()?;
    let counter = u32::from_le_bytes(counter_bytes);
    let mut nonce_bytes = [0_u8; 13];
    nonce_bytes[..6].copy_from_slice(mac);
    nonce_bytes[6..8].copy_from_slice(&[0xd2, 0xfc]);
    nonce_bytes[8] = data[0];
    nonce_bytes[9..].copy_from_slice(&counter_bytes);
    let cipher = BthomeCipher::new_from_slice(key).ok()?;
    let mut plaintext = data[1..counter_start].to_vec();
    cipher
        .decrypt_in_place_detached(
            Nonce::<BthomeCipher>::from_slice(&nonce_bytes),
            b"",
            &mut plaintext,
            Tag::<BthomeCipher>::from_slice(&data[mic_start..]),
        )
        .ok()?;
    let mut unencrypted = Vec::with_capacity(plaintext.len() + 1);
    unencrypted.push(data[0] & !1);
    unencrypted.extend(plaintext);
    Some((counter, decode_bthome_v2(&unencrypted)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticates_official_encrypted_example() {
        let data = hex::decode("41e445f3c9962b332211006c7c4519").expect("valid fixture");
        let mac: [u8; 6] = hex::decode("5448e68f80a5")
            .expect("valid fixture")
            .try_into()
            .expect("six byte mac");
        let key: [u8; 16] = hex::decode("231d39c1d7cc1ab1aee224cd096db932")
            .expect("valid fixture")
            .try_into()
            .expect("sixteen byte key");
        let (counter, decoded) = decode(&data, &mac, &key).expect("authenticated payload");
        assert_eq!(counter, 0x0011_2233);
        assert_eq!(decoded.len(), 2);
        assert!(
            decoded[0]
                .value
                .number()
                .is_some_and(|value| (value - 25.06).abs() < 1e-9)
        );
        assert!(
            decoded[1]
                .value
                .number()
                .is_some_and(|value| (value - 50.55).abs() < 1e-9)
        );

        let mut tampered = data;
        tampered[2] ^= 1;
        assert!(decode(&tampered, &mac, &key).is_none());
    }
}
