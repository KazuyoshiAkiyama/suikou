use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLanguage {
    Japanese,
    English,
}

pub const OVERRIDE_VARIABLE: &str = "SUIKOU_LANG";
const LOCALE_VARIABLES_BY_PRECEDENCE: [&str; 4] =
    [OVERRIDE_VARIABLE, "LC_ALL", "LC_MESSAGES", "LANG"];

pub fn message_language() -> MessageLanguage {
    static LANGUAGE: OnceLock<MessageLanguage> = OnceLock::new();
    *LANGUAGE.get_or_init(|| {
        language_of_locale(
            LOCALE_VARIABLES_BY_PRECEDENCE
                .iter()
                .filter_map(|name| std::env::var(name).ok())
                .find(|value| !value.is_empty())
                .as_deref(),
        )
    })
}

fn language_of_locale(locale: Option<&str>) -> MessageLanguage {
    let language_code = locale
        .unwrap_or_default()
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or_default();
    if language_code.eq_ignore_ascii_case("ja") {
        MessageLanguage::Japanese
    } else {
        MessageLanguage::English
    }
}

#[macro_export]
macro_rules! tr {
    ($ja:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $crate::locale::message_language() {
            $crate::locale::MessageLanguage::Japanese => format!($ja $(, $arg)*),
            $crate::locale::MessageLanguage::English => format!($en $(, $arg)*),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_japanese_locale_selects_japanese_messages() {
        for locale in ["ja", "ja_JP.UTF-8", "ja_JP.eucJP", "ja-JP"] {
            assert_eq!(
                language_of_locale(Some(locale)),
                MessageLanguage::Japanese,
                "{locale}"
            );
        }
    }

    #[test]
    fn any_other_locale_and_no_locale_select_english_messages() {
        for locale in [
            Some("en_US.UTF-8"),
            Some("C"),
            Some("POSIX"),
            Some("de_DE"),
            Some("jam"),
            None,
        ] {
            assert_eq!(
                language_of_locale(locale),
                MessageLanguage::English,
                "{locale:?}"
            );
        }
    }
}
