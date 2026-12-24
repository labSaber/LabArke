// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Which of Arke's languages a system locale stands for: the same rules on every system, fed the
//! locale names each system reports. Which names stand for which language is in `arke_lang`.

/// The locale of Arke's for a system locale name (`zh-HK`, `en-US`, `pt_PT`), or `None` for a
/// language Arke has no translation in. The rules are the entries of [`arke_lang::LANGS`].
pub(crate) fn display_locale_for(name: &str) -> Option<&'static str> {
    arke_lang::for_system(name).map(|lang| lang.code)
}

/// [`display_locale_for`], with English for a language Arke has no texts in, as the systems'
/// `system_locale` has it.
#[cfg(test)]
fn locale_for(system: &str) -> &'static str {
    display_locale_for(system).unwrap_or(arke_lang::FALLBACK)
}

/// Locale text is laid out in for UI language `ui` on a system whose user locale is `system`
/// (as the system's `user_locale_name` reports it), or `None` to keep the system's.
///
/// DirectWrite picks the font for characters the UI font lacks by this locale. A CJK UI language
/// sets its own locale unless the system's is already of that language, which keeps its region
/// (`zh-HK` for a Simplified UI on a Hong Kong system). Other UI languages keep the system's: the
/// file names on it are most likely written in its language.
pub fn text_locale(ui: &str, system: &str) -> Option<&'static str> {
    let lang = arke_lang::find(ui)?;
    let own = lang.text_locale?;
    // The system's own locale is of this language, with a region or script it keeps. A bare
    // language says no script where the entry says so (`zh`).
    let has_region = system.contains(['-', '_']);
    let same = arke_lang::for_system(system) == Some(lang) && (own.bare_counts || has_region);
    (!same).then_some(own.tag)
}

#[cfg(test)]
mod tests {
    use super::{display_locale_for, locale_for, text_locale};

    #[test]
    fn display_language_without_a_translation_is_none() {
        assert_eq!(display_locale_for("zh-CN"), Some("zh-CN"));
        assert_eq!(display_locale_for("zh-TW"), Some("zh-CN"));
        assert_eq!(display_locale_for("en-US"), None);
        assert_eq!(display_locale_for("fr-FR"), None);
        assert_eq!(display_locale_for("nl-NL"), None);
    }

    /// Simplified Chinese lays text out in its own locale, unless the system's is already
    /// Chinese; the English fallback keeps the system's.
    #[test]
    fn maps_ui_languages_to_text_locales() {
        for system in ["en-US", "zh-TW", "ja-JP", "ko-KR", "de-DE", ""] {
            assert_eq!(text_locale("zh-CN", system), Some("zh-CN"), "{system}");
        }
        for (ui, system) in [
            ("zh-CN", "zh-CN"),
            ("zh-CN", "zh-SG"),
            ("zh-CN", "zh-Hans-HK"),
        ] {
            assert_eq!(text_locale(ui, system), None, "{ui} on {system}");
        }
        for ui in ["en", "de", "ja", ""] {
            for system in ["en-US", "zh-TW", "zh-CN", "ja-JP"] {
                assert_eq!(text_locale(ui, system), None, "{ui} on {system}");
            }
        }
    }

    /// Every entry of the list works through the three functions: its code is its own locale,
    /// and its text locale is the entry's, for a system that isn't of its language.
    #[test]
    fn every_language_of_the_list_is_mapped() {
        for lang in arke_lang::LANGS {
            assert_eq!(locale_for(lang.code), lang.code);
            assert_eq!(display_locale_for(lang.code), Some(lang.code));
            assert_eq!(
                text_locale(lang.code, "xx-XX"),
                lang.text_locale.map(|own| own.tag),
                "{}",
                lang.code
            );
        }
    }

    #[test]
    fn maps_system_locales_to_ui_languages() {
        for cn in [
            "zh-CN",
            "zh-SG",
            "zh-Hans",
            "zh-Hans-CN",
            "zh-Hans-HK",
            "zh-TW",
            "zh-HK",
            "zh-MO",
            "zh",
            "ZH-cn",
        ] {
            assert_eq!(locale_for(cn), "zh-CN", "{cn}");
        }
        for other in [
            "en-US", "", "ja-JP", "de-DE", "es-ES", "pt-BR", "ru-RU", "fr-FR", "ko-KR",
            "th-TH", "zhx", "dex", "jav", "frx", "rus", "kok-IN", "thx",
        ] {
            assert_eq!(locale_for(other), "en", "{other}");
        }
    }
}
