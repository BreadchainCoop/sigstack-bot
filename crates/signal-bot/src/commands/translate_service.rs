//! Shared translation helpers for `!translate` and in-chat auto-translate.

use crate::commands::translate_lang::Language;
use crate::group_preferences_store::GroupTranslateMode;
use near_ai_client::{Message, NearAiClient, NearAiError, Role};
use tracing::debug;
use whatlang::{Detector, Lang};

const MIN_DETECT_CONFIDENCE: f64 = 0.2;

/// Default Whisper transcript reply prefix (matches `WHISPER__REPLY_PREFIX` default).
pub const DEFAULT_TRANSCRIPT_PREFIX: &str = "📝 Transcript:";

/// Strip a Whisper transcript label so detect/translate see spoken words only.
///
/// If `prefix` is empty, falls back to [`DEFAULT_TRANSCRIPT_PREFIX`].
pub fn strip_transcript_prefix(text: &str, prefix: &str) -> String {
    let raw = text.trim();
    let prefix = if prefix.is_empty() {
        DEFAULT_TRANSCRIPT_PREFIX
    } else {
        prefix
    };
    if let Some(rest) = raw.strip_prefix(prefix) {
        rest.trim_start_matches('\n').trim().to_string()
    } else {
        raw.to_string()
    }
}

/// Truncate to `max_len` Unicode chars, appending `…` when truncated.
pub(crate) fn truncate_snippet(text: &str, max_len: usize) -> String {
    if text.chars().count() <= max_len {
        text.to_string()
    } else {
        let truncated: String = text.chars().take(max_len).collect();
        format!("{truncated}…")
    }
}

/// Map a detected code into one side of the active pair when possible.
fn normalize_for_translate_all_pair(mode: &GroupTranslateMode, code: &str) -> Option<String> {
    let code = code.to_lowercase();
    if mode.target_for_source(&code).is_some() {
        return Some(code);
    }
    // Iberian romance often transcribed as Portuguese; treat as Spanish when es is in the pair.
    if matches!(code.as_str(), "pt" | "ca" | "gl")
        && (mode.lang_a == "es" || mode.lang_b == "es")
        && mode.target_for_source("es").is_some()
    {
        return Some("es".into());
    }
    None
}

fn iso_to_whatlang(code: &str) -> Option<Lang> {
    Some(match code {
        "en" => Lang::Eng,
        "es" => Lang::Spa,
        "zh" => Lang::Cmn,
        "hi" => Lang::Hin,
        "bn" => Lang::Ben,
        "fr" => Lang::Fra,
        "ar" => Lang::Ara,
        "pt" => Lang::Por,
        "ru" => Lang::Rus,
        "ja" => Lang::Jpn,
        "de" => Lang::Deu,
        "ko" => Lang::Kor,
        "it" => Lang::Ita,
        "nl" => Lang::Nld,
        "pl" => Lang::Pol,
        "tr" => Lang::Tur,
        "uk" => Lang::Ukr,
        "sv" => Lang::Swe,
        "cs" => Lang::Ces,
        "el" => Lang::Ell,
        "he" => Lang::Heb,
        "ro" => Lang::Ron,
        "hu" => Lang::Hun,
        "fi" => Lang::Fin,
        "da" => Lang::Dan,
        "no" => Lang::Nob,
        "fa" => Lang::Pes,
        "vi" => Lang::Vie,
        "th" => Lang::Tha,
        "id" => Lang::Ind,
        "ca" => Lang::Cat,
        _ => return None,
    })
}

/// Detect language restricted to the active bilingual pair.
///
/// Open-vocabulary whatlang often mislabels short English as Norwegian (etc.)
/// at tiny confidence; constraining to the pair recovers both directions.
///
/// Absolute confidence can stay very low even when the allowlist correctly
/// picks the winner (e.g. Italian vs Spanish on "ciao buongiorno" ~0.02).
/// Trust the allowlist result whenever it returns a language.
fn detect_text_language_in_pair(mode: &GroupTranslateMode, text: &str) -> Option<String> {
    let allowlist: Vec<Lang> = [mode.lang_a.as_str(), mode.lang_b.as_str()]
        .into_iter()
        .filter_map(iso_to_whatlang)
        .collect();
    if allowlist.len() < 2 {
        return None;
    }

    let info = Detector::with_allowlist(allowlist).detect(text)?;
    lang_to_iso639_1(info.lang()).map(str::to_string)
}

