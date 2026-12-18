use crate::code_guard::{is_known_code_word, is_obvious_code_token, is_valid_vietnamese_syllable};
use crate::config::{EngineConfig, InputMethod};
use crate::unicode::{compose_vowel, decompose_vowel, is_vietnamese_vowel, strip_tone, Tone, VowelBase};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAction {
    /// Engine did not consume the key; pass directly to application.
    PassThrough,
    /// Update preedit text in application.
    UpdatePreedit(String),
    /// Commit finalized text and clear preedit (the triggering key should still pass through or be appended).
    Commit(String),
}

pub struct TypingEngine {
    config: EngineConfig,
    raw: String,
    chars: Vec<char>,
    tone: Tone,
    bypassed: bool,
    edited_with_backspace: bool,
    undone_keys: Vec<char>,
}

impl TypingEngine {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            raw: String::with_capacity(32),
            chars: Vec::with_capacity(32),
            tone: Tone::None,
            bypassed: false,
            edited_with_backspace: false,
            undone_keys: Vec::new(),
        }
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: EngineConfig) {
        self.config = config;
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn preedit(&self) -> String {
        if self.bypassed {
            self.raw.clone()
        } else {
            self.chars.iter().collect()
        }
    }

    pub fn reset(&mut self) {
        self.raw.clear();
        self.chars.clear();
        self.tone = Tone::None;
        self.bypassed = false;
        self.edited_with_backspace = false;
        self.undone_keys.clear();
    }

    /// Commits current buffer (applying Smart Code Guard auto-restore if needed) and resets state.
    pub fn flush(&mut self) -> String {
        if self.raw.is_empty() {
            return String::new();
        }
        let out = self.finalize_word();
        self.reset();
        out
    }

    /// Handles a Backspace key while composing. Returns `None` if buffer was already empty
    /// (caller should pass Backspace to the app).
    pub fn backspace(&mut self) -> Option<String> {
        if self.raw.is_empty() {
            return None;
        }
        if self.bypassed {
            self.raw.pop();
            self.chars = self.raw.chars().collect();
            if self.raw.is_empty() {
                self.reset();
            }
            return Some(self.preedit());
        }

        // Remove last rendered character and mark edited so raw won't overwrite user's edit
        self.chars.pop();
        self.edited_with_backspace = true;
        if self.chars.is_empty() {
            self.reset();
            return Some(String::new());
        }

        // Re-sync tone from remaining characters
        self.tone = self
            .chars
            .iter()
            .filter_map(|&c| decompose_vowel(c).map(|(_, t, _)| t))
            .find(|&t| t != Tone::None)
            .unwrap_or(Tone::None);
        self.reposition_tone();
        Some(self.preedit())
    }

    /// Processes a single printable ASCII character.
    pub fn process_char(&mut self, ch: char) -> KeyAction {
        // Word boundary / non-word character
        if !self.is_word_char(ch) {
            if self.raw.is_empty() {
                return KeyAction::PassThrough;
            }
            let committed = self.flush();
            return KeyAction::Commit(committed);
        }

        self.raw.push(ch);

        // If already bypassed or Smart Code Guard detects an obvious code token (camelCase, snake_case, digits, f/j/z start)
        if self.bypassed {
            self.chars.push(ch);
            return KeyAction::UpdatePreedit(self.preedit());
        }

        if self.config.smart_code_guard && is_obvious_code_token(&self.raw) {
            self.switch_to_bypass();
            return KeyAction::UpdatePreedit(self.preedit());
        }

        // Words longer than 10 chars cannot be a single Vietnamese syllable -> auto-restore raw
        if self.config.smart_code_guard && self.chars.len() >= 10 {
            self.switch_to_bypass();
            return KeyAction::UpdatePreedit(self.preedit());
        }

        let transformed = match self.config.input_method {
            InputMethod::Telex => self.try_telex_transform(ch),
            InputMethod::Vni => self.try_vni_transform(ch),
        };

        if !transformed {
            self.chars.push(ch);
            if self.tone != Tone::None {
                self.reposition_tone();
            }
        }

        KeyAction::UpdatePreedit(self.preedit())
    }

    fn is_word_char(&self, ch: char) -> bool {
        if ch.is_ascii_alphabetic() || ch == '_' {
            return true;
        }
        if ch.is_ascii_digit() {
            // In VNI mode, digits 0..9 act as tone/modifier keys inside a word;
            // in Telex mode, digits inside a word trigger code-token bypass (e.g. utf8, v2).
            return !self.raw.is_empty();
        }
        false
    }

    fn switch_to_bypass(&mut self) {
        self.bypassed = true;
        self.tone = Tone::None;
        self.chars = self.raw.chars().collect();
    }

    fn finalize_word(&self) -> String {
        if self.bypassed {
            return self.raw.clone();
        }
        let rendered: String = self.chars.iter().collect();
        if self.edited_with_backspace {
            return rendered;
        }
        if self.config.smart_code_guard && rendered != self.raw {
            if is_known_code_word(&self.raw) {
                return self.raw.clone();
            }
            // Preserve deliberate double-key undo (e.g. aaa -> aa, ddd -> dd, ass -> as)
            if !self.undone_keys.is_empty() && rendered.is_ascii() {
                return rendered;
            }
            if !is_valid_vietnamese_syllable(&rendered) {
                return self.raw.clone();
            }
        }
        rendered
    }

    fn try_telex_transform(&mut self, ch: char) -> bool {
        let lower = ch.to_ascii_lowercase();

        // Don't re-transform a key that was just explicitly undone in this syllable
        if self.undone_keys.contains(&lower) {
            return false;
        }

        match lower {
            's' => self.apply_tone(Tone::Acute, ch),
            'f' => self.apply_tone(Tone::Grave, ch),
            'r' => self.apply_tone(Tone::Hook, ch),
            'x' => self.apply_tone(Tone::Tilde, ch),
            'j' => self.apply_tone(Tone::Dot, ch),
            'z' => self.remove_tone(ch),
            'd' => self.apply_dd(ch),
            'a' => self.apply_circumflex(VowelBase::A, VowelBase::AA, ch),
            'e' => self.apply_circumflex(VowelBase::E, VowelBase::EE, ch),
            'o' => self.apply_circumflex(VowelBase::O, VowelBase::OO, ch),
            'w' => self.apply_w(ch),
            _ => false,
        }
    }

    fn try_vni_transform(&mut self, ch: char) -> bool {
        if self.undone_keys.contains(&ch) {
            return false;
        }
        match ch {
            '1' => self.apply_tone(Tone::Acute, ch),
            '2' => self.apply_tone(Tone::Grave, ch),
            '3' => self.apply_tone(Tone::Hook, ch),
            '4' => self.apply_tone(Tone::Tilde, ch),
            '5' => self.apply_tone(Tone::Dot, ch),
            '0' => self.remove_tone(ch),
            '6' => {
                self.apply_circumflex(VowelBase::A, VowelBase::AA, ch)
                    || self.apply_circumflex(VowelBase::E, VowelBase::EE, ch)
                    || self.apply_circumflex(VowelBase::O, VowelBase::OO, ch)
            }
            '7' => self.apply_horn_vni(ch),
            '8' => self.apply_breve_vni(ch),
            '9' => self.apply_dd(ch),
            _ => false,
        }
    }

    fn apply_tone(&mut self, new_tone: Tone, key: char) -> bool {
        let has_vowel = self.chars.iter().any(|&c| is_vietnamese_vowel(c));
        if !has_vowel {
            return false;
        }

        // Double-key undo: pressing the same tone key again removes tone and appends literal key
        if self.tone == new_tone {
            self.tone = Tone::None;
            self.clear_all_tones();
            self.undone_keys.push(key.to_ascii_lowercase());
            return false; // caller will push literal `key`
        }

        self.tone = new_tone;
        self.reposition_tone();
        true
    }

    fn remove_tone(&mut self, key: char) -> bool {
        if self.tone == Tone::None {
            return false;
        }
        self.tone = Tone::None;
        self.clear_all_tones();
        self.undone_keys.push(key.to_ascii_lowercase());
        true
    }

    fn apply_dd(&mut self, key: char) -> bool {
        // Find leading 'd'/'D' or 'đ'/'Đ'
        let limit = if self.config.free_marking {
            self.chars.len()
        } else {
            self.chars.len().min(1)
        };

        for i in 0..limit {
            match self.chars[i] {
                'd' => {
                    self.chars[i] = 'đ';
                    return true;
                }
                'D' => {
                    self.chars[i] = 'Đ';
                    return true;
                }
                'đ' => {
                    self.chars[i] = 'd';
                    self.undone_keys.push(key.to_ascii_lowercase());
                    return false; // undo and append literal 'd'
                }
                'Đ' => {
                    self.chars[i] = 'D';
                    self.undone_keys.push(key.to_ascii_lowercase());
                    return false;
                }
                _ => {}
            }
        }
        false
    }

    fn apply_circumflex(&mut self, plain: VowelBase, circumflex: VowelBase, key: char) -> bool {
        // First check if already circumflex -> double-key undo
        for i in (0..self.chars.len()).rev() {
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                if base == circumflex {
                    self.chars[i] = compose_vowel(plain, tone, upper);
                    self.undone_keys.push(key.to_ascii_lowercase());
                    self.reposition_tone();
                    return false;
                }
            }
        }

        // Convert matching plain vowel to circumflex
        let search_start = if self.config.free_marking {
            0
        } else {
            self.chars.len().saturating_sub(1)
        };
        for i in (search_start..self.chars.len()).rev() {
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                if base == plain {
                    self.chars[i] = compose_vowel(circumflex, tone, upper);
                    self.reposition_tone();
                    return true;
                }
            }
        }
        false
    }

    fn apply_w(&mut self, key: char) -> bool {
        // 1. Check for existing ươ -> undo both back to uo
        for i in 0..self.chars.len().saturating_sub(1) {
            if let (Some((VowelBase::UW, t1, u1)), Some((VowelBase::OW, t2, u2))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i] = compose_vowel(VowelBase::U, t1, u1);
                self.chars[i + 1] = compose_vowel(VowelBase::O, t2, u2);
                self.undone_keys.push('w');
                self.reposition_tone();
                return false;
            }
        }

        // 2. Check for adjacent u + o (excluding "qu" + "o") -> compound ươ!
        for i in 0..self.chars.len().saturating_sub(1) {
            let is_qu = i > 0 && matches!(self.chars[i - 1], 'q' | 'Q');
            if is_qu {
                continue;
            }
            if let (Some((VowelBase::U, t1, u1)), Some((VowelBase::O, t2, u2))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i] = compose_vowel(VowelBase::UW, t1, u1);
                self.chars[i + 1] = compose_vowel(VowelBase::OW, t2, u2);
                self.reposition_tone();
                return true;
            }
            // Also handle ư + o -> ươ (e.g. typed u-w-o-w)
            if let (Some((VowelBase::UW, _, _)), Some((VowelBase::O, t2, u2))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i + 1] = compose_vowel(VowelBase::OW, t2, u2);
                self.reposition_tone();
                return true;
            }
        }

        // 2b. Check for adjacent u + a (excluding "qu" + "a" like "quăn") -> ưa (nữa, cửa, mưa, chưa, đưa, vừa)
        for i in 0..self.chars.len().saturating_sub(1) {
            let is_qu = i > 0 && matches!(self.chars[i - 1], 'q' | 'Q');
            if is_qu {
                continue;
            }
            if let (Some((VowelBase::U, t1, u1)), Some((VowelBase::A, _, _))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i] = compose_vowel(VowelBase::UW, t1, u1);
                self.reposition_tone();
                return true;
            }
        }

        // 3. Undo existing ă / ơ / ư
        for i in (0..self.chars.len()).rev() {
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                let restored = match base {
                    VowelBase::AW => Some(VowelBase::A),
                    VowelBase::OW => Some(VowelBase::O),
                    VowelBase::UW => Some(VowelBase::U),
                    _ => None,
                };
                if let Some(plain) = restored {
                    self.chars[i] = compose_vowel(plain, tone, upper);
                    self.undone_keys.push('w');
                    self.reposition_tone();
                    return false;
                }
            }
        }

        // 4. Transform a -> ă, o -> ơ, u -> ư (skip 'u' in "qu")
        for i in (0..self.chars.len()).rev() {
            let is_qu = i > 0 && matches!(self.chars[i - 1], 'q' | 'Q');
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                let target = match base {
                    VowelBase::A => Some(VowelBase::AW),
                    VowelBase::O => Some(VowelBase::OW),
                    VowelBase::U if !is_qu => Some(VowelBase::UW),
                    _ => None,
                };
                if let Some(new_base) = target {
                    self.chars[i] = compose_vowel(new_base, tone, upper);
                    self.reposition_tone();
                    return true;
                }
            }
        }

        // 5. Standalone w -> ư (Non-Start mode: only after a consonant, so "word"/"while" stay ASCII)
        if self.config.w_to_u && !self.chars.is_empty() {
            let has_vowel = self.chars.iter().any(|&c| is_vietnamese_vowel(c));
            if !has_vowel {
                let uw = compose_vowel(VowelBase::UW, Tone::None, key.is_ascii_uppercase());
                self.chars.push(uw);
                return true;
            }
        }

        false
    }

    fn apply_horn_vni(&mut self, key: char) -> bool {
        // Same as w for uo/o/u (without affecting a -> ă)
        for i in 0..self.chars.len().saturating_sub(1) {
            if let (Some((VowelBase::UW, t1, u1)), Some((VowelBase::OW, t2, u2))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i] = compose_vowel(VowelBase::U, t1, u1);
                self.chars[i + 1] = compose_vowel(VowelBase::O, t2, u2);
                self.undone_keys.push(key);
                self.reposition_tone();
                return false;
            }
            if let (Some((VowelBase::U, t1, u1)), Some((VowelBase::O, t2, u2))) =
                (decompose_vowel(self.chars[i]), decompose_vowel(self.chars[i + 1]))
            {
                self.chars[i] = compose_vowel(VowelBase::UW, t1, u1);
                self.chars[i + 1] = compose_vowel(VowelBase::OW, t2, u2);
                self.reposition_tone();
                return true;
            }
        }
        for i in (0..self.chars.len()).rev() {
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                match base {
                    VowelBase::O => {
                        self.chars[i] = compose_vowel(VowelBase::OW, tone, upper);
                        self.reposition_tone();
                        return true;
                    }
                    VowelBase::U => {
                        self.chars[i] = compose_vowel(VowelBase::UW, tone, upper);
                        self.reposition_tone();
                        return true;
                    }
                    VowelBase::OW => {
                        self.chars[i] = compose_vowel(VowelBase::O, tone, upper);
                        self.undone_keys.push(key);
                        self.reposition_tone();
                        return false;
                    }
                    VowelBase::UW => {
                        self.chars[i] = compose_vowel(VowelBase::U, tone, upper);
                        self.undone_keys.push(key);
                        self.reposition_tone();
                        return false;
                    }
                    _ => {}
                }
            }
        }
        false
    }

    fn apply_breve_vni(&mut self, key: char) -> bool {
        for i in (0..self.chars.len()).rev() {
            if let Some((base, tone, upper)) = decompose_vowel(self.chars[i]) {
                match base {
                    VowelBase::A => {
                        self.chars[i] = compose_vowel(VowelBase::AW, tone, upper);
                        self.reposition_tone();
                        return true;
                    }
                    VowelBase::AW => {
                        self.chars[i] = compose_vowel(VowelBase::A, tone, upper);
                        self.undone_keys.push(key);
                        self.reposition_tone();
                        return false;
                    }
                    _ => {}
                }
            }
        }
        false
    }

    fn clear_all_tones(&mut self) {
        for c in &mut self.chars {
            *c = strip_tone(*c);
        }
    }

    fn reposition_tone(&mut self) {
        self.clear_all_tones();
        if self.tone == Tone::None {
            return;
        }
        let Some(idx) = self.find_tone_target_index() else {
            return;
        };
        if let Some((base, _, upper)) = decompose_vowel(self.chars[idx]) {
            self.chars[idx] = compose_vowel(base, self.tone, upper);
        }
    }

    fn find_tone_target_index(&self) -> Option<usize> {
        // Collect vowel indices, skipping 'u' in "qu" and 'i' in "gi" when followed by another vowel
        let mut vowel_indices: Vec<usize> = Vec::new();
        for (i, &c) in self.chars.iter().enumerate() {
            if !is_vietnamese_vowel(c) {
                continue;
            }
            if i == 1
                && matches!(self.chars[0], 'q' | 'Q')
                && matches!(strip_tone(c), 'u' | 'U')
                && self.chars.get(2).is_some_and(|&next| is_vietnamese_vowel(next))
            {
                continue;
            }
            if i == 1
                && matches!(self.chars[0], 'g' | 'G')
                && matches!(strip_tone(c), 'i' | 'I')
                && self.chars.get(2).is_some_and(|&next| is_vietnamese_vowel(next))
            {
                continue;
            }
            vowel_indices.push(i);
        }

        if vowel_indices.is_empty() {
            return None;
        }
        if vowel_indices.len() == 1 {
            return Some(vowel_indices[0]);
        }

        // Priority 1: modified vowels (ê, ô, ơ, ă, â, ư); for ươ, always prefer ơ!
        for &idx in vowel_indices.iter().rev() {
            if let Some((VowelBase::OW | VowelBase::EE | VowelBase::OO, _, _)) =
                decompose_vowel(self.chars[idx])
            {
                return Some(idx);
            }
        }
        for &idx in &vowel_indices {
            if let Some((base, _, _)) = decompose_vowel(self.chars[idx]) {
                if base.is_modified() {
                    return Some(idx);
                }
            }
        }

        // Priority 2: triphthongs -> middle vowel
        if vowel_indices.len() >= 3 {
            return Some(vowel_indices[1]);
        }

        // Priority 3: 2 vowels
        let first = vowel_indices[0];
        let second = vowel_indices[1];
        let has_coda = second + 1 < self.chars.len();
        if has_coda {
            return Some(second);
        }

        // Open 2-vowel cluster: oa, oe, uy follow modern vs classic style
        let pair = (
            decompose_vowel(self.chars[first]).map(|(b, _, _)| b.base_ascii()),
            decompose_vowel(self.chars[second]).map(|(b, _, _)| b.base_ascii()),
        );
        if matches!(
            pair,
            (Some('o'), Some('a')) | (Some('o'), Some('e')) | (Some('u'), Some('y'))
        ) {
            if self.config.modern_tone {
                return Some(second);
            } else {
                return Some(first);
            }
        }

        Some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_text(input: &str, cfg: EngineConfig) -> String {
        let mut engine = TypingEngine::new(cfg);
        let mut out = String::new();
        for ch in input.chars() {
            match engine.process_char(ch) {
                KeyAction::PassThrough => out.push(ch),
                KeyAction::UpdatePreedit(_) => {}
                KeyAction::Commit(word) => {
                    out.push_str(&word);
                    out.push(ch);
                }
            }
        }
        out.push_str(&engine.flush());
        out
    }

    #[test]
    fn types_vietnamese_sentences_accurately() {
        let cfg = EngineConfig::default();
        assert_eq!(
            type_text("tooi ddang gox tieengs Vieejt raats muowtj!", cfg.clone()),
            "tôi đang gõ tiếng Việt rất mượt!"
        );
        assert_eq!(
            type_text("nguowif Vieejt Nam dduowcj uwu tieen", cfg.clone()),
            "người Việt Nam được ưu tiên"
        );
        assert_eq!(
            type_text("hoaf khoer thuys quas quee giaf giuwx", cfg),
            "hoà khoẻ thuý quá quê già giữ"
        );
    }

    #[test]
    fn supports_free_marking_and_compound_uow() {
        let cfg = EngineConfig::default();
        assert_eq!(type_text("dduocwj ", cfg.clone()), "được ");
        assert_eq!(type_text("nuocws ", cfg.clone()), "nước ");
        assert_eq!(type_text("muonwj ", cfg.clone()), "mượn ");
        assert_eq!(type_text("truongwf ", cfg.clone()), "trường ");
        assert_eq!(
            type_text("nuawx cuawr muaw chuaw dduaw vuawf suawx quawn ", cfg),
            "nữa cửa mưa chưa đưa vừa sữa quăn "
        );
    }

    #[test]
    fn supports_double_key_undo() {
        let cfg = EngineConfig::default();
        assert_eq!(type_text("aaa ", cfg.clone()), "aa ");
        assert_eq!(type_text("ddd ", cfg.clone()), "dd ");
        assert_eq!(type_text("ass ", cfg), "as ");
    }

    #[test]
    fn protects_english_and_code_tokens() {
        let cfg = EngineConfig {
            smart_code_guard: true,
            ..EngineConfig::default()
        };
        assert_eq!(
            type_text(
                "for struct async switch return error server string getUser user_id utf8 ",
                cfg.clone()
            ),
            "for struct async switch return error server string getUser user_id utf8 "
        );
        assert_eq!(
            type_text("git push origin main ", cfg.clone()),
            "git push origin main "
        );
        assert_eq!(
            type_text("while word window width ", cfg),
            "while word window width "
        );
    }

    #[test]
    fn pure_vietnamese_default_keeps_abbreviations() {
        let cfg = EngineConfig::default();
        assert_eq!(type_text("ddc ddk ko ", cfg), "đc đk ko ");
    }

    #[test]
    fn never_steals_valid_vietnamese_words() {
        let cfg = EngineConfig::default();
        assert_eq!(
            type_text(
                "conf maats chuwx daaus xoas cacs thuws ddungs char last rest rust tree ",
                cfg
            ),
            "còn mất chữ dấu xoá các thứ đúng chả lát rét rút trê "
        );
    }

    #[test]
    fn respects_classic_tone_style() {
        let cfg = EngineConfig {
            modern_tone: false,
            ..EngineConfig::default()
        };
        assert_eq!(type_text("hoaf khoer thuys ", cfg), "hòa khỏe thúy ");
    }
}
