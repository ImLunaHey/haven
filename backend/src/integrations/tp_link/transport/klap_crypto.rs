use aes::{
    Aes128,
    cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit, block_padding::Pkcs7},
};
use cbc::{Decryptor, Encryptor};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256};

use super::TpLinkError;

pub(super) struct KlapSession {
    key: [u8; 16],
    iv: [u8; 12],
    sequence: i32,
    signature_key: [u8; 28],
}

impl KlapSession {
    pub(super) fn new(local: [u8; 16], remote: [u8; 16], auth: Vec<u8>) -> Self {
        let material = [&local[..], &remote[..], &auth[..]].concat();
        let key_hash = Sha256::digest([b"lsk".as_slice(), &material].concat());
        let iv_hash = Sha256::digest([b"iv".as_slice(), &material].concat());
        let signature_hash = Sha256::digest([b"ldk".as_slice(), &material].concat());
        Self {
            key: key_hash[..16].try_into().expect("fixed key length"),
            iv: iv_hash[..12].try_into().expect("fixed IV length"),
            sequence: i32::from_be_bytes(
                iv_hash[28..32].try_into().expect("fixed sequence length"),
            ),
            signature_key: signature_hash[..28]
                .try_into()
                .expect("fixed signature length"),
        }
    }

    pub(super) fn encrypt(&mut self, plain: &[u8]) -> (Vec<u8>, i32) {
        self.sequence = self.sequence.wrapping_add(1);
        let iv = [&self.iv[..], &self.sequence.to_be_bytes()].concat();
        let ciphertext = Encryptor::<Aes128>::new((&self.key).into(), iv.as_slice().into())
            .encrypt_padded_vec_mut::<Pkcs7>(plain);
        let signature = Sha256::digest(
            [
                &self.signature_key[..],
                &self.sequence.to_be_bytes(),
                &ciphertext,
            ]
            .concat(),
        );
        ([&signature[..], &ciphertext].concat(), self.sequence)
    }

    pub(super) fn decrypt(&self, payload: &[u8]) -> Result<Vec<u8>, TpLinkError> {
        if payload.len() < 48 {
            return Err(TpLinkError::InvalidResponse(
                "encrypted payload too short".into(),
            ));
        }
        let ciphertext = &payload[32..];
        let expected = Sha256::digest(
            [
                &self.signature_key[..],
                &self.sequence.to_be_bytes(),
                ciphertext,
            ]
            .concat(),
        );
        if payload[..32] != expected[..] {
            return Err(TpLinkError::InvalidResponse(
                "response signature mismatch".into(),
            ));
        }
        let iv = [&self.iv[..], &self.sequence.to_be_bytes()].concat();
        Decryptor::<Aes128>::new((&self.key).into(), iv.as_slice().into())
            .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
            .map_err(|_| TpLinkError::InvalidResponse("invalid encrypted payload".into()))
    }
}

pub(super) fn auth_hash(username: &str, password: &str, version_two: bool) -> Vec<u8> {
    if version_two {
        Sha256::digest(
            [
                Sha1::digest(username.as_bytes()).as_slice(),
                Sha1::digest(password.as_bytes()).as_slice(),
            ]
            .concat(),
        )
        .to_vec()
    } else {
        Md5::digest(
            [
                Md5::digest(username.as_bytes()).as_slice(),
                Md5::digest(password.as_bytes()).as_slice(),
            ]
            .concat(),
        )
        .to_vec()
    }
}

pub(super) fn handshake_one_hash(
    local: &[u8; 16],
    remote: &[u8; 16],
    auth: &[u8],
    version_two: bool,
) -> [u8; 32] {
    if version_two {
        Sha256::digest([local.as_slice(), remote.as_slice(), auth].concat()).into()
    } else {
        Sha256::digest([local.as_slice(), auth].concat()).into()
    }
}

pub(super) fn handshake_two_hash(
    local: &[u8; 16],
    remote: &[u8; 16],
    auth: &[u8],
    version_two: bool,
) -> Vec<u8> {
    if version_two {
        Sha256::digest([remote.as_slice(), local.as_slice(), auth].concat()).to_vec()
    } else {
        Sha256::digest([remote.as_slice(), auth].concat()).to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_encrypts_and_authenticates_round_trip_payloads() {
        let mut session = KlapSession::new([1; 16], [2; 16], vec![3; 32]);
        let (payload, _) = session.encrypt(b"hello");
        assert_eq!(session.decrypt(&payload).unwrap(), b"hello");
        let mut tampered = payload;
        tampered[0] ^= 1;
        assert!(session.decrypt(&tampered).is_err());
    }
}