/// Like [`detect_text_language`] but tuned for short / casual messages.
fn detect_text_language_voice(text: &str) -> Option<String> {
    const MIN_VOICE_CONFIDENCE: f64 = 0.08;

    let info = whatlang::detect(text)?;
    if info.confidence() < MIN_VOICE_CONFIDENCE {
        return None;
    }

    match info.lang() {
        Lang::Eng => Some("en".into()),
        Lang::Spa => Some("es".into()),
        Lang::Por => Some("pt".into()),
        Lang::Fra => Some("fr".into()),
        Lang::Deu => Some("de".into()),
        other => lang_to_iso639_1(other).map(str::to_string),
    }
}

fn text_language_candidates(mode: &GroupTranslateMode, text: &str) -> Vec<String> {
    let mut codes = Vec::new();
    let mut push = |code: &str| {
        if !codes.iter().any(|c| c == code) {
            codes.push(code.to_string());
        }
    };

    // Prefer pair-constrained whatlang so short messages aren't lost to open-vocab mislabels.
    if let Some(lang) = detect_text_language_in_pair(mode, text) {
        push(&lang);
    }
    if let Some(lang) = detect_text_language(text) {
        push(&lang);
    }
    if let Some(lang) = detect_text_language_voice(text) {
        push(&lang);
    }
    codes
}

/// Detect ISO 639-1 language code from text (for in-chat auto-translate text messages).
pub fn detect_text_language(text: &str) -> Option<String> {
    let info = whatlang::detect(text)?;
    if info.confidence() < MIN_DETECT_CONFIDENCE {
        debug!(
            confidence = info.confidence(),
            "Text language detection below confidence threshold"
        );
        return None;
    }
    lang_to_iso639_1(info.lang()).map(str::to_string)
}

fn lang_to_iso639_1(lang: Lang) -> Option<&'static str> {
    Some(match lang {
        Lang::Eng => "en",
        Lang::Spa => "es",
        Lang::Cmn => "zh",
        Lang::Hin => "hi",
        Lang::Ben => "bn",
        Lang::Fra => "fr",
        Lang::Ara => "ar",
        Lang::Por => "pt",
        Lang::Rus => "ru",
        Lang::Jpn => "ja",
        Lang::Deu => "de",
        Lang::Kor => "ko",
        Lang::Ita => "it",
        Lang::Nld => "nl",
        Lang::Pol => "pl",
        Lang::Tur => "tr",
        Lang::Ukr => "uk",
        Lang::Swe => "sv",
        Lang::Ces => "cs",
        Lang::Ell => "el",
        Lang::Heb => "he",
        Lang::Ron => "ro",
        Lang::Hun => "hu",
        Lang::Fin => "fi",
        Lang::Dan => "da",
        Lang::Nob => "no",
        Lang::Pes => "fa",
        Lang::Vie => "vi",
        Lang::Tha => "th",
        Lang::Ind => "id",
        Lang::Cat => "ca",
        _ => return None,
    })
}

/// Whether unconstrained detection's best guess, at any confidence, is outside the pair.
///
/// Short text is where local detection fails: "That was in french" (English) and
/// "No sé si se pueden hacer" (Spanish) both score 0.17 for a third language, so no
/// threshold separates them. When this is true, ask the model with
/// [`near_ai_identify_language`] before translating.
pub fn open_guess_outside_pair(mode: &GroupTranslateMode, text: &str) -> bool {
    let Some(info) = whatlang::detect(text) else {
        return false;
    };
    match lang_to_iso639_1(info.lang()) {
        Some(code) => normalize_for_translate_all_pair(mode, code).is_none(),
        // A language we have no code for is outside every pair.
        None => true,
    }
}

