//! İstemin dili whatlang ile bu bilgisayarda algılanır (internete çıkmaz). Kullanıcı
//! hangi dilde yazarsa yazsın istem İngilizceye çevrilir; ayardaki istem dili yalnız
//! algının güvenilir olmadığı kısa metinlerde ipucudur.

use std::sync::LazyLock;

use whatlang::{Detector, Lang, Script};

use crate::i18n;

/// ISO 639-3 → 639-1; çevirmenler (m2m100, MyMemory, opus-mt) iki harfli kod ister.
pub(crate) fn two_letter(lang: Lang) -> &'static str {
    use Lang::*;
    match lang {
        Epo => "eo", Eng => "en", Rus => "ru", Cmn => "zh", Spa => "es", Por => "pt", Ita => "it",
        Ben => "bn", Fra => "fr", Deu => "de", Ukr => "uk", Kat => "ka", Ara => "ar", Hin => "hi",
        Jpn => "ja", Heb => "he", Yid => "yi", Pol => "pl", Amh => "am", Jav => "jv", Kor => "ko",
        Nob => "no", Dan => "da", Swe => "sv", Fin => "fi", Tur => "tr", Nld => "nl", Hun => "hu",
        Ces => "cs", Ell => "el", Bul => "bg", Bel => "be", Mar => "mr", Kan => "kn", Ron => "ro",
        Slv => "sl", Hrv => "hr", Srp => "sr", Mkd => "mk", Lit => "lt", Lav => "lv", Est => "et",
        Tam => "ta", Vie => "vi", Urd => "ur", Tha => "th", Guj => "gu", Uzb => "uz", Pan => "pa",
        Aze => "az", Ind => "id", Tel => "te", Pes => "fa", Mal => "ml", Ori => "or", Mya => "my",
        Nep => "ne", Sin => "si", Khm => "km", Tuk => "tk", Aka => "ak", Zul => "zu", Sna => "sn",
        Afr => "af", Lat => "la", Slk => "sk", Cat => "ca", Tgl => "tl", Hye => "hy", Cym => "cy",
    }
}

/// Kısa metinde küçük diller (Galce, Katalanca …) sık yanlış çıkar; ikinci bakışta
/// yaygın Latin dilleri arasından seçilir.
static COMMON_LATIN: LazyLock<Detector> = LazyLock::new(|| {
    use Lang::*;
    Detector::with_allowlist(vec![Eng, Tur, Deu, Spa, Fra, Ita, Por, Nld, Pol, Swe, Dan, Nob, Fin, Ces, Ron, Hun, Ind, Vie, Aze])
});

/// Bu güvenin üstündeki algı kabul edilir (whatlang'in "güvenilir" eşiği kısa istemlerde
/// neredeyse hiç geçilmiyor; ölçüm language.rs testlerinde).
const CONFIDENT: f64 = 0.5;

/// Yazı sistemi tek başına dili söylüyorsa o dil; ipucu aynı yazıyı kullanıyorsa ipucu.
fn by_script(script: Script, detected: &'static str, confident: bool, hint: &'static str) -> Option<&'static str> {
    let (default, family): (&str, &[&str]) = match script {
        Script::Latin => return None,
        Script::Cyrillic => ("ru", &["ru", "uk", "bg", "sr", "mk", "be"]),
        Script::Arabic => ("ar", &["ar", "fa", "ur"]),
        Script::Mandarin => (if detected == "ja" { "ja" } else { "zh" }, &["zh", "ja"]),
        Script::Hiragana | Script::Katakana => ("ja", &["ja"]),
        Script::Hangul => ("ko", &["ko"]),
        Script::Greek => ("el", &["el"]),
        Script::Hebrew => ("he", &["he", "yi"]),
        Script::Devanagari => ("hi", &["hi", "mr", "ne"]),
        Script::Thai => ("th", &["th"]),
        _ => return Some(detected),
    };
    Some(if confident { detected } else if family.contains(&hint) { hint } else { default })
}

