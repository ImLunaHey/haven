pub(crate) const LANGUAGES: &[&str] = &[
    "af", "am", "ar", "bg", "bn", "bs", "ca", "cs", "cy", "da", "de", "el", "en", "es", "et", "eu",
    "fi", "fil", "fr", "gl", "gu", "ha", "hi", "hr", "hu", "id", "is", "it", "iw", "ja", "jw",
    "km", "kn", "ko", "la", "lt", "lv", "ml", "mr", "ms", "my", "ne", "nl", "no", "pa", "pl", "pt",
    "ro", "ru", "si", "sk", "sq", "sr", "su", "sv", "sw", "ta", "te", "th", "tl", "tr", "uk", "ur",
    "vi", "yue", "zh-CN", "zh-cn", "zh-tw", "en-us", "en-ca", "en-uk", "en-gb", "en-au", "en-gh",
    "en-in", "en-ie", "en-nz", "en-ng", "en-ph", "en-za", "en-tz", "fr-ca", "fr-fr", "pt-br",
    "pt-pt", "es-es", "es-us",
];

pub(crate) const TLD_OPTIONS: &[&str] = &[
    "com", "co.uk", "com.au", "ca", "co.in", "ie", "co.za", "fr", "com.br", "pt", "es", "com.mx",
    "de", "it", "nl", "pl", "co.jp", "co.kr", "com.sg", "co.nz", "com.hk", "com.tw", "com.tr",
    "com.ua", "com.vn", "co.id", "co.th", "com.ar", "com.co", "cl",
];

pub(crate) fn supported_language(language: &str) -> bool {
    LANGUAGES.contains(&language)
}

pub(crate) fn valid_tld(tld: &str) -> bool {
    !tld.is_empty()
        && tld.len() <= 12
        && !tld.starts_with('.')
        && !tld.ends_with('.')
        && !tld.contains("..")
        && tld.split('.').all(|part| {
            (2..=3).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_lowercase())
        })
}

pub(crate) fn dialect<'a>(language: &'a str, fallback_tld: &'a str) -> (&'a str, &'a str) {
    match language {
        "en-us" => ("en", "com"),
        "en-gb" | "en-uk" => ("en", "co.uk"),
        "en-au" => ("en", "com.au"),
        "en-ca" => ("en", "ca"),
        "en-in" => ("en", "co.in"),
        "en-ie" => ("en", "ie"),
        "en-za" => ("en", "co.za"),
        "fr-ca" => ("fr", "ca"),
        "fr-fr" => ("fr", "fr"),
        "pt-br" => ("pt", "com.br"),
        "pt-pt" => ("pt", "pt"),
        "es-es" => ("es", "es"),
        "es-us" => ("es", "com"),
        language => (language, fallback_tld),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialects_match_the_upstream_google_translate_contract() {
        assert_eq!(dialect("en-gb", "com"), ("en", "co.uk"));
        assert_eq!(dialect("pt-br", "com"), ("pt", "com.br"));
        assert_eq!(dialect("de", "com"), ("de", "com"));
    }

    #[test]
    fn domains_cannot_escape_the_google_hostname() {
        assert!(valid_tld("co.uk"));
        assert!(valid_tld("com"));
        assert!(!valid_tld("com.evil.example"));
        assert!(!valid_tld("com/path"));
    }
}