/// Read a model's language-id reply as an ISO 639-1 code, or `None` when unusable.
///
/// Accepts a bare answer of one or two words: a code (`en`), a tagged code (`zh-CN` →
/// `zh`; tags always put the language first), a name (`French` → `fr`) or a labelled
/// code (`Language: es`). Longer replies are prose, where words like "is" and "it"
/// would read as language codes, so they count as unusable. Three-letter codes (`eng`)
/// do not match the pair's two-letter codes, so they count as unusable too.
fn parse_language_code(reply: &str) -> Option<String> {
    let words: Vec<&str> = reply
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() > 2 {
        return None;
    }
    words.iter().find_map(|word| {
        if let Some(lang) = crate::commands::translate_lang::resolve_language(word) {
            return Some(lang.code.to_string());
        }
        (word.len() == 2 && word.is_ascii()).then(|| word.to_ascii_lowercase())
    })
}

/// Ask NEAR AI which language `text` is in; returns an ISO 639-1 code.
pub async fn near_ai_identify_language(
    near_ai: &NearAiClient,
    text: &str,
) -> Result<Option<String>, NearAiError> {
    let prompt = format!(
        "Which language is the following message written in? Reply with only its two-letter \
         ISO 639-1 code. Short greetings and casual phrases count as the language they are \
         most commonly written in.\n\n{text}"
    );
    let reply = near_ai
        .chat_without_reasoning(
            vec![
                Message {
                    role: Role::System,
                    content: Some("You identify languages. Output only an ISO 639-1 code.".into()),
                    tool_calls: None,
                    tool_call_id: None,
                },
                Message {
                    role: Role::User,
                    content: Some(prompt),
                    tool_calls: None,
                    tool_call_id: None,
                },
            ],
            Some(0.0),
            // Room for a little thinking if a model ignores reasoning_effort; the
            // caller's 5 s cap still bounds the wait.
            Some(256),
        )
        .await?;
    Ok(parse_language_code(&reply))
}

/// Source/target for a model-identified code, or `None` when it is outside the pair.
pub fn pair_for_identified_language(
    mode: &GroupTranslateMode,
    code: &str,
) -> Option<(&'static Language, &'static Language)> {
    let code = normalize_for_translate_all_pair(mode, code)?;
    Some((mode.source_language(&code)?, mode.target_for_source(&code)?))
}

/// Translate text via NEAR AI.
pub async fn near_ai_translate(
    near_ai: &NearAiClient,
    source: &str,
    target: &Language,
) -> Result<String, NearAiError> {
    let prompt = format!(
        "Translate the following text to {}. Return only the translation, with no explanation or quotes.\n\n{}",
        target.name, source
    );

    near_ai
        .chat_with_retry(
            vec![
                Message {
                    role: Role::System,
                    content: Some(
                        "You are a professional translator. Output only the translated text."
                            .into(),
                    ),
                    tool_calls: None,
                    tool_call_id: None,
                },
                Message {
                    role: Role::User,
                    content: Some(prompt),
                    tool_calls: None,
                    tool_call_id: None,
                },
            ],
            Some(0.3),
            Some(1024),
            Some(2),
        )
        .await
}

/// Text auto-translate reply: translation only (original visible in thread).
pub fn format_text_auto_translation(target: &Language, translation: &str) -> String {
    format!("{} {}", target.flag, translation.trim())
}

/// Resolve target language for a text message in translate-all mode.
pub fn target_for_message_text(
    mode: &GroupTranslateMode,
    text: &str,
) -> Option<(&'static Language, &'static Language)> {
    resolve_translate_all_text_pair(mode, text)
}

