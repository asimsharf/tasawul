use serde_json::Value;
use std::collections::HashMap;

/// Supported languages
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Arabic,
    English,
}

impl Language {
    pub fn as_str(&self) -> &'static str {
        match self {
            Language::Arabic => "ar",
            Language::English => "en",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "en" | "english" => Language::English,
            _ => Language::Arabic, // Default to Arabic
        }
    }

    pub fn is_rtl(&self) -> bool {
        matches!(self, Language::Arabic)
    }
}

/// Internationalization handler
pub struct I18n {
    ar: HashMap<String, Value>,
    en: HashMap<String, Value>,
}

impl I18n {
    /// Create a new I18n instance with embedded translations
    pub fn new() -> Self {
        let ar_json = include_str!("../../../packages/i18n/ar.json");
        let en_json = include_str!("../../../packages/i18n/en.json");

        let ar: HashMap<String, Value> =
            serde_json::from_str(ar_json).unwrap_or_else(|_| HashMap::new());
        let en: HashMap<String, Value> =
            serde_json::from_str(en_json).unwrap_or_else(|_| HashMap::new());

        Self { ar, en }
    }

    /// Translate a key for the given language
    /// Key format: "category.key" (e.g., "auth.invalid_api_key")
    pub fn t(&self, lang: Language, key: &str) -> String {
        let translations = match lang {
            Language::Arabic => &self.ar,
            Language::English => &self.en,
        };

        // Try to get the translation
        if let Some(value) = self.get_nested(translations, key) {
            return value;
        }

        // Fallback: try English if Arabic is missing
        if lang == Language::Arabic {
            if let Some(value) = self.get_nested(&self.en, key) {
                return value;
            }
        }

        // Final fallback: return the key itself
        key.to_string()
    }

    /// Get nested value from JSON object using dot notation
    fn get_nested(&self, map: &HashMap<String, Value>, key: &str) -> Option<String> {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() != 2 {
            return None;
        }

        let category = parts[0];
        let subkey = parts[1];

        map.get(category)
            .and_then(|v| v.as_object())
            .and_then(|obj| obj.get(subkey))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translation_ar() {
        let i18n = I18n::new();
        let msg = i18n.t(Language::Arabic, "auth.invalid_api_key");
        assert!(!msg.is_empty());
        assert_ne!(msg, "auth.invalid_api_key"); // Should be translated
    }

    #[test]
    fn test_translation_en() {
        let i18n = I18n::new();
        let msg = i18n.t(Language::English, "auth.invalid_api_key");
        assert!(!msg.is_empty());
        assert_ne!(msg, "auth.invalid_api_key"); // Should be translated
    }

    #[test]
    fn test_fallback_to_key() {
        let i18n = I18n::new();
        let msg = i18n.t(Language::Arabic, "nonexistent.key");
        assert_eq!(msg, "nonexistent.key"); // Should return key as fallback
    }
}
