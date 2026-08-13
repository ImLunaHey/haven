use super::connection::Connection;
use crate::{Error, Result, credentials::HapCredentials};
use apple_opack::{Value, opack_dict};
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit,
    aead::{Aead, Payload},
};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use hap_tlv8::{Tlv8Map, Tlv8Writer};
use hkdf::Hkdf;
use sha2::Sha512;
use x25519_dalek::{PublicKey, StaticSecret};

const FRAME_PAIR_VERIFY_START: u8 = 5;
const FRAME_PAIR_VERIFY_NEXT: u8 = 6;
const IDENTIFIER: u8 = 1;
const PUBLIC_KEY: u8 = 3;
const ENCRYPTED_DATA: u8 = 5;
const STATE: u8 = 6;
const ERROR: u8 = 7;
const SIGNATURE: u8 = 10;

pub(super) async fn pair_verify(
    connection: &mut Connection,
    credentials: &HapCredentials,
) -> Result<()> {
    let mut secret_bytes = [0u8; 32];
    rand::fill(&mut secret_bytes);
    let secret = StaticSecret::from(secret_bytes);
    let public = PublicKey::from(&secret);
    let m1 = tlv(&[(STATE, &[1]), (PUBLIC_KEY, public.as_bytes())]);
    let response = connection
        .auth_exchange(
            FRAME_PAIR_VERIFY_START,
            FRAME_PAIR_VERIFY_NEXT,
            opack_dict! {
                "_pd" => m1,
                "_auTy" => 4u64,
            },
        )
        .await?;
    let map = pairing_map(&response)?;
    check_pairing_error(&map)?;
    let server_public: [u8; 32] = required(&map, PUBLIC_KEY, "server public key")?
        .try_into()
        .map_err(|_| Error::Pairing("server public key is not 32 bytes".into()))?;
    let shared = secret
        .diffie_hellman(&PublicKey::from(server_public))
        .to_bytes();
    let verify_key = derive(
        &shared,
        b"Pair-Verify-Encrypt-Salt",
        b"Pair-Verify-Encrypt-Info",
    )?;
    let plaintext = decrypt(
        &verify_key,
        b"PV-Msg02",
        required(&map, ENCRYPTED_DATA, "encrypted verification data")?,
    )?;
    let verified = Tlv8Map::parse(&plaintext).map_err(|error| Error::Pairing(error.to_string()))?;
    let accessory_id = required(&verified, IDENTIFIER, "accessory identifier")?;
    if accessory_id != credentials.accessory_id {
        return Err(Error::Pairing(
            "accessory identifier does not match stored pairing".into(),
        ));
    }
    let signature: [u8; 64] = required(&verified, SIGNATURE, "accessory signature")?
        .try_into()
        .map_err(|_| Error::Pairing("accessory signature is not 64 bytes".into()))?;
    let mut signed = Vec::new();
    signed.extend_from_slice(&server_public);
    signed.extend_from_slice(accessory_id);
    signed.extend_from_slice(public.as_bytes());
    VerifyingKey::from_bytes(&credentials.accessory_public_key)
        .and_then(|key| {
            key.verify_strict(&signed, &ed25519_dalek::Signature::from_bytes(&signature))
        })
        .map_err(|_| Error::Pairing("accessory signature verification failed".into()))?;
    let signing = SigningKey::from_bytes(&credentials.controller_secret_key);
    let mut controller_info = Vec::new();
    controller_info.extend_from_slice(public.as_bytes());
    controller_info.extend_from_slice(&credentials.controller_id);
    controller_info.extend_from_slice(&server_public);
    let controller_signature = signing.sign(&controller_info).to_bytes();
    let sub_tlv = tlv(&[
        (IDENTIFIER, &credentials.controller_id),
        (SIGNATURE, &controller_signature),
    ]);
    let encrypted = encrypt(&verify_key, b"PV-Msg03", &sub_tlv)?;
    let m3 = tlv(&[(STATE, &[3]), (ENCRYPTED_DATA, &encrypted)]);
    let response = connection
        .auth_exchange(
            FRAME_PAIR_VERIFY_NEXT,
            FRAME_PAIR_VERIFY_NEXT,
            opack_dict! { "_pd" => m3 },
        )
        .await?;
    let final_map = pairing_map(&response)?;
    check_pairing_error(&final_map)?;
    if required(&final_map, STATE, "final pairing state")? != [4] {
        return Err(Error::Pairing("unexpected final pairing state".into()));
    }
    let output = derive(&shared, b"", b"ClientEncrypt-main")?;
    let input = derive(&shared, b"", b"ServerEncrypt-main")?;
    connection.enable_encryption(&output, &input);
    Ok(())
}

fn pairing_map(value: &Value) -> Result<Tlv8Map> {
    let bytes = value
        .get("_pd")
        .and_then(Value::as_bytes)
        .ok_or_else(|| Error::Pairing("verification response has no pairing data".into()))?;
    Tlv8Map::parse(bytes).map_err(|error| Error::Pairing(error.to_string()))
}

fn required<'a>(map: &'a Tlv8Map, key: u8, name: &str) -> Result<&'a [u8]> {
    map.get(key)
        .ok_or_else(|| Error::Pairing(format!("verification response has no {name}")))
}

fn check_pairing_error(map: &Tlv8Map) -> Result<()> {
    if let Some(error) = map.get(ERROR).and_then(|value| value.first()) {
        return Err(Error::Pairing(format!(
            "Apple TV rejected verification with code {error}"
        )));
    }
    Ok(())
}

fn derive(shared: &[u8], salt: &[u8], info: &[u8]) -> Result<[u8; 32]> {
    let mut output = [0u8; 32];
    Hkdf::<Sha512>::new(Some(salt), shared)
        .expand(info, &mut output)
        .map_err(|_| Error::Pairing("could not derive session key".into()))?;
    Ok(output)
}

fn encrypt(key: &[u8; 32], label: &[u8; 8], plaintext: &[u8]) -> Result<Vec<u8>> {
    let nonce = pairing_nonce(label);
    ChaCha20Poly1305::new(key.into())
        .encrypt(
            (&nonce).into(),
            Payload {
                msg: plaintext,
                aad: b"",
            },
        )
        .map_err(|_| Error::Pairing("could not encrypt verification message".into()))
}

fn decrypt(key: &[u8; 32], label: &[u8; 8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    let nonce = pairing_nonce(label);
    ChaCha20Poly1305::new(key.into())
        .decrypt(
            (&nonce).into(),
            Payload {
                msg: ciphertext,
                aad: b"",
            },
        )
        .map_err(|_| Error::Pairing("could not authenticate verification message".into()))
}

fn pairing_nonce(label: &[u8; 8]) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[4..].copy_from_slice(label);
    nonce
}

fn tlv(entries: &[(u8, &[u8])]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut writer = Tlv8Writer::new(&mut output);
    for (key, value) in entries {
        writer.push(*key, value);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_nonce_has_the_hap_four_byte_prefix() {
        assert_eq!(&pairing_nonce(b"PV-Msg02")[4..], b"PV-Msg02");
    }
}
