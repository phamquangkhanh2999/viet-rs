use crate::unicode::{decompose_vowel, is_vietnamese_vowel, strip_tone, to_lower_vn, Tone};

const VALID_INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

const VALID_CODAS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

const STOP_CODAS: &[&str] = &["c", "ch", "p", "t"];

/// Valid Vietnamese vowel nuclei (stripped of tones, lowercase).
const VALID_NUCLEI: &[&str] = &[
    // Single vowels
    "a", "ă", "â", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y",
    // Diphthongs
    "ai", "ao", "au", "ay", "âu", "ây", "eo", "êu", "ia", "iê", "iu", "oa", "oă", "oe", "oi",
    "ôi", "ơi", "oo", "ua", "uă", "uâ", "uê", "ui", "uô", "uơ", "uy", "ưa", "ưi", "ươ", "ưu",
    "ya", "yê", // Triphthongs
    "iêu", "oai", "oao", "oay", "oeo", "uây", "uôi", "uya", "uyê", "uyu", "ươi", "ươu", "yêu",
];

/// Double-letter English/dev words whose raw ASCII spelling should be restored
/// even when double-key undo triggered mid-word (NEVER includes valid Vietnamese Telex words!).
const DOUBLE_LETTER_ENGLISH_WORDS: &[&str] = &[
    "address", "assert", "buffer", "channel", "class", "commit", "connect", "css", "diff",
    "error", "firefox", "google", "http", "https", "install", "issue", "kill", "less", "linux",
    "message", "miss", "null", "offset", "pass", "poll", "pool", "press", "process", "pull",
    "root", "rss", "screen", "scroll", "seed", "seek", "session", "setting", "shell", "sleep",
    "small", "speed", "ssh", "ssl", "still", "stuff", "success", "tell", "toggle", "tool",
    "trigger", "tty", "uuid", "wall", "well", "will", "wrapper",
];

/// Returns true if the raw ASCII buffer clearly indicates a non-Vietnamese code/English token
/// (camelCase, snake_case, digits, or starting with non-Vietnamese initial f/j/w/z).
pub fn is_obvious_code_token(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };

    if matches!(first.to_ascii_lowercase(), 'f' | 'j' | 'z') {
        return true;
    }

    let mut seen_lower = first.is_ascii_lowercase();
    for ch in chars {
        if ch == '_' || ch.is_ascii_digit() {
            return true;
        }
        // camelCase: lowercase followed by uppercase (e.g. getUser, onClick)
        if seen_lower && ch.is_ascii_uppercase() {
            return true;
        }
        if ch.is_ascii_lowercase() {
            seen_lower = true;
        }
    }
    false
}

/// Checks whether a lowercase raw ASCII word is in the double-letter English/code list.
pub fn is_known_code_word(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    DOUBLE_LETTER_ENGLISH_WORDS.contains(&lower.as_str())
}

/// Validates whether a rendered word is a phonologically valid Vietnamese syllable.
pub fn is_valid_vietnamese_syllable(word: &str) -> bool {
    if word.is_empty() {
        return true;
    }

    let chars: Vec<char> = word.chars().map(to_lower_vn).collect();

    // Find first vowel (handling "gi" and "qu" specially)
    let mut i = 0;
    if chars.len() >= 2 && chars[0] == 'q' && chars[1] == 'u' {
        if chars.len() == 2 {
            return false; // bare "qu" alone is not a complete syllable
        }
        i = 2;
    } else if chars.len() >= 2 && chars[0] == 'g' && chars[1] == 'i' {
        if chars.len() == 2 {
            return true; // "gi" / "gì" / "gỉ"
        }
        if is_vietnamese_vowel(chars[2]) {
            i = 2;
        } else {
            i = 1; // "gin", "git" -> initial "g", vowel "i"
        }
    } else {
        while i < chars.len() && !is_vietnamese_vowel(chars[i]) {
            i += 1;
        }
    }

    let initial: String = chars[..i].iter().collect();
    if !VALID_INITIALS.contains(&initial.as_str()) {
        return false;
    }

    // Collect vowel nucleus
    let v_start = i;
    let mut tone_count = 0usize;
    let mut syllable_tone = Tone::None;
    while i < chars.len() && is_vietnamese_vowel(chars[i]) {
        if let Some((_, tone, _)) = decompose_vowel(chars[i]) {
            if tone != Tone::None {
                tone_count += 1;
                syllable_tone = tone;
            }
        }
        i += 1;
    }

    if v_start == i || tone_count > 1 {
        return false;
    }

    let nucleus: String = chars[v_start..i].iter().map(|&c| strip_tone(c)).collect();
    if !VALID_NUCLEI.contains(&nucleus.as_str()) {
        return false;
    }

    let coda: String = chars[i..].iter().collect();
    if !VALID_CODAS.contains(&coda.as_str()) {
        return false;
    }

    // Stop codas (c, ch, p, t) only allow Acute (sắc) or Dot (nặng) tone in Vietnamese
    if STOP_CODAS.contains(&coda.as_str())
        && !matches!(syllable_tone, Tone::None | Tone::Acute | Tone::Dot)
    {
        return false;
    }

    // Standard Vietnamese orthography rules: c vs k, g vs gh, ng vs ngh
    let first_vowel = strip_tone(chars[v_start]);
    let front_vowel = matches!(first_vowel, 'e' | 'ê' | 'i' | 'y');
    match initial.as_str() {
        "k" if !front_vowel => return false,
        "c" if front_vowel => return false,
        "gh" | "ngh" if !front_vowel => return false,
        "g" | "ng" if matches!(first_vowel, 'e' | 'ê') => return false,
        _ => {}
    }

    // Short vowels ă and â require a coda or second vowel in Vietnamese
    if (nucleus == "ă" || nucleus == "â") && coda.is_empty() {
        return false;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_common_vietnamese_syllables() {
        for word in [
            "tôi", "không", "được", "người", "nước", "việt", "tiếng", "hòa", "khỏe", "thúy",
            "quá", "quê", "quý", "giá", "giờ", "giữ", "gì", "trường", "mượn", "chuối", "ngoài",
            "xoáy", "khuya", "hiểu", "yêu", "bác", "học", "đẹp", "một", "sạch", "nhanh",
        ] {
            assert!(
                is_valid_vietnamese_syllable(word),
                "Expected valid Vietnamese syllable: {word}"
            );
        }
    }

    #[test]
    fn rejects_english_and_code_syllables() {
        for word in [
            "error", "server", "string", "struct", "switch", "return", "async", "const", "class",
            "docker", "branch", "commit", "deploy", "ubuntu", "rust", "cargo", "push", "status",
            "bàc", // invalid tone on stop coda 'c'
        ] {
            assert!(
                !is_valid_vietnamese_syllable(word),
                "Expected invalid Vietnamese syllable: {word}"
            );
        }
    }

    #[test]
    fn detects_code_tokens() {
        assert!(is_obvious_code_token("for"));
        assert!(is_obvious_code_token("json"));
        assert!(is_obvious_code_token("getUser"));
        assert!(is_obvious_code_token("user_id"));
        assert!(is_obvious_code_token("http2"));
        assert!(!is_obvious_code_token("tieng"));
        assert!(!is_obvious_code_token("Viet"));
    }
}
