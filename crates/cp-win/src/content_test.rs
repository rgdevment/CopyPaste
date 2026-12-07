use super::*;
use crate::drop::drop_of;
use cp_core::item::Format;
use cp_core::kind::Kind;
use cp_core::paste_as::{Form, Rendered, forms_for, render};
use cp_win_sys::writing::utf16_of;

const WORD_HTML: &str = "Version:0.9\r\nStartHTML:0000000105\r\nEndHTML:0000000200\r\nStartFragment:0000000141\r\nEndFragment:0000000164\r\n<html><body><!--StartFragment--><p><b>hola</b></p><!--EndFragment--></body></html>";

fn inline(id: &str, bytes: &[u8]) -> Format {
    Format {
        id: id.into(),
        payload: Payload::Inline(bytes.to_vec()),
    }
}

fn unicode(text: &str) -> Format {
    inline("CF_UNICODETEXT", &utf16_of(text))
}

#[test]
fn a_word_paragraph_is_rich_with_html_and_plain_text() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("Rich Text Format", b"{\\rtf1 hola}"),
            inline("HTML Format", WORD_HTML.as_bytes()),
            unicode("hola"),
            Format {
                id: "CF_DIBV5".into(),
                payload: Payload::Announced { size: None },
            },
        ],
    };
    let content = content_of(&item, None);
    assert_eq!(content.text.as_deref(), Some("hola"));
    assert_eq!(content.html.as_deref(), Some(WORD_HTML));
    assert!(content.rich);
    assert_eq!(content.image, None);
    assert_eq!(
        forms_for(&content),
        vec![
            Form::PlainText,
            Form::Markdown,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ]
    );
}

#[test]
fn the_clipboard_header_of_the_html_never_reaches_the_markdown() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![inline("HTML Format", WORD_HTML.as_bytes()), unicode("hola")],
    };
    let markdown = render(Form::Markdown, &content_of(&item, None));
    assert_eq!(markdown, Some(Rendered::Text("**hola**".into())));
}

#[test]
fn html_alone_is_enough_to_be_rich() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![inline("HTML Format", b"<i>hola</i>"), unicode("hola")],
    };
    let content = content_of(&item, None);
    assert!(content.rich);
    assert_eq!(content.html.as_deref(), Some("<i>hola</i>"));
}

#[test]
fn plain_rtf_alone_is_rich_and_a_blob_reads_like_an_inline_payload() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("Rich Text Format", b"{\\rtf1 hola}"),
            Format {
                id: "CF_UNICODETEXT".into(),
                payload: Payload::Blob(utf16_of("hola")),
            },
        ],
    };
    let content = content_of(&item, None);
    assert!(content.rich, "el RTF a solas ya es enriquecido");
    assert_eq!(
        content.text.as_deref(),
        Some("hola"),
        "un blob se lee igual que un inline"
    );
}

#[test]
fn a_rich_text_with_an_image_offers_both_families() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("Rich Text Format", b"{\\rtf1 hola}"),
            unicode("hola"),
            inline("PNG", &[137, 80, 78, 71]),
        ],
    };
    assert_eq!(
        forms_for(&content_of(&item, None)),
        vec![
            Form::PlainText,
            Form::ImageJpeg,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ],
        "un documento con una imagen incrustada se puede pegar como texto o como su imagen"
    );
}

#[test]
fn an_rtf_only_copy_is_rich_but_has_no_markdown() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("Rich Text Format", b"{\\rtf1 hola}"),
            unicode("hola"),
        ],
    };
    let content = content_of(&item, None);
    assert!(content.rich);
    assert_eq!(content.html, None);
    assert_eq!(
        forms_for(&content),
        vec![
            Form::PlainText,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ]
    );
}

#[test]
fn a_drop_becomes_its_paths_and_a_link_carries_no_title() {
    let files = Item {
        kind: Some(Kind::File),
        formats: vec![inline(
            "CF_HDROP",
            &drop_of(&[r"C:\Mis Documentos\cp a9.png", r"C:\dos.txt"]),
        )],
    };
    let content = content_of(&files, None);
    assert_eq!(
        content.paths,
        vec![r"C:\Mis Documentos\cp a9.png", r"C:\dos.txt"]
    );
    assert_eq!(content.text, None);
    assert_eq!(forms_for(&content), vec![Form::Path, Form::FileName]);

    let link = Item {
        kind: Some(Kind::Link),
        formats: vec![
            unicode("https://ejemplo.test"),
            inline("Chromium internal source URL", b"https://ejemplo.test"),
        ],
    };
    let content = content_of(&link, None);
    assert_eq!(content.title, None);
    let forms = forms_for(&content);
    assert!(forms.contains(&Form::LinkMarkdown));
    assert!(
        !forms.contains(&Form::LinkTitled),
        "with no title there is no titled form"
    );
}