/// Resolve source/target for group text auto-translate (with short-message fallbacks).
pub fn resolve_translate_all_text_pair(
    mode: &GroupTranslateMode,
    text: &str,
) -> Option<(&'static Language, &'static Language)> {
    // Pair allowlist always picks a winner. If unconstrained detection is
    // confident the text is a third language, skip rather than forcing it
    // into the pair (e.g. "buenos dias" as Portuguese/Spanish in a fa/en
    // allowlist collapsing to English → Persian).
    //
    // Only the strict detector may veto here. The loose one also mislabels short
    // pair-language text ("That was in french" → German at 0.17), which silently
    // dropped real messages; [`open_guess_outside_pair`] flags those for a model check.
    if let Some(open) = detect_text_language(text) {
        normalize_for_translate_all_pair(mode, &open)?;
    }

    for code in text_language_candidates(mode, text) {
        if let Some(normalized) = normalize_for_translate_all_pair(mode, &code) {
            if let (Some(target), Some(source)) = (
                mode.target_for_source(&normalized),
                mode.source_language(&normalized),
            ) {
                return Some((source, target));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::translate_lang::resolve_language;

    #[test]
    fn strip_transcript_prefix_removes_label() {
        let body = strip_transcript_prefix(
            "📝 Transcript:\nHola, ¿cómo estás?",
            DEFAULT_TRANSCRIPT_PREFIX,
        );
        assert_eq!(body, "Hola, ¿cómo estás?");
        assert_eq!(
            strip_transcript_prefix("hola como estas?", DEFAULT_TRANSCRIPT_PREFIX),
            "hola como estas?"
        );
    }

    #[test]
    fn resolve_text_pair_on_stripped_transcript() {
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        let spoken = strip_transcript_prefix(
            "📝 Transcript:\nHola, ¿cómo estás ustedes? Hoy es miércoles y tengo tres bananas.",
            DEFAULT_TRANSCRIPT_PREFIX,
        );
        let pair = resolve_translate_all_text_pair(&mode, &spoken)
            .expect("spoken Spanish body should match es in es/en pair");
        assert_eq!(pair.0.code, "es");
        assert_eq!(pair.1.code, "en");
    }

    #[test]
    fn detects_english_text() {
        assert_eq!(
            detect_text_language("Is anyone going to the meetup?").as_deref(),
            Some("en")
        );
    }

    #[test]
    fn resolve_text_pair_casual_english() {
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        let pair = resolve_translate_all_text_pair(&mode, "hello, how are you doing?")
            .expect("casual English should match en in es/en pair");
        assert_eq!(pair.0.code, "en");
        assert_eq!(pair.1.code, "es");
    }

    #[test]
    fn resolve_text_pair_short_english_both_directions() {
        let mode = GroupTranslateMode::new(
            resolve_language("en").unwrap(),
            resolve_language("es").unwrap(),
        );
        // Open whatlang labels this as Norwegian at ~3% confidence; pair allowlist recovers en→es.
        let pair = resolve_translate_all_text_pair(&mode, "i'm doing quite fine thanks")
            .expect("short English should translate to Spanish");
        assert_eq!(pair.0.code, "en");
        assert_eq!(pair.1.code, "es");

        let pair = resolve_translate_all_text_pair(&mode, "estoy bien!")
            .expect("short Spanish should translate to English");
        assert_eq!(pair.0.code, "es");
        assert_eq!(pair.1.code, "en");
    }

    #[test]
    fn resolve_text_pair_maps_portuguese_to_spanish_in_es_en_pair() {
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        let pair = resolve_translate_all_text_pair(&mode, "Como foi tu dia?");
        let (source, target) = pair.expect("pt-like text should map to es in es/en pair");
        assert_eq!(source.code, "es");
        assert_eq!(target.code, "en");
    }

    #[test]
    fn format_text_auto_includes_flag() {
        let es = resolve_language("es").unwrap();
        let out = format_text_auto_translation(es, " Buenos días ");
        assert_eq!(out, format!("{} Buenos días", es.flag));
    }

    #[test]
    fn resolve_text_pair_short_italian_in_it_es_pair() {
        let mode = GroupTranslateMode::new(
            resolve_language("it").unwrap(),
            resolve_language("es").unwrap(),
        );
        // Pair allowlist picks Italian at ~2% absolute confidence — still accept the winner.
        let pair = resolve_translate_all_text_pair(&mode, "ciao buongiorno")
            .expect("short Italian should translate to Spanish");
        assert_eq!(pair.0.code, "it");
        assert_eq!(pair.1.code, "es");

        let pair = resolve_translate_all_text_pair(&mode, "buenos dias")
            .expect("Spanish should translate to Italian");
        assert_eq!(pair.0.code, "es");
        assert_eq!(pair.1.code, "it");
    }

    #[test]
    fn resolve_text_pair_checks_low_confidence_out_of_pair_language() {
        let mode = GroupTranslateMode::new(
            resolve_language("fa").unwrap(),
            resolve_language("en").unwrap(),
        );
        // Too short for a confident local skip: the model decides (see translate_all).
        assert!(
            resolve_translate_all_text_pair(&mode, "buenos dias").is_none()
                || open_guess_outside_pair(&mode, "buenos dias"),
            "Spanish must not silently collapse to en→fa in a fa/en pair"
        );
        let pair = resolve_translate_all_text_pair(&mode, "hello good morning")
            .expect("English in fa/en pair should target Persian");
        assert_eq!(pair.0.code, "en");
        assert_eq!(pair.1.code, "fa");
    }

    fn en_zh() -> GroupTranslateMode {
        GroupTranslateMode::new(
            resolve_language("en").unwrap(),
            resolve_language("zh").unwrap(),
        )
    }

    /// Messages from a real en/zh group test (Dec 2026) that local detection got wrong.
    #[test]
    fn short_messages_from_group_test_go_to_the_model() {
        let mode = en_zh();
        for text in [
            "That was in french",
            "lol yes",
            "Bonjour",
            "Te conozco",
            "No sé si se pueden hacer",
        ] {
            assert!(
                resolve_translate_all_text_pair(&mode, text).is_some(),
                "{text:?} must not be dropped locally"
            );
            assert!(
                open_guess_outside_pair(&mode, text),
                "{text:?} must be checked by the model"
            );
        }
    }

    #[test]
    fn clear_messages_skip_the_model_check() {
        let mode = en_zh();
        for text in [
            "Maybe something with the ordering sometimes",
            "Why did it miss the message?",
            "天哪，这太疯狂了",
        ] {
            assert!(resolve_translate_all_text_pair(&mode, text).is_some());
            assert!(!open_guess_outside_pair(&mode, text), "{text:?}");
        }
        assert!(!open_guess_outside_pair(&mode, "  "));
    }

    #[test]
    fn long_third_language_is_still_skipped_locally() {
        let text =
            "Hola mi nombre es Josh y vivo en Berlín pero ahora estoy viajando por Vietnam. Has ido?";
        assert!(resolve_translate_all_text_pair(&en_zh(), text).is_none());
    }

    #[test]
    fn parse_language_code_accepts_common_reply_shapes() {
        assert_eq!(parse_language_code("en").as_deref(), Some("en"));
        assert_eq!(parse_language_code(" FR.\n").as_deref(), Some("fr"));
        assert_eq!(parse_language_code("Language: es").as_deref(), Some("es"));
        // Region tags put the language first.
        assert_eq!(parse_language_code("zh-CN").as_deref(), Some("zh"));
        assert_eq!(parse_language_code("pt_BR").as_deref(), Some("pt"));
        // Names, including native spellings.
        assert_eq!(parse_language_code("French").as_deref(), Some("fr"));
        assert_eq!(parse_language_code("Español").as_deref(), Some("es"));
        assert_eq!(
            parse_language_code("Mandarin Chinese").as_deref(),
            Some("zh")
        );
        // Codes outside the catalog still read as codes (a third language).
        assert_eq!(parse_language_code("uz").as_deref(), Some("uz"));
    }

    #[test]
    fn parse_language_code_rejects_unusable_replies() {
        assert_eq!(parse_language_code(""), None);
        // Three-letter codes never match the pair's two-letter codes.
        assert_eq!(parse_language_code("eng"), None);
        // Prose: "is" would otherwise read as Icelandic.
        assert_eq!(parse_language_code("The language is French"), None);
    }

    #[test]
    fn identified_language_maps_into_the_pair() {
        let mode = en_zh();
        let (s, t) = pair_for_identified_language(&mode, "en").unwrap();
        assert_eq!((s.code, t.code), ("en", "zh"));
        let (s, t) = pair_for_identified_language(&mode, "zh").unwrap();
        assert_eq!((s.code, t.code), ("zh", "en"));
        assert!(pair_for_identified_language(&mode, "fr").is_none());
        assert!(pair_for_identified_language(&mode, "es").is_none());

        let es_en = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        let (s, _) = pair_for_identified_language(&es_en, "pt").unwrap();
        assert_eq!(s.code, "es");
    }
}
