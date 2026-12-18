#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    None = 0,
    Acute = 1, // sắc (s)
    Grave = 2, // huyền (f)
    Hook = 3,  // hỏi (r)
    Tilde = 4, // ngã (x)
    Dot = 5,   // nặng (j)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VowelBase {
    A = 0,
    AW = 1, // ă
    AA = 2, // â
    E = 3,
    EE = 4, // ê
    I = 5,
    O = 6,
    OO = 7, // ô
    OW = 8, // ơ
    U = 9,
    UW = 10, // ư
    Y = 11,
}

impl VowelBase {
    pub fn is_modified(self) -> bool {
        matches!(
            self,
            Self::AW | Self::AA | Self::EE | Self::OO | Self::OW | Self::UW
        )
    }

    pub fn base_ascii(self) -> char {
        match self {
            Self::A | Self::AW | Self::AA => 'a',
            Self::E | Self::EE => 'e',
            Self::I => 'i',
            Self::O | Self::OO | Self::OW => 'o',
            Self::U | Self::UW => 'u',
            Self::Y => 'y',
        }
    }
}

// Rows: VowelBase (0..12), Cols: Tone (None, Acute, Grave, Hook, Tilde, Dot)
const LOWER_VOWELS: [[char; 6]; 12] = [
    ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
    ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
    ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
    ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
    ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
    ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
    ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
    ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
    ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
    ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
    ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
    ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
];

const UPPER_VOWELS: [[char; 6]; 12] = [
    ['A', 'Á', 'À', 'Ả', 'Ã', 'Ạ'],
    ['Ă', 'Ắ', 'Ằ', 'Ẳ', 'Ẵ', 'Ặ'],
    ['Â', 'Ấ', 'Ầ', 'Ẩ', 'Ẫ', 'Ậ'],
    ['E', 'É', 'È', 'Ẻ', 'Ẽ', 'Ẹ'],
    ['Ê', 'Ế', 'Ề', 'Ể', 'Ễ', 'Ệ'],
    ['I', 'Í', 'Ì', 'Ỉ', 'Ĩ', 'Ị'],
    ['O', 'Ó', 'Ò', 'Ỏ', 'Õ', 'Ọ'],
    ['Ô', 'Ố', 'Ồ', 'Ổ', 'Ỗ', 'Ộ'],
    ['Ơ', 'Ớ', 'Ờ', 'Ở', 'Ỡ', 'Ợ'],
    ['U', 'Ú', 'Ù', 'Ủ', 'Ũ', 'Ụ'],
    ['Ư', 'Ứ', 'Ừ', 'Ử', 'Ữ', 'Ự'],
    ['Y', 'Ý', 'Ỳ', 'Ỷ', 'Ỹ', 'Ỵ'],
];

pub fn compose_vowel(base: VowelBase, tone: Tone, upper: bool) -> char {
    let table = if upper { &UPPER_VOWELS } else { &LOWER_VOWELS };
    table[base as usize][tone as usize]
}

pub fn decompose_vowel(ch: char) -> Option<(VowelBase, Tone, bool)> {
    const BASES: [VowelBase; 12] = [
        VowelBase::A,
        VowelBase::AW,
        VowelBase::AA,
        VowelBase::E,
        VowelBase::EE,
        VowelBase::I,
        VowelBase::O,
        VowelBase::OO,
        VowelBase::OW,
        VowelBase::U,
        VowelBase::UW,
        VowelBase::Y,
    ];
    const TONES: [Tone; 6] = [
        Tone::None,
        Tone::Acute,
        Tone::Grave,
        Tone::Hook,
        Tone::Tilde,
        Tone::Dot,
    ];

    for (b_idx, row) in LOWER_VOWELS.iter().enumerate() {
        for (t_idx, &c) in row.iter().enumerate() {
            if c == ch {
                return Some((BASES[b_idx], TONES[t_idx], false));
            }
        }
    }
    for (b_idx, row) in UPPER_VOWELS.iter().enumerate() {
        for (t_idx, &c) in row.iter().enumerate() {
            if c == ch {
                return Some((BASES[b_idx], TONES[t_idx], true));
            }
        }
    }
    None
}

pub fn is_vietnamese_vowel(ch: char) -> bool {
    decompose_vowel(ch).is_some()
}

pub fn strip_tone(ch: char) -> char {
    if let Some((base, _, upper)) = decompose_vowel(ch) {
        compose_vowel(base, Tone::None, upper)
    } else {
        ch
    }
}

pub fn to_lower_vn(ch: char) -> char {
    match ch {
        'Đ' => 'đ',
        c if c.is_ascii_uppercase() => c.to_ascii_lowercase(),
        c => {
            if let Some((base, tone, true)) = decompose_vowel(c) {
                compose_vowel(base, tone, false)
            } else {
                c
            }
        }
    }
}
