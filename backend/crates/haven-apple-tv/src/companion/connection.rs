use crate::{Error, Result};
use apple_opack::Value;
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit,
    aead::{Aead, Payload},
};
use std::net::{IpAddr, SocketAddr};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

const AUTH_TAG_LENGTH: usize = 16;

pub(super) struct Connection {
    stream: TcpStream,
    cipher: Option<Cipher>,
}

struct Cipher {
    output: ChaCha20Poly1305,
    input: ChaCha20Poly1305,
    output_counter: u128,
    input_counter: u128,
}

impl Connection {
    pub(super) async fn connect(address: IpAddr, port: u16) -> Result<Self> {
        let stream = tokio::time::timeout(
            std::time::Duration::from_secs(8),
            TcpStream::connect(SocketAddr::new(address, port)),
        )
        .await
        .map_err(|_| Error::Protocol("Companion connection timed out".into()))??;
        Ok(Self {
            stream,
            cipher: None,
        })
    }

    pub(super) fn enable_encryption(&mut self, output_key: &[u8; 32], input_key: &[u8; 32]) {
        self.cipher = Some(Cipher {
            output: ChaCha20Poly1305::new(output_key.into()),
            input: ChaCha20Poly1305::new(input_key.into()),
            output_counter: 0,
            input_counter: 0,
        });
    }

    pub(super) async fn auth_exchange(
        &mut self,
        send_frame: u8,
        response_frame: u8,
        value: Value,
    ) -> Result<Value> {
        self.write_opack(send_frame, &value).await?;
        loop {
            let (frame, response) = self.read_opack().await?;
            if frame == response_frame {
                return Ok(response);
            }
        }
    }

    pub(super) async fn write_opack(&mut self, frame: u8, value: &Value) -> Result<()> {
        let payload = apple_opack::pack(value)
            .map_err(|error| Error::Protocol(format!("could not encode OPACK: {error}")))?;
        self.write_frame(frame, &payload).await
    }

    pub(super) async fn read_opack(&mut self) -> Result<(u8, Value)> {
        let (frame, payload) = self.read_frame().await?;
        let (value, trailing) = apple_opack::unpack(&payload)
            .map_err(|error| Error::Protocol(format!("could not decode OPACK: {error}")))?;
        if !trailing.is_empty() {
            return Err(Error::Protocol(
                "OPACK frame contains trailing bytes".into(),
            ));
        }
        Ok((frame, value))
    }

    async fn write_frame(&mut self, frame: u8, payload: &[u8]) -> Result<()> {
        let length = payload.len()
            + if self.cipher.is_some() && !payload.is_empty() {
                AUTH_TAG_LENGTH
            } else {
                0
            };
        if length > 0xFF_FFFF {
            return Err(Error::Protocol("Companion frame is too large".into()));
        }
        let mut header = [0u8; 4];
        header[0] = frame;
        header[1..].copy_from_slice(&(length as u32).to_be_bytes()[1..]);
        let encrypted;
        let bytes = if let Some(cipher) = &mut self.cipher {
            if payload.is_empty() {
                payload
            } else {
                let output_nonce = nonce(cipher.output_counter);
                encrypted = cipher
                    .output
                    .encrypt(
                        (&output_nonce).into(),
                        Payload {
                            msg: payload,
                            aad: &header,
                        },
                    )
                    .map_err(|_| Error::Protocol("could not encrypt Companion frame".into()))?;
                cipher.output_counter = cipher.output_counter.wrapping_add(1);
                &encrypted
            }
        } else {
            payload
        };
        self.stream.write_all(&header).await?;
        self.stream.write_all(bytes).await?;
        Ok(())
    }

    async fn read_frame(&mut self) -> Result<(u8, Vec<u8>)> {
        let mut header = [0u8; 4];
        self.stream.read_exact(&mut header).await?;
        let length = u32::from_be_bytes([0, header[1], header[2], header[3]]) as usize;
        let mut payload = vec![0u8; length];
        self.stream.read_exact(&mut payload).await?;
        if let Some(cipher) = &mut self.cipher {
            if !payload.is_empty() {
                let input_nonce = nonce(cipher.input_counter);
                payload = cipher
                    .input
                    .decrypt(
                        (&input_nonce).into(),
                        Payload {
                            msg: &payload,
                            aad: &header,
                        },
                    )
                    .map_err(|_| {
                        Error::Protocol("could not authenticate Companion frame".into())
                    })?;
                cipher.input_counter = cipher.input_counter.wrapping_add(1);
            }
        }
        Ok((header[0], payload))
    }
}

fn nonce(counter: u128) -> [u8; 12] {
    let bytes = counter.to_le_bytes();
    let mut nonce = [0; 12];
    nonce.copy_from_slice(&bytes[..12]);
    nonce
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_nonce_is_a_twelve_byte_little_endian_counter() {
        assert_eq!(nonce(1), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
}