#[test]
fn a_stored_image_and_what_was_read_in_it() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![inline("PNG", &[137, 80, 78, 71])],
    };
    let content = content_of(&item, Some("Pedido 4417"));
    assert_eq!(content.image, Some(&[137u8, 80, 78, 71][..]));
    assert_eq!(content.ocr, Some("Pedido 4417"));
    assert!(!content.rich);
    assert_eq!(forms_for(&content), vec![Form::ImageJpeg, Form::ImageOcr]);
}

#[test]
fn a_bitmap_only_copy_is_the_png_we_transcoded_from_it() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "CF_DIBV5".into(),
                payload: Payload::Announced { size: Some(4) },
            },
            inline("CF_DIB", &[40, 0, 0, 0]),
            inline(SYNTHETIC_IMAGE, &[137, 80, 78, 71]),
        ],
    };
    let content = content_of(&item, None);
    assert_eq!(
        content.image,
        Some(&[137u8, 80, 78, 71][..]),
        "the raw DIB is not offered: the image is the synthetic PNG"
    );
    let both = Item {
        kind: Some(Kind::Image),
        formats: vec![inline(SYNTHETIC_IMAGE, &[1]), inline("PNG", &[2])],
    };
    assert_eq!(
        content_of(&both, None).image,
        Some(&[2u8][..]),
        "el PNG de la fuente manda si lo hay"
    );
}

#[test]
fn a_png_beside_a_jpeg_stays_the_image_it_shows() {
    let snip = Item {
        kind: Some(Kind::Image),
        formats: vec![
            inline("PNG", &[137, 80, 78, 71]),
            inline("JFIF", &[0xFF, 0xD8, 0xFF]),
            inline("CF_DIB", &[40, 0, 0, 0]),
        ],
    };
    assert_eq!(
        content_of(&snip, None).image,
        Some(&[137u8, 80, 78, 71][..])
    );
    let transcoded = Item {
        kind: Some(Kind::Image),
        formats: vec![
            inline("JFIF", &[0xFF, 0xD8, 0xFF]),
            inline(SYNTHETIC_IMAGE, &[1, 2, 3]),
        ],
    };
    assert_eq!(content_of(&transcoded, None).image, Some(&[1u8, 2, 3][..]));
    let announced = Item {
        kind: Some(Kind::Image),
        formats: vec![
            Format {
                id: "JFIF".into(),
                payload: Payload::Announced { size: Some(3) },
            },
            inline("PNG", &[137, 80, 78, 71]),
        ],
    };
    assert_eq!(
        content_of(&announced, None).image,
        Some(&[137u8, 80, 78, 71][..])
    );
}

#[test]
fn what_the_store_wrote_itself_is_read_back_the_same_way() {
    let edited = Item::plain("editado a mano");
    assert_eq!(
        content_of(&edited, None).text.as_deref(),
        Some("editado a mano")
    );
    let synthetic = Item {
        kind: Some(Kind::Image),
        formats: vec![inline(SYNTHETIC_IMAGE, &[1, 2, 3])],
    };
    assert_eq!(content_of(&synthetic, None).image, Some(&[1u8, 2, 3][..]));
}

#[test]
fn the_system_text_wins_over_the_synthetic_one() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![inline(SYNTHETIC_TEXT, b"sintetico"), unicode("del sistema")],
    };
    assert_eq!(content_of(&item, None).text.as_deref(), Some("del sistema"));
}

#[test]
fn bytes_that_are_not_text_do_not_pretend_to_be() {
    let lone_surrogate = [0x00, 0xD8, 0x00, 0x00];
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![
            inline("CF_UNICODETEXT", &lone_surrogate),
            inline("HTML Format", &[0xff, 0xfe, 0x00]),
        ],
    };
    let content = content_of(&item, None);
    assert_eq!(content.text, None);
    assert_eq!(content.html, None);
    assert!(!content.rich, "unreadable HTML does not make an item rich");
}

fn described(names: &[&str]) -> Item {
    let entries: Vec<(&str, Option<u64>, bool)> =
        names.iter().map(|name| (*name, Some(1), false)).collect();
    Item {
        kind: Some(Kind::File),
        formats: vec![inline(
            crate::virtual_files::DESCRIPTOR,
            &crate::virtual_files::descriptor_of(&entries),
        )],
    }
}

#[test]
fn a_drop_of_three_paths_holds_three_files() {
    let item = Item {
        kind: Some(Kind::File),
        formats: vec![inline(
            "CF_HDROP",
            &drop_of(&[r"C:\a.png", r"C:\b.png", r"C:\c.png"]),
        )],
    };
    assert_eq!(files_in(&item), 3);
}

