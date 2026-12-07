use std::collections::HashMap;

/// All supported languages embedded at compile time from `src/Resources/Localization/*.json`.
pub const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", include_str!("../../../src/Resources/Localization/English.json")),
    ("sq", "Albanian", include_str!("../../../src/Resources/Localization/Albanian.json")),
    ("ar", "Arabic", include_str!("../../../src/Resources/Localization/Arabic.json")),
    ("bg", "Bulgarian", include_str!("../../../src/Resources/Localization/Bulgarian.json")),
    ("zh-Hans", "Chinese (Simplified)", include_str!("../../../src/Resources/Localization/Chinese (Simplified).json")),
    ("zh-Hant", "Chinese (Traditional)", include_str!("../../../src/Resources/Localization/Chinese (Traditional).json")),
    ("nl", "Dutch", include_str!("../../../src/Resources/Localization/Dutch.json")),
    ("fr", "French", include_str!("../../../src/Resources/Localization/French.json")),
    ("de", "German", include_str!("../../../src/Resources/Localization/German.json")),
    ("el", "Greek", include_str!("../../../src/Resources/Localization/Greek.json")),
    ("he", "Hebrew", include_str!("../../../src/Resources/Localization/Hebrew.json")),
    ("hu", "Hungarian", include_str!("../../../src/Resources/Localization/Hungarian.json")),
    ("id", "Indonesian", include_str!("../../../src/Resources/Localization/Indonesian.json")),
    ("ga", "Irish", include_str!("../../../src/Resources/Localization/Irish.json")),
    ("it", "Italian", include_str!("../../../src/Resources/Localization/Italian.json")),
    ("ja", "Japanese", include_str!("../../../src/Resources/Localization/Japanese.json")),
    ("ko", "Korean", include_str!("../../../src/Resources/Localization/Korean.json")),
    ("mk", "Macedonian", include_str!("../../../src/Resources/Localization/Macedonian.json")),
    ("nb", "Norwegian", include_str!("../../../src/Resources/Localization/Norwegian.json")),
    ("fa", "Persian", include_str!("../../../src/Resources/Localization/Persian.json")),
    ("pl", "Polish", include_str!("../../../src/Resources/Localization/Polish.json")),
    ("pt-BR", "Portuguese (Brazil)", include_str!("../../../src/Resources/Localization/Portuguese (Brazil).json")),
    ("pt-PT", "Portuguese (Portugal)", include_str!("../../../src/Resources/Localization/Portuguese (Portugal).json")),
    ("ru", "Russian", include_str!("../../../src/Resources/Localization/Russian.json")),
    ("sr-Cyrl", "Serbian (Cyrillic)", include_str!("../../../src/Resources/Localization/Serbian (Cyrillic).json")),
    ("sr-Latn", "Serbian (Latin)", include_str!("../../../src/Resources/Localization/Serbian (Latin).json")),
    ("sl", "Slovenian", include_str!("../../../src/Resources/Localization/Slovenian.json")),
    ("es", "Spanish", include_str!("../../../src/Resources/Localization/Spanish.json")),
    ("th", "Thai", include_str!("../../../src/Resources/Localization/Thai.json")),
    ("tr", "Turkish", include_str!("../../../src/Resources/Localization/Turkish.json")),
    ("uk", "Ukrainian", include_str!("../../../src/Resources/Localization/Ukrainian.json")),
];

/// Lightweight compile-time-embedded localizer with English fallback.
#[derive(Debug, Clone)]
pub struct Localizer {
    code: String,
    strings: HashMap<String, String>,
    fallback: HashMap<String, String>,
}

impl Default for Localizer {
    fn default() -> Self {
        Self::new("en")
    }
}

impl Localizer {
    pub fn new(lang_code: &str) -> Self {
        let fallback: HashMap<String, String> =
            serde_json::from_str(LANGUAGES[0].2.trim_start_matches('\u{feff}')).unwrap_or_default();

        let (resolved_code, json) = LANGUAGES
            .iter()
            .find(|(code, name, _)| {
                code.eq_ignore_ascii_case(lang_code) || name.eq_ignore_ascii_case(lang_code)
            })
            .map(|(code, _, json)| (*code, *json))
            .unwrap_or(("en", LANGUAGES[0].2));

        let strings: HashMap<String, String> =
            serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap_or_default();

        Self {
            code: resolved_code.to_string(),
            strings,
            fallback,
        }
    }

    pub fn language_code(&self) -> &str {
        &self.code
    }

    pub fn language_name(&self) -> &'static str {
        LANGUAGES
            .iter()
            .find(|(c, _, _)| *c == self.code)
            .map(|(_, n, _)| *n)
            .unwrap_or("English")
    }

    /// Look up a localization key, falling back to English or the key itself.
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings
            .get(key)
            .or_else(|| self.fallback.get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Format a `{0}` placeholder in a localized string.
    pub fn format1(&self, key: &str, arg0: &str) -> String {
        self.get(key).replace("{0}", arg0)
    }
}