/// Bir dile özgü harfler; kısa metinde algıdan daha sağlam.
fn by_letters(text: &str) -> Option<&'static str> {
    let has = |set: &str| text.chars().any(|c| set.contains(c));
    if has("əƏ") {
        Some("az")
    } else if has("ğışĞİŞ") {
        Some("tr")
    } else if has("ñ¿¡") {
        Some("es")
    } else if has("ß") {
        Some("de")
    } else if has("ãõ") {
        Some("pt")
    } else {
        None
    }
}

/// Aksanlı ya da Latin dışı harf (ğ, ş, ü, ñ, ß, Kiril …); İngilizcede olmaz.
fn has_accented(text: &str) -> bool {
    text.chars().any(|c| c.is_alphabetic() && !c.is_ascii())
}

/// Dil Latin alfabesiyle mi yazılır (ipucu dilleri için yeterli).
fn latin_script(code: &str) -> bool {
    !matches!(code, "ru" | "uk" | "bg" | "sr" | "mk" | "be" | "el" | "ar" | "fa" | "ur" | "he" | "ja" | "zh" | "ko" | "hi" | "th")
}

/// İstemin kaynak dili: algı güvenilirse o, değilse istem dili ayarı.
pub fn source(text: &str) -> &'static str {
    source_with(text, i18n::prompt())
}

fn source_with(text: &str, hint: &'static str) -> &'static str {
    let Some(info) = whatlang::detect(text) else { return hint };
    let detected = two_letter(info.lang());
    let confident = info.is_reliable() || info.confidence() >= CONFIDENT;
    if let Some(code) = by_script(info.script(), detected, confident, hint) {
        return code;
    }
    if confident {
        return detected;
    }
    if let Some(code) = by_letters(text) {
        return code;
    }
    let common = COMMON_LATIN.detect(text).filter(|i| i.confidence() >= CONFIDENT || has_accented(text));
    match common {
        Some(i) if i.confidence() >= CONFIDENT => two_letter(i.lang()),
        // Belirsiz kısa metin: ipucu Latin bir dilse o. İngilizce yazan biri "ş" kullandıysa
        // ya da Rusça yazan biri Latin harfle yazdıysa ipucu yanlıştır.
        _ if latin_script(hint) && !(hint == "en" && has_accented(text)) => hint,
        Some(i) => two_letter(i.lang()),
        None if has_accented(text) => detected,
        None => "en",
    }
}

/// İstem zaten İngilizce mi; öyleyse çevrilmez.
pub fn is_english(text: &str) -> bool {
    source(text) == "en"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_are_detected() {
        assert_eq!(source_with("Gülen bir hamam böceği kahve içiyor", "en"), "tr");
        assert_eq!(source_with("Eine lachende Katze sitzt auf dem Dach", "tr"), "de");
        assert_eq!(source_with("un gato que ríe en el tejado", "en"), "es");
        assert_eq!(source_with("Смеющийся кот сидит на крыше дома", "en"), "ru");
        assert_eq!(source_with("屋根の上で笑っている猫", "en"), "ja");
        assert_eq!(source_with("猫", "en"), "zh");
        assert_eq!(source_with("قطة تضحك على سطح المنزل", "tr"), "ar");
        assert_eq!(source_with("A laughing cat sitting on the roof of a house", "tr"), "en");
        assert_eq!(source_with("astronaut riding a horse on the moon", "de"), "en");
    }

    #[test]
    fn short_text_uses_letters_script_and_hint() {
        assert_eq!(source_with("kedi", "tr"), "tr");
        assert_eq!(source_with("kedi", "en"), "en");
        assert_eq!(source_with("uçan kuş", "en"), "tr");
        assert_eq!(source_with("ein Hund", "de"), "de");
        // Yazı sistemi belli: ipucu Latin bir dil olsa da çevrilir.
        assert_eq!(source_with("кот", "en"), "ru");
        assert_eq!(source_with("кот", "uk"), "uk");
        assert_eq!(source_with("قطة", "fa"), "fa");
        // Rusça yazan biri Latin harfle kısa bir şey yazdıysa İngilizce sayılır.
        assert_eq!(source_with("a cat", "ru"), "en");
    }
}