#[test]
fn a_clip_without_files_holds_none() {
    let item = Item {
        kind: Some(Kind::Text),
        formats: vec![unicode("hola")],
    };
    assert_eq!(files_in(&item), 0);
}

#[test]
fn a_descriptor_counts_each_file_it_names() {
    assert_eq!(files_in(&described(&["a.png", "b.png"])), 2);
}

#[test]
fn what_is_nested_in_a_folder_counts_as_that_folder() {
    let item = described(&["dir", r"dir\x.txt", r"dir\y.txt", "c.txt"]);
    assert_eq!(files_in(&item), 2);
    assert_eq!(files_in(&described(&[r"Dir\x.txt", r"dir\y.txt"])), 1);
}

fn picked_files() -> Item {
    Item {
        kind: Some(Kind::Image),
        formats: vec![
            inline(
                "CF_HDROP",
                &drop_of(&[r"C:\p\a.png", r"C:\p\b.png", r"C:\p\c.png"]),
            ),
            unicode(r"C:\p\a.png C:\p\b.png C:\p\c.png"),
            inline("PNG", b"png-bytes"),
        ],
    }
}

#[test]
fn a_narrowed_group_lists_only_the_kept_paths() {
    let kept = [r"C:\p\a.png".to_owned(), r"C:\p\c.png".to_owned()];
    let narrowed = narrowed(&picked_files(), &kept);
    assert_eq!(content_of(&narrowed, None).paths, kept.to_vec());
    assert_eq!(files_in(&narrowed), 2);
}

#[test]
fn a_narrowed_group_keeps_its_kind_and_drops_every_other_format() {
    let narrowed = narrowed(&picked_files(), &[r"C:\p\b.png"]);
    assert_eq!(narrowed.kind, Some(Kind::Image));
    let ids: Vec<&str> = narrowed.formats.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, vec!["CF_HDROP", "Preferred DropEffect"]);
    let content = content_of(&narrowed, None);
    assert_eq!(content.text, None);
    assert_eq!(content.image, None);
    assert_eq!(files_in(&narrowed), 1);
}

#[test]
fn a_narrowed_group_asks_to_be_copied_not_moved() {
    let narrowed = narrowed(&picked_files(), &[r"C:\p\a.png"]);
    let effect = narrowed
        .formats
        .iter()
        .find(|one| one.id == "Preferred DropEffect")
        .expect("drop effect");
    assert_eq!(
        effect.payload,
        Payload::Inline(crate::transfer::COPY.to_le_bytes().to_vec())
    );
}

fn real_jpeg(width: u32, height: u32) -> Vec<u8> {
    let canvas = image::RgbImage::from_pixel(width, height, image::Rgb([200, 40, 40]));
    let mut out = Vec::new();
    image::DynamicImage::ImageRgb8(canvas)
        .write_to(
            &mut std::io::Cursor::new(&mut out),
            image::ImageFormat::Jpeg,
        )
        .expect("a small canvas encodes as jpeg");
    out
}

#[test]
fn a_jfif_only_copy_is_an_image_with_a_thumbnail_and_a_jpeg_form() {
    let jpeg = real_jpeg(40, 20);
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![inline("JFIF", &jpeg)],
    };
    let content = content_of(&item, Some("Pedido 4417"));
    assert_eq!(content.image, Some(&jpeg[..]));
    assert_eq!(forms_for(&content), vec![Form::ImageJpeg, Form::ImageOcr]);
    assert_eq!(forms_for(&content_of(&item, None)), vec![Form::ImageJpeg]);
    let image = content.image.expect("the jpeg is the image");
    assert!(cp_core::thumbnail::of_image(image, cp_core::thumbnail::MAX_SIDE).is_some());
    let size = cp_core::thumbnail::size_of(image).expect("the jpeg has a size");
    assert_eq!((size.width, size.height), (40, 20));
    assert!(matches!(
        render(Form::ImageJpeg, &content),
        Some(Rendered::Jpeg(_))
    ));
}

#[test]
fn a_jfif_with_an_announced_bitmap_is_the_jpeg_it_carries() {
    let jpeg = real_jpeg(16, 16);
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![
            inline("JFIF", &jpeg),
            Format {
                id: "CF_DIB".into(),
                payload: Payload::Announced { size: Some(1024) },
            },
        ],
    };
    assert_eq!(content_of(&item, None).image, Some(&jpeg[..]));
}

#[test]
fn a_synthetic_jpeg_alone_is_the_image() {
    let item = Item {
        kind: Some(Kind::Image),
        formats: vec![inline(SYNTHETIC_JPEG, &[0xFF, 0xD8, 0xFF, 0xE0])],
    };
    assert_eq!(
        content_of(&item, None).image,
        Some(&[0xFFu8, 0xD8, 0xFF, 0xE0][..])
    );
}
