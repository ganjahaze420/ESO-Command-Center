use iced::{
    font::{Family, Weight},
    Font,
};
pub const BODY: Font = Font {
    family: Family::Name("ECC Sans"),
    weight: Weight::Medium,
    ..Font::DEFAULT
};
pub const HEADING: Font = Font {
    family: Family::Name("ECC Serif"),
    ..BODY
};
pub const MONO: Font = Font {
    family: Family::Name("ECC Mono"),
    ..BODY
};
pub const BUTTON: Font = Font {
    weight: Weight::Semibold,
    ..BODY
};

// Use the same weight in every button state. A fixed line box keeps labels
// aligned across standard and compact controls.
pub fn button_text<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    iced::widget::text(label)
        .font(BUTTON)
        .size(16)
        .line_height(iced::widget::text::LineHeight::Absolute(iced::Pixels(20.)))
}

pub const FACES: [&[u8]; 13] = [
    include_bytes!("../assets/fonts/ECCSans-SemiBold.ttf"),
    include_bytes!("../assets/fonts/ECCSans-Medium.ttf"),
    include_bytes!("../assets/fonts/ECCSans-Bold.ttf"),
    include_bytes!("../assets/fonts/ECCSans-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/ECCSans-BoldItalic.ttf"),
    include_bytes!("../assets/fonts/ECCSerif-Medium.ttf"),
    include_bytes!("../assets/fonts/ECCSerif-Bold.ttf"),
    include_bytes!("../assets/fonts/ECCSerif-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/ECCSerif-BoldItalic.ttf"),
    include_bytes!("../assets/fonts/ECCMono-Medium.ttf"),
    include_bytes!("../assets/fonts/ECCMono-Bold.ttf"),
    include_bytes!("../assets/fonts/ECCMono-MediumItalic.ttf"),
    include_bytes!("../assets/fonts/ECCMono-BoldItalic.ttf"),
];
#[cfg(test)]
pub fn test_font() -> Font {
    static LOAD: std::sync::Once = std::sync::Once::new();
    LOAD.call_once(|| {
        let mut fonts = iced_graphics::text::font_system().write().unwrap();
        for face in FACES {
            fonts.load_font(face.into());
        }
    });
    BODY
}
#[test]
fn bundled_typefaces_have_medium_and_bold_variants() {
    test_font();
    let mut fonts = iced_graphics::text::font_system().write().unwrap();
    let db = fonts.raw().db();
    for family in ["ECC Sans", "ECC Serif", "ECC Mono"] {
        let mut weights = db
            .faces()
            .filter(|face| face.families.iter().any(|(f, _)| f == family))
            .map(|face| face.weight.0)
            .collect::<Vec<_>>();
        weights.sort();
        if family == "ECC Sans" {
            assert_eq!(weights, [500, 500, 600, 700, 700]);
            assert_eq!(BUTTON.weight, Weight::Semibold);
        } else {
            assert_eq!(weights, [500, 500, 700, 700], "{family}");
        }
    }
}
