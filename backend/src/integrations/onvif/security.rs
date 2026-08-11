use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, SecondsFormat, Utc};
use rand::RngExt as _;
use sha1::{Digest, Sha1};

pub(super) fn username_token(username: &str, password: &str) -> String {
    let nonce = rand::rng().random::<[u8; 20]>();
    token_with(&nonce, Utc::now(), username, password)
}

fn token_with(nonce: &[u8], created: DateTime<Utc>, username: &str, password: &str) -> String {
    let created = created.to_rfc3339_opts(SecondsFormat::Millis, true);
    let mut digest = Sha1::new();
    digest.update(nonce);
    digest.update(created.as_bytes());
    digest.update(password.as_bytes());
    let password_digest = STANDARD.encode(digest.finalize());
    format!(
        "<wsse:Security s:mustUnderstand=\"1\" xmlns:wsse=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd\" xmlns:wsu=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\"><wsse:UsernameToken><wsse:Username>{}</wsse:Username><wsse:Password Type=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest\">{password_digest}</wsse:Password><wsse:Nonce EncodingType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary\">{}</wsse:Nonce><wsu:Created>{created}</wsu:Created></wsse:UsernameToken></wsse:Security>",
        escaped(username),
        STANDARD.encode(nonce),
    )
}

fn escaped(value: &str) -> String {
    quick_xml::escape::escape(value).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;

    #[test]
    fn authors_ws_security_digest_without_exposing_the_password() {
        let created = Utc
            .with_ymd_and_hms(2026, 8, 11, 10, 30, 0)
            .single()
            .expect("timestamp");
        let token = token_with(b"01234567890123456789", created, "cam&era", "secret");
        assert!(token.contains("cam&amp;era"));
        assert!(token.contains("2026-08-11T10:30:00.000Z"));
        assert!(token.contains("PasswordDigest"));
        assert!(!token.contains("secret"));
        assert_eq!(
            token.matches("<wsse:UsernameToken>").count(),
            1,
            "one token is sent per request"
        );
    }
}
