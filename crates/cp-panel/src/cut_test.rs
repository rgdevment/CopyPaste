use super::*;
use slint::fontique_012::fontique::{FontStyle, FontWeight};

fn font_with(axes: &[([u8; 4], [i32; 3])]) -> Vec<u8> {
    let table = 28u32;
    let mut font = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    font.extend(*b"fvar");
    font.extend([0; 4]);
    font.extend(table.to_be_bytes());
    font.extend([0; 4]);
    font.extend([0, 1, 0, 0, 0, 16, 0, 2]);
    font.extend(u16::try_from(axes.len()).expect("few").to_be_bytes());
    font.extend([0, 20, 0, 0, 0, 0]);
    for (tag, spans) in axes {
        font.extend(tag);
        for span in spans {
            font.extend((span << 16).to_be_bytes());
        }
        font.extend([0; 4]);
    }
    font
}

const SYSTEM: [([u8; 4], [i32; 3]); 3] = [
    (*b"wdth", [30, 100, 150]),
    (*b"opsz", [17, 28, 96]),
    (*b"wght", [1, 400, 1000]),
];

#[test]
fn the_smallest_optical_size_is_what_a_normal_width_asks_for() {
    let cut = for_text(font_with(&SYSTEM)).expect("cut");
    let wanted = font_with(&[
        (*b"WDTH", [30, 100, 150]),
        (*b"wdth", [100, 200, 300]),
        (*b"wght", [1, 400, 1000]),
    ]);
    assert_eq!(cut, wanted);
}

#[test]
fn a_font_that_is_not_the_one_expected_is_left_alone() {
    let without = font_with(&[(*b"wght", [1, 400, 1000])]);
    let already = font_with(&[(*b"opsz", [17, 17, 96])]);
    for font in [without, already, Vec::new(), b"not a font at all".to_vec()] {
        assert_eq!(for_text(font), None);
    }
    let whole = font_with(&SYSTEM);
    for end in 0..whole.len() - 24 {
        assert_eq!(for_text(whole[..end].to_vec()), None, "cut at {end}");
    }
}

#[test]
fn a_font_that_is_not_there_registers_nothing() {
    assert!(register(Path::new("/nowhere/to/be/found.ttf")).is_none());
}

#[test]
fn a_font_the_person_chose_is_worn_as_it_is() {
    assert_eq!(worn("Avenir Next"), "Avenir Next");
    assert_eq!(worn("Segoe UI"), "Segoe UI");
}

#[test]
fn the_system_font_is_worn_in_its_text_cut_with_every_weight() {
    if !cfg!(target_os = "macos") {
        assert_eq!(worn("System Font"), "System Font");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    assert_eq!(worn("System Font"), FAMILY);
    let mut fonts = slint::fontique_012::shared_collection();
    let family = fonts.family_by_name(FAMILY).expect("registered");
    let font = family.default_font().expect("a font");
    for (weight, axes) in [(400.0, 1), (500.0, 2), (600.0, 2), (700.0, 2)] {
        let asked = font.synthesis(
            FontWidth::NORMAL,
            FontStyle::Normal,
            FontWeight::new(weight),
        );
        let said: Vec<([u8; 4], f32)> = asked
            .variation_settings()
            .iter()
            .map(|(tag, value)| (tag.to_be_bytes(), *value))
            .collect();
        assert_eq!(said.len(), axes, "{said:?}");
        assert!(said.contains(&(WIDTH, 100.0)), "{said:?}");
        assert!(!asked.embolden());
    }
}
