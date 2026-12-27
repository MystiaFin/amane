/// how thick the letters are
///
/// the font needs that weight installed, and a number from 100 to 900 picks the closest one
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    /// 100
    Thin,

    /// 200
    ExtraLight,

    /// 300
    Light,

    /// 400, normal text
    #[default]
    Regular,

    /// 500
    Medium,

    /// 600
    SemiBold,

    /// 700
    Bold,

    /// 800
    ExtraBold,

    /// 900, the thickest
    Black,
}

impl Weight {
    // the style name fontconfig looks a font file up by
    pub(crate) fn style(self) -> &'static str {
        match self {
            Weight::Thin => "Thin",
            Weight::ExtraLight => "ExtraLight",
            Weight::Light => "Light",
            Weight::Regular => "Regular",
            Weight::Medium => "Medium",
            Weight::SemiBold => "SemiBold",
            Weight::Bold => "Bold",
            Weight::ExtraBold => "ExtraBold",
            Weight::Black => "Black",
        }
    }
}

impl From<u16> for Weight {
    // font files only come in named weights, so a number picks the closest one
    fn from(number: u16) -> Self {
        let hundreds = number.saturating_add(50) / 100;

        match hundreds {
            0 | 1 => Weight::Thin,
            2 => Weight::ExtraLight,
            3 => Weight::Light,
            4 => Weight::Regular,
            5 => Weight::Medium,
            6 => Weight::SemiBold,
            7 => Weight::Bold,
            8 => Weight::ExtraBold,
            _ => Weight::Black,
        }
    }
}
