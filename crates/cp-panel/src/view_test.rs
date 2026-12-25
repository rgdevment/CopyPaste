use super::*;
use crate::tongues::{en, es, four, zh, zh_hant};

const TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJjbG91ZGZsYXJlIiwic3ViIjoicm9kcmlnbyIsImV4cCI6MTc5MDk1MjkxNn0.firma";
use cp_core::search::{Excerpt, Segment};
use cp_store::{FoundIn, Snippet};

fn row(kind: Option<Kind>) -> Listed {
    Listed {
        id: 7,
        modified_at: 1_000_000,
        created_at: 1_000_000,
        kind,
        preview: "hola mundo".into(),
        app: Some("Mail".into()),
        label: None,
        color: 0,
        thumb_path: None,
        paste_count: 3,
        last_used_at: None,
        broken_since: None,
        pinned: true,
        group: String::new(),
        files: None,
        snippet: None,
    }
}

#[test]
fn a_row_becomes_the_card_the_panel_draws() {
    let card = card_of(&row(Some(Kind::Json)), 1_000_000 + 9 * 60_000, None, 2);
    assert_eq!(card.id, 7);
    assert_eq!(card.kind.as_str(), "json");
    assert_eq!(card.title.as_str(), "JSON");
    assert_eq!(card.source.as_str(), "Mail");
    assert_eq!(card.times.as_str(), "3");
    assert_eq!(card.age.as_str(), "9 min");
    assert_eq!(card.body.as_str(), "hola mundo");
    assert!(card.mono);
    assert!(!card.has_thumb);
    assert!(card.pinned);
}

#[test]
fn a_search_hit_shows_its_excerpt_instead_of_the_preview() {
    let mut hit = row(Some(Kind::Text));
    hit.snippet = Some(Snippet {
        found_in: FoundIn::Text,
        excerpt: Excerpt {
            segments: vec![
                Segment {
                    text: "…la ".into(),
                    matched: false,
                },
                Segment {
                    text: "reunión".into(),
                    matched: true,
                },
                Segment {
                    text: " del jueves…".into(),
                    matched: false,
                },
            ],
        },
    });
    let card = card_of(&hit, 2_000_000, None, 2);
    assert_eq!(card.body.as_str(), "…la reunión del jueves…");
    assert!(!card.mono);
    assert_eq!(card.times.as_str(), "3");
}

#[test]
fn what_was_pasted_once_or_never_carries_no_count() {
    let mut once = row(None);
    once.paste_count = 1;
    once.app = None;
    let card = card_of(&once, 1_000_000, None, 2);
    assert_eq!(card.times.as_str(), "");
    assert_eq!(
        card.source.as_str(),
        "",
        "a card from nowhere says nothing, because a dash beside a separator reads as noise"
    );
    assert_eq!(card.under.as_str(), "");
    assert_eq!(card.title.as_str(), "Texto");
}

#[test]
fn every_chip_sits_where_its_count_puts_it() {
    let facets = [
        Facet {
            kind: Kind::Image,
            count: 2,
        },
        Facet {
            kind: Kind::Text,
            count: 3,
        },
        Facet {
            kind: Kind::Code,
            count: 0,
        },
        Facet {
            kind: Kind::File,
            count: 2,
        },
    ];
    let chosen = ["text".to_owned()];
    let chips = chips_of(&facets, &chosen);
    let keys: Vec<&str> = chips.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        keys,
        ["text", "file", "image"],
        "solo tipos, del que más tiene al que menos"
    );
    assert!(
        chips[0].selected,
        "the chosen one is marked wherever it lands"
    );
    assert!(!chips[1].selected);
    assert_eq!(chips[0].count.as_str(), "3");
    assert!(
        chips
            .iter()
            .all(|one| one.key != "all" && one.key != "pinned"),
        "todo y anclados no son tipos y no viven aquí"
    );

    assert!(
        chips_of(&[], &[]).is_empty(),
        "with no facets there is no row"
    );
}

fn excerpt_of(parts: &[(&str, bool)]) -> Excerpt {
    Excerpt {
        segments: parts
            .iter()
            .map(|(text, matched)| Segment {
                text: (*text).into(),
                matched: *matched,
            })
            .collect(),
    }
}

#[test]
fn the_excerpt_breaks_into_what_goes_before_the_hit_and_what_follows() {
    let excerpt = excerpt_of(&[
        ("confirmamos la ", false),
        ("reunión", true),
        (" del jueves a las 16:30", false),
    ]);
    assert_eq!(
        parts_of(&excerpt),
        (
            "confirmamos la ".into(),
            "reunión".into(),
            " del jueves a las 16:30".into()
        )
    );
}

#[test]
fn an_excerpt_with_nothing_matched_is_all_text_and_no_hit() {
    let (lead, hit, tail) = parts_of(&excerpt_of(&[("sin coincidencias", false)]));
    assert_eq!(lead, "sin coincidencias");
    assert!(hit.is_empty(), "with no hit there is nothing to highlight");
    assert!(tail.is_empty());
}

#[test]
fn a_long_lead_is_cut_from_the_left_so_the_hit_does_not_fall_off() {
    let long = "una entrada muy larga que empuja el término lejos del principio ";
    let (lead, hit, _) = parts_of(&excerpt_of(&[(long, false), ("término", true)]));
    assert!(lead.starts_with('…'), "it is cut from the left: {lead}");
    assert!(lead.chars().count() <= LEAD + 1);
    assert!(lead.ends_with("lejos del principio "));
    assert_eq!(hit, "término");
}

#[test]
fn a_row_that_matched_carries_its_three_parts() {
    let mut row = row(Some(Kind::Text));
    row.snippet = Some(Snippet {
        found_in: FoundIn::Text,
        excerpt: excerpt_of(&[("antes de ", false), ("esto", true), (" y después", false)]),
    });
    let card = card_of(&row, 1_000_000, None, 2);
    assert!(card.found);
    assert_eq!(card.lead.as_str(), "antes de ");
    assert_eq!(card.hit.as_str(), "esto");
    assert_eq!(card.tail.as_str(), " y después");
}

const EXPIRED: &str =
    "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.eyJleHAiOjE3MDAwMDAwMDAsInN1YiI6ImNwLTMifQ.sig";

#[test]
fn a_card_wears_what_is_wrong_with_it() {
    let mut broken = row(Some(Kind::File));
    broken.broken_since = Some(10);
    assert_eq!(alert_of(&broken, None, 1_000), "No encontrado");
    assert_eq!(badge_of(None, None, 0), "");

    let plain = row(Some(Kind::Text));
    assert_eq!(alert_of(&plain, None, 1_000), "");

    let mut token = row(Some(Kind::Token));
    token.preview = EXPIRED.into();
    let claims = claims_in(&token);
    assert_eq!(
        badge_of(claims.as_ref(), None, 0),
        "JWT",
        "un token legible se marca"
    );
    assert_eq!(
        alert_of(&token, claims.as_ref(), 1_700_000_001_000),
        "CADUCADO",
        "pasado el exp, se dice"
    );
    assert_eq!(
        alert_of(&token, claims.as_ref(), 1_600_000_000_000),
        "",
        "antes del exp, no"
    );

    let mut fake = row(Some(Kind::Token));
    fake.preview = "no-es-un-token".into();
    assert_eq!(
        badge_of(claims_in(&fake).as_ref(), None, 0),
        "",
        "lo que no se lee no lleva insignia"
    );
}

#[test]
fn a_card_asks_for_as_many_lines_as_its_text_needs() {
    assert_eq!(
        lines_of("#FF8800"),
        2,
        "what is short does not grow when it opens"
    );
    assert_eq!(lines_of(""), 2);
    assert_eq!(lines_of(&"a".repeat(PER_LINE)), 2);
    assert_eq!(
        lines_of(&"a".repeat(PER_LINE + 1)),
        2,
        "two lines are still the floor"
    );
    assert_eq!(lines_of(&"a".repeat(PER_LINE * 3)), 3);
    assert_eq!(
        lines_of(&"a".repeat(PER_LINE * 20)),
        7,
        "and there is a ceiling"
    );
    assert_eq!(
        lines_of(
            "uno
dos
tres
cuatro"
        ),
        4,
        "los saltos cuentan"
    );
}

#[test]
fn a_hash_in_the_search_box_becomes_a_kind_filter() {
    assert_eq!(sweeten("#ip"), "k:ip");
    assert_eq!(sweeten("#imagen playa"), "k:image playa");
    assert_eq!(sweeten("#Código git"), "k:code git");
    assert_eq!(sweeten("#vídeo"), "k:video");
    assert_eq!(sweeten("reunión jueves"), "reunión jueves");
    assert_eq!(
        sweeten("#loquesea"),
        "",
        "lo que no es una clase no se busca como texto"
    );
    assert_eq!(sweeten("#loquesea jira"), "jira");
    assert_eq!(sweeten("#carpeta #texto"), "k:folder k:text");
    assert_eq!(
        sweeten("-#imagen playa"),
        "-k:image playa",
        "y se puede excluir"
    );
    assert_eq!(
        sweeten("-reunión"),
        "-reunión",
        "el menos suelto no se toca"
    );
}

#[test]
fn every_form_answers_to_its_key() {
    for form in Form::ALL {
        assert_eq!(form_of(form.as_str()), Some(form));
    }
    assert_eq!(form_of("no-existe"), None);
}

#[test]
fn nothing_the_panel_says_is_left_untranslated() {
    for form in Form::ALL {
        let (es, en, zh, zh_hant) = four(form_text(form));
        assert!(
            !es.is_empty() && !en.is_empty() && !zh.is_empty() && !zh_hant.is_empty(),
            "{form:?} was left without a name"
        );
    }
    for kind in [None, Some(Kind::Text), Some(Kind::Code), Some(Kind::Image)] {
        let (es, en, zh, zh_hant) = four(kind_text(kind));
        assert!(
            !es.is_empty() && !en.is_empty() && !zh.is_empty() && !zh_hant.is_empty(),
            "{kind:?} was left without a name"
        );
    }
}

#[test]
fn what_is_written_in_english_is_not_the_spanish_copied_over() {
    let english: Vec<&str> = Form::ALL
        .into_iter()
        .map(|form| four(form_text(form)).1)
        .collect();
    let shared = Form::ALL
        .into_iter()
        .filter(|form| {
            let (es, en, _, _) = four(form_text(*form));
            es == en
        })
        .count();
    assert!(shared <= 3, "too many forms left untranslated: {shared}");
    assert!(english.iter().all(|said| !said.contains('ó')));
}

#[test]
fn an_empty_list_explains_itself_in_both_tongues() {
    for english in [es(), en()] {
        let (title, hint) = empty_in(english, "", false, false);
        assert!(!title.is_empty() && !hint.is_empty());
        let (asked, _) = empty_in(english, "perdido", false, false);
        assert!(asked.contains("perdido"), "{asked}");
    }
    assert_ne!(
        empty_in(es(), "", true, false).0,
        empty_in(en(), "", true, false).0
    );
}

#[test]
fn the_count_reads_the_way_each_tongue_counts() {
    assert_eq!(count_in(es(), 0), "sin elementos");
    assert_eq!(count_in(es(), 1), "1 elemento");
    assert_eq!(count_in(es(), 7), "7 elementos");
    assert_eq!(count_in(en(), 0), "nothing kept");
    assert_eq!(count_in(en(), 1), "1 item");
    assert_eq!(count_in(en(), 7), "7 items");
}

#[test]
fn every_form_has_a_name_for_the_sheet() {
    for form in Form::ALL {
        assert!(!label_of_form(form).is_empty(), "{form:?} has no name");
    }
}

#[test]
fn an_empty_list_says_why_it_is_empty() {
    assert_eq!(
        empty_of("", false, false),
        (
            "Todavía no hay nada".into(),
            "Lo que copies aparece aquí".into()
        )
    );
    assert_eq!(empty_of("  ", true, false).0, "No hay nada anclado");
    assert_eq!(empty_of("", false, true).0, "No hay nada de este tipo");

    let (title, hint) = empty_of(",", false, false);
    assert_eq!(title, "Nada coincide con «,»");
    assert!(hint.contains("por palabras"), "a comma is not a word");

    let (title, hint) = empty_of("reunion", false, true);
    assert_eq!(title, "Nada coincide con «reunion»");
    assert!(hint.contains("quita el filtro"));

    assert_eq!(
        empty_of("reunion", false, false).1,
        "Prueba con menos letras"
    );
    assert_eq!(
        empty_of(
            "una consulta larguísima que no cabe en la tarjeta",
            false,
            false
        )
        .0,
        "Nada coincide con «una consulta larguísima…»"
    );
}

#[test]
fn big_counts_are_shortened_so_the_pill_stays_a_pill() {
    assert_eq!(compact(999), "999");
    assert_eq!(compact(1_250), "1.2k");
    assert_eq!(compact(50_000), "50k");
    assert_eq!(compact(1_000), "1k");
    assert_eq!(compact(9_999), "9.9k");
    assert_eq!(compact(1_500_000), "1500k");
    assert_eq!(count_text(0), "sin elementos");
    assert_eq!(count_text(1), "1 elemento");
    assert_eq!(count_text(50_000), "50000 elementos");
}

#[test]
fn a_closed_card_shows_content_where_the_indentation_was() {
    let pretty = "{\n  \"annotations\": [\n    {\n      \"id\": 1,\n      \"note\": \"revisar\"\n    }\n  ]\n}";
    let squeezed = squeezed_of(pretty);
    assert!(
        squeezed.starts_with("{ \"annotations\": [ { \"id\": 1, \"note\": \"revisar\" }"),
        "«{squeezed}»"
    );
    assert!(!squeezed.contains('\n'));
    assert!(!squeezed.contains("  "), "no run of spaces survives");
}

#[test]
fn squeezing_leaves_a_single_line_alone() {
    assert_eq!(
        squeezed_of("ya viene en una linea"),
        "ya viene en una linea"
    );
    assert_eq!(squeezed_of(""), "");
    assert_eq!(squeezed_of("   \n\t  "), "");
}

#[test]
fn squeezing_keeps_the_words_and_their_order() {
    let said = "primero\n\n\tsegundo   tercero\r\ncuarto ";
    assert_eq!(squeezed_of(said), "primero segundo tercero cuarto");
}

#[test]
fn a_colour_card_carries_the_colour_it_is() {
    let mut said = row(Some(Kind::Color));
    said.preview = "#FF8800".into();
    let card = card_of(&said, 1_000_000, None, 2);
    assert!(card.paints, "the only type whose content is its appearance");
    assert_eq!(card.paint.red(), 0xFF);
    assert_eq!(card.paint.green(), 0x88);
    assert_eq!(card.paint.blue(), 0x00);
    assert_eq!(card.paint.alpha(), 0xFF);
}

#[test]
fn the_colour_is_read_from_the_first_line_whatever_shape_it_has() {
    for (said, red, green, blue) in [
        ("#F80", 0xFF, 0x88, 0x00),
        ("rgb(1, 2, 3)", 1, 2, 3),
        ("hsl(120, 100%, 50%)", 0, 255, 0),
        ("#FF8800\ntrailing noise", 0xFF, 0x88, 0x00),
    ] {
        let mut one = row(Some(Kind::Color));
        one.preview = said.into();
        let card = card_of(&one, 1_000_000, None, 2);
        assert!(card.paints, "«{said}»");
        assert_eq!(
            (card.paint.red(), card.paint.green(), card.paint.blue()),
            (red, green, blue),
            "«{said}»"
        );
    }
}

#[test]
fn nothing_else_pretends_to_be_a_colour() {
    for kind in [Kind::Text, Kind::Json, Kind::Link, Kind::File, Kind::Token] {
        let mut said = row(Some(kind));
        said.preview = "#FF8800".into();
        assert!(
            !card_of(&said, 1_000_000, None, 2).paints,
            "{kind:?} holds text that looks like a colour, and is not one"
        );
    }
    let mut unreadable = row(Some(Kind::Color));
    unreadable.preview = "not a colour at all".into();
    assert!(
        !card_of(&unreadable, 1_000_000, None, 2).paints,
        "and a colour nobody can parse draws no swatch"
    );
}

#[test]
fn a_file_card_knows_its_name_apart_from_its_folder() {
    let mut said = row(Some(Kind::File));
    said.preview = r"D:\Mario\Downloads\b774f629-9376-419f-9a7b-d390e7f775c2.pdf".into();
    let card = card_of(&said, 1_000_000, None, 2);
    assert_eq!(
        card.folder_name.as_str(),
        "b774f629-9376-419f-9a7b-d390e7f775c2.pdf",
        "the name is what says which file it is, so it cannot be the part that gets cut"
    );
    assert_eq!(card.folder_parent.as_str(), r"D:\Mario\Downloads\");
    assert_eq!(card.papers_format.as_str(), "PDF");
}

#[test]
fn a_file_with_no_extension_still_says_which_file_it_is() {
    let mut said = row(Some(Kind::File));
    said.preview = r"D:\Mario\LICENSE".into();
    let card = card_of(&said, 1_000_000, None, 2);
    assert_eq!(card.folder_name.as_str(), "LICENSE");
    assert_eq!(
        card.papers_format.as_str(),
        "",
        "there is no format to show, so the card draws a glyph instead of an empty box"
    );
}

#[test]
fn the_second_line_says_what_each_type_already_knows() {
    let mut json = row(Some(Kind::Json));
    json.preview = r#"{"a": 1, "b": {"c": 2}}"#.into();
    let said = card_of(&json, 1_000_000, None, 2).under.to_string();
    assert!(
        !said.is_empty(),
        "JSON knows its keys and its depth: «{said}»"
    );

    let mut file = row(Some(Kind::File));
    file.preview = r"D:\Mario\Downloads\one.yml".into();
    let said = card_of(&file, 1_000_000, None, 2).under.to_string();
    assert!(said.contains("YML"), "«{said}»");
    assert!(said.contains("Downloads"), "«{said}»");
    assert!(
        !said.ends_with('\\') && !said.ends_with('/'),
        "the trailing separator is noise: «{said}»"
    );

    let mut folder = row(Some(Kind::Folder));
    folder.preview = r"D:\Mario\Downloads".into();
    let said = card_of(&folder, 1_000_000, None, 2).under.to_string();
    assert!(said.contains("Mario"), "the folder it lives in: «{said}»");
}

#[test]
fn the_first_line_of_a_file_is_its_name_not_its_path() {
    let mut said = row(Some(Kind::File));
    said.preview = r"D:\Mario\Downloads\a-very-long-name.yml".into();
    assert_eq!(
        card_of(&said, 1_000_000, None, 2).headline.as_str(),
        "a-very-long-name.yml"
    );
    let mut folder = row(Some(Kind::Folder));
    folder.preview = r"D:\Mario\Downloads".into();
    assert_eq!(
        card_of(&folder, 1_000_000, None, 2).headline.as_str(),
        "Downloads"
    );
}

#[test]
fn a_text_of_one_line_says_nothing_more_and_a_long_one_says_how_much_more() {
    let mut one = row(Some(Kind::Text));
    one.preview = "just one line".into();
    assert_eq!(
        card_of(&one, 1_000_000, None, 2).under.as_str(),
        "Mail · ×3",
        "there is nothing the card is hiding, so only where it came from and how often it was used"
    );
    let mut many = row(Some(Kind::Text));
    many.preview = "first\nsecond\nthird".into();
    let said = card_of(&many, 1_000_000, None, 2).under.to_string();
    assert!(said.contains('2'), "two more lines are waiting: «{said}»");
}

#[test]
fn what_needs_no_second_line_gets_none() {
    for kind in [Kind::Uuid, Kind::Ip, Kind::Email, Kind::Phone, Kind::Color] {
        let mut said = row(Some(kind));
        said.preview = "something".into();
        assert_eq!(
            card_of(&said, 1_000_000, None, 2).under.as_str(),
            "Mail · ×3",
            "{kind:?}: the glyph already says what it is, so only the app and the count are left"
        );
    }
}

#[test]
fn a_name_of_only_spaces_clears_the_name() {
    assert_eq!(super::name_worth_keeping("   	  "), None);
    assert_eq!(super::name_worth_keeping(""), None);
}

#[test]
fn a_name_is_one_line_however_it_was_pasted() {
    assert_eq!(
        super::name_worth_keeping(
            "  claves   de
  produccion 
"
        ),
        Some("claves de produccion".to_owned()),
        "a label reads on one line, so the line breaks of a paste do not survive it"
    );
}

#[test]
fn a_name_longer_than_the_row_is_cut_to_the_room_there_is() {
    let said = "a".repeat(super::NAME_ROOM + 40);
    let kept = super::name_worth_keeping(&said).expect("a name");
    assert_eq!(kept.chars().count(), super::NAME_ROOM);
}

#[test]
fn a_name_is_cut_by_letters_and_not_by_bytes() {
    let said = "ñ".repeat(super::NAME_ROOM + 5);
    let kept = super::name_worth_keeping(&said).expect("a name");
    assert_eq!(
        kept.chars().count(),
        super::NAME_ROOM,
        "cutting a two byte letter in half would not even be text"
    );
}

#[test]
fn a_card_with_nothing_to_quote_puts_what_it_knows_on_the_first_line() {
    let (first, second) = super::top_line(String::new(), "476×576".to_owned(), "Imagen");
    assert_eq!(first, "476×576");
    assert_eq!(
        second, "",
        "una captura no tiene texto que citar, y una primera linea vacia se lee como una tarjeta rota"
    );
}

#[test]
fn a_card_with_something_to_quote_keeps_both_lines_where_they_were() {
    let (first, second) =
        super::top_line("git add -A".to_owned(), "+3 líneas más".to_owned(), "Texto");
    assert_eq!(first, "git add -A");
    assert_eq!(second, "+3 líneas más");
}

#[test]
fn a_first_line_of_only_spaces_counts_as_empty() {
    let (first, second) = super::top_line(
        "   
 "
        .to_owned(),
        "2 claves".to_owned(),
        "JSON",
    );
    assert_eq!(first, "2 claves");
    assert_eq!(second, "");
}

#[test]
fn the_card_asks_for_the_same_lines_the_model_reserves() {
    let store = cp_store::Store::in_memory().expect("esquema");
    let token =
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJhIiwic3ViIjoiYiIsImV4cCI6MX0.firma";
    store.insert_text("t", token, 1).expect("insert");
    let page = store
        .list(&cp_store::Filter::default(), 10, None)
        .expect("pagina");
    let row = page.rows.first().expect("una fila");
    let body = super::body_of(row);
    let card = super::card_of(row, 2, None, 2);
    assert_eq!(
        card.lines,
        super::open_lines_of(row, &body, 1_000_000),
        "el delegado dibuja con card.lines y el modelo reserva con la misma cuenta: si se separan, la tarjeta se corta"
    );
    assert!(
        card.lines > super::lines_of(&body),
        "un token con claves pide mas alto que su texto suelto"
    );
}

#[test]
fn the_second_line_keeps_the_app_and_what_the_card_says() {
    assert_eq!(super::under_line("476×576", "Orca", ""), "476×576 · Orca");
}

#[test]
fn a_card_from_nowhere_does_not_drag_a_dangling_separator() {
    assert_eq!(
        super::under_line("476×576", "", ""),
        "476×576",
        "a card with no application behind it used to read «476×576 · —», and a dash is not a name"
    );
    assert_eq!(super::under_line("", "Orca", ""), "Orca");
    assert_eq!(super::under_line("  ", "  ", ""), "");
}

#[test]
fn a_named_card_still_says_what_it_holds() {
    let under = super::under_line("cargo build --workspace", "Orca", "");
    assert!(
        under.starts_with("cargo build --workspace"),
        "naming a card must not hide what is in it: {under}"
    );
}

#[test]
fn the_age_a_card_shows_is_the_one_the_list_is_sorted_by() {
    let mut said = row(Some(Kind::Image));
    said.modified_at = 1_000;
    said.last_used_at = Some(500_000);
    assert_eq!(
        super::touched_of(&said),
        500_000,
        "the list orders by MAX(modified_at, last_used_at), so a card that shows only modified_at \
         sits above one that reads newer and the order looks made up"
    );

    said.last_used_at = None;
    assert_eq!(super::touched_of(&said), 1_000);

    said.last_used_at = Some(1);
    assert_eq!(
        super::touched_of(&said),
        1_000,
        "pasting something long after copying it must not make it look older"
    );
}

#[test]
fn the_lines_an_open_card_asks_for_are_its_body_plus_its_table_and_a_gap() {
    let mut text = row(Some(Kind::Text));
    text.preview = "una sola linea".into();
    let body = super::body_of(&text);
    assert_eq!(
        super::open_lines_of(&text, &body, 1_000_000),
        super::lines_of(&body),
        "with no table there is nothing to add"
    );

    let mut token = row(Some(Kind::Token));
    token.preview = TOKEN.into();
    let body = super::body_of(&token);
    let rows = i32::try_from(crate::token::rows_in(TOKEN, 1_000_000, es())).expect("a few");
    assert!(rows > 0);
    assert_eq!(
        super::open_lines_of(&token, &body, 1_000_000),
        1 + rows + 1,
        "with a table to read, the token itself is folded to one elided line: that line, the gap,          and a line per claim"
    );
}

#[test]
fn only_a_token_is_read_as_a_token() {
    let mut said = row(Some(Kind::Text));
    said.preview = TOKEN.into();
    let card = card_of(&said, 1_000_000, None, 2);
    assert!(
        !card.claims,
        "a text that happens to look like a JWT is still a text, and must not grow a table"
    );
    said.kind = Some(Kind::Token);
    assert!(card_of(&said, 1_000_000, None, 2).claims);
}

#[test]
fn what_can_be_opened_is_a_path_a_link_or_text_that_can_be_written_out() {
    let mut file = row(Some(Kind::File));
    file.preview = r"D:\Mario\uno.yml".into();
    assert!(card_of(&file, 1_000_000, None, 2).can_open);

    let mut link = row(Some(Kind::Link));
    link.preview = "https://ejemplo.cl/a".into();
    assert!(card_of(&link, 1_000_000, None, 2).can_open);

    for kind in [Kind::Text, Kind::Code, Kind::Json] {
        let mut written = row(Some(kind));
        written.preview = "algo que abrir".into();
        assert!(
            card_of(&written, 1_000_000, None, 2).can_open,
            "{kind:?} is written to a temporary file and opened in the editor"
        );
    }

    for kind in [Kind::Token, Kind::Email] {
        let mut secret = row(Some(kind));
        secret.preview = "nada que abrir".into();
        assert!(
            !card_of(&secret, 1_000_000, None, 2).can_open,
            "{kind:?} is never written to disk, and a button that does nothing is worse than none"
        );
    }
}

#[test]
fn each_type_puts_its_own_fact_on_the_second_line() {
    let mut video = row(Some(Kind::Video));
    video.preview = "clip.mp4".into();
    let meta = [(crate::media::DURATION.to_owned(), "90000".to_owned())]
        .into_iter()
        .collect::<super::MetaOfOne>();
    let said = card_of(&video, 1_000_000, Some(&meta), 2).under.to_string();
    assert!(said.contains("1:30"), "a video says its clock: «{said}»");

    let mut image = row(Some(Kind::Image));
    image.preview = String::new();
    let meta = [
        (crate::media::WIDTH.to_owned(), "800".to_owned()),
        (crate::media::HEIGHT.to_owned(), "600".to_owned()),
    ]
    .into_iter()
    .collect::<super::MetaOfOne>();
    let said = card_of(&image, 1_000_000, Some(&meta), 2);
    assert!(
        said.headline.as_str().contains("800"),
        "an image has nothing to quote, so its measures take the first line: «{}»",
        said.headline
    );

    let mut token = row(Some(Kind::Token));
    token.preview = TOKEN.into();
    let said = card_of(&token, 1_000_000, None, 2).under.to_string();
    assert!(
        said.contains("rodrigo") && said.contains("cloudflare"),
        "a token says who it is for and who signed it: «{said}»"
    );
}

#[test]
fn a_card_pasted_more_than_once_carries_its_count_on_the_second_line() {
    assert_eq!(
        super::under_line("476×576", "Orca", "3"),
        "476×576 · Orca · ×3",
        "the count only shows for what was pasted again, so it earns its place"
    );
    assert_eq!(super::under_line("", "", "7"), "×7");
    assert_eq!(
        super::under_line("476×576", "Orca", ""),
        "476×576 · Orca",
        "pasted once or never says nothing"
    );
}

#[test]
fn the_count_reaches_the_general_list_and_not_only_the_views_by_kind() {
    let mut said = row(Some(Kind::Text));
    said.preview = "algo que pegas mucho".into();
    said.paste_count = 4;
    let card = card_of(&said, 1_000_000, None, 2);
    assert_eq!(card.times.as_str(), "4");
    assert!(
        card.under.as_str().contains("×4"),
        "the general list has no head row, so a count that lives only there is a count nobody \
         sees: «{}»",
        card.under
    );
}

#[test]
fn choosing_a_chip_does_not_move_it() {
    let facets = [
        Facet {
            kind: Kind::Text,
            count: 30,
        },
        Facet {
            kind: Kind::Image,
            count: 20,
        },
        Facet {
            kind: Kind::Json,
            count: 2,
        },
    ];
    let loose: Vec<String> = chips_of(&facets, &[])
        .iter()
        .map(|one| one.key.to_string())
        .collect();
    let picked: Vec<String> = chips_of(&facets, &["json".to_owned()])
        .iter()
        .map(|one| one.key.to_string())
        .collect();
    assert_eq!(
        loose, picked,
        "a strip that rearranges itself under the cursor is a strip you have to read again every \
         time you touch it"
    );
    assert_eq!(loose, ["text", "image", "json"]);
}

#[test]
fn a_folder_says_how_many_things_are_in_it() {
    let mut said = row(Some(Kind::Folder));
    said.preview = r"D:\Mario\Downloads".into();
    let meta = [(crate::folder::ENTRIES.to_owned(), "12".to_owned())]
        .into_iter()
        .collect::<super::MetaOfOne>();
    let under = card_of(&said, 1_000_000, Some(&meta), 2).under.to_string();
    assert!(
        under.contains("12"),
        "the general list asks for this number on every page, so throwing it away was paying for \
         nothing: «{under}»"
    );

    let without = card_of(&said, 1_000_000, None, 2).under.to_string();
    assert!(
        !without.contains("12"),
        "a folder nobody counted says nothing about its contents: «{without}»"
    );
}

#[test]
fn a_name_is_cut_where_a_letter_ends_and_not_where_a_byte_does() {
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    let said = family.repeat(super::NAME_ROOM + 5);
    let kept = super::name_worth_keeping(&said).expect("a name");
    assert!(
        kept.ends_with(family),
        "cutting between the people of a family leaves half a person on the card: {kept:?}"
    );
    assert!(!kept.ends_with('\u{200D}'), "no joiner left hanging");

    let flag = "\u{1F1E8}\u{1F1F1}";
    let kept = super::name_worth_keeping(&flag.repeat(super::NAME_ROOM + 2)).expect("a name");
    assert!(
        kept.ends_with(flag),
        "half a flag is two stray letters: {kept:?}"
    );
}

#[test]
fn a_hit_inside_a_text_of_many_lines_is_shown_on_one() {
    let (lead, hit, tail) = parts_of(&excerpt_of(&[
        ("barra lateral\n  del Finder: el ", false),
        ("mismo", true),
        (" gesto que en o…\n</article>\n", false),
    ]));
    assert_eq!(lead, "barra lateral del Finder: el ");
    assert_eq!(hit, "mismo");
    assert_eq!(tail, " gesto que en o… </article> ");
    assert!(![lead, hit, tail].concat().contains('\n'));
}

#[test]
fn a_colour_says_its_channels_and_anything_else_says_nothing() {
    let mut colour = row(Some(Kind::Color));
    colour.preview = "#FF8800".into();
    assert_eq!(paint_said(&colour), "rgb(255, 136, 0)");
    colour.preview = "#FF880080".into();
    assert_eq!(paint_said(&colour), "rgba(255, 136, 0, 0.50)");
    assert_eq!(paint_said(&row(Some(Kind::Text))), "");
}

#[test]
fn only_what_the_eye_can_see_counts_as_text() {
    for blank in [
        "",
        " ",
        "\n\t\r\n",
        "\u{0}\u{7}",
        "\u{200B}\u{FEFF}",
        "\u{A0}\u{2060}",
    ] {
        assert!(!has_visible_text(blank), "{blank:?} shows nothing");
    }
    for seen in ["a", "  .  ", "\n1\n", "\u{200B}x", "—", "🙂"] {
        assert!(has_visible_text(seen), "{seen:?} shows something");
    }
}

#[test]
fn a_text_with_nothing_to_see_says_so_instead_of_staying_blank() {
    let mut empty = row(Some(Kind::Text));
    empty.preview = " \n\t ".into();
    assert!(says_nothing(&empty));
    let said = nothing_visible_in(crate::say::current());
    assert_eq!(body_of(&empty), said);
    let card = card_of(&empty, 1_000_000, None, 2);
    assert!(card.blank);
    assert_eq!(card.squeezed.as_str(), said);
    assert_eq!(card.opened.as_str(), said);
    assert_eq!(card.face.as_str(), "words");
    let mut unknown = empty.clone();
    unknown.kind = None;
    assert!(says_nothing(&unknown));
}

#[test]
fn a_text_with_words_or_a_thing_that_is_not_text_is_not_blank() {
    let card = card_of(&row(Some(Kind::Text)), 1_000_000, None, 2);
    assert!(!card.blank);
    assert_eq!(card.body.as_str(), "hola mundo");
    for kind in [
        Kind::Image,
        Kind::File,
        Kind::Folder,
        Kind::Audio,
        Kind::Video,
    ] {
        let mut quiet = row(Some(kind));
        quiet.preview = String::new();
        assert!(!says_nothing(&quiet), "{kind:?} shows itself another way");
        assert_eq!(body_of(&quiet), "");
    }
    let mut found = row(Some(Kind::Text));
    found.preview = String::new();
    found.snippet = Some(Snippet {
        found_in: FoundIn::Text,
        excerpt: excerpt_of(&[("hit", true)]),
    });
    assert!(!says_nothing(&found));
}

#[test]
fn the_blank_line_is_said_in_both_tongues() {
    assert_eq!(nothing_visible_in(es()), "Sin texto visible");
    assert_eq!(nothing_visible_in(en()), "No visible text");
}

#[test]
fn a_picture_waiting_for_its_thumbnail_already_wears_the_picture_face() {
    let mut picture = row(Some(Kind::Image));
    picture.preview = String::new();
    let card = card_of(&picture, 1_000_000, None, 2);
    assert!(!card.has_thumb);
    assert_eq!(card.face.as_str(), "thumb");
    assert_eq!(
        face_for(&picture, false, 2).shut_px(),
        face_for(&picture, true, 2).shut_px(),
        "the card keeps its size when the thumbnail lands"
    );
}

#[test]
fn direction_marks_and_soft_hyphens_alone_show_nothing() {
    for blank in [
        "\u{200E}",
        "\u{200F}\u{202B}",
        "\u{00AD}",
        "\u{2066}\u{2069}",
        "\u{2061}",
    ] {
        assert!(!has_visible_text(blank), "{blank:?} shows nothing");
    }
}

#[test]
fn a_preview_cut_at_the_limit_is_never_called_empty() {
    let mut long = row(Some(Kind::Text));
    long.preview = " ".repeat(cp_store::PREVIEW_CHARS);
    assert!(
        !says_nothing(&long),
        "the visible part may come after the cut"
    );
}

#[test]
fn empty_lines_alone_never_promise_more_lines() {
    let mut blank = row(Some(Kind::Text));
    blank.preview = "\n\n\n".into();
    for language in [es(), en(), zh(), zh_hant()] {
        assert_eq!(more_than_shown(language, &blank), "");
    }
}

#[test]
fn a_long_text_card_shows_the_lines_the_chosen_height_allows() {
    let mut long = row(Some(Kind::Text));
    long.preview = "palabra ".repeat(60);
    assert_eq!(card_of(&long, 1_000_000, None, 1).shut_lines, 1);
    assert_eq!(card_of(&long, 1_000_000, None, 3).shut_lines, 3);
    let shut = |most| face_for(&long, false, most).shut_px();
    assert!(shut(3) > shut(2) && shut(2) > shut(1));
}

#[test]
fn the_space_after_the_last_word_reaches_the_search() {
    assert_eq!(sweeten("jira "), "jira ");
    assert_eq!(sweeten("jira"), "jira");
    assert_eq!(sweeten("#imagen jira  "), "k:image jira ");
    assert_eq!(sweeten("   "), "");
}

use crate::odd;

const DENSITIES: [cp_config::Density; 4] = [
    cp_config::Density::Compact,
    cp_config::Density::Normal,
    cp_config::Density::Comfortable,
    cp_config::Density::List,
];

const EVERY_KIND: [Option<Kind>; 10] = [
    None,
    Some(Kind::Text),
    Some(Kind::Code),
    Some(Kind::Json),
    Some(Kind::Link),
    Some(Kind::Email),
    Some(Kind::Color),
    Some(Kind::File),
    Some(Kind::Folder),
    Some(Kind::Token),
];

fn hard_break(one: char) -> bool {
    matches!(one, '\n' | '\r')
}

fn unicode_break(one: char) -> bool {
    matches!(one, '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn odd_row(kind: Option<Kind>, text: &str, found: bool) -> Listed {
    let mut odd = Listed {
        preview: text.into(),
        ..row(kind)
    };
    if found {
        odd.snippet = Some(Snippet {
            found_in: FoundIn::Text,
            excerpt: Excerpt {
                segments: vec![
                    Segment {
                        text: text.chars().take(30).collect(),
                        matched: false,
                    },
                    Segment {
                        text: text.chars().skip(30).take(5).collect(),
                        matched: true,
                    },
                ],
            },
        });
    }
    odd
}

fn cards_with_a_break(breaks: fn(char) -> bool) -> Vec<String> {
    let mut failed = Vec::new();
    for density in DENSITIES {
        for kind in EVERY_KIND {
            for (name, text) in odd::texts() {
                for found in [false, true] {
                    let card = card_of(
                        &odd_row(kind, &text, found),
                        2_000_000,
                        None,
                        density.shut_lines(),
                    );
                    for (field, said) in [
                        ("squeezed", card.squeezed.as_str()),
                        ("headline", card.headline.as_str()),
                        ("link_domain", card.link_domain.as_str()),
                        ("line_one", card.line_one.as_str()),
                    ] {
                        if said.chars().any(breaks) {
                            failed.push(format!(
                                "{density:?} {kind:?} {name} found={found}: {field} {said:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    failed
}

#[test]
fn odd_text_stays_on_one_line_for_every_density() {
    let failed = cards_with_a_break(hard_break);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn odd_text_has_no_unicode_line_separator_in_any_one_line_label() {
    let failed = cards_with_a_break(unicode_break);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_squeezed_body_has_no_edge_or_double_spaces_or_any_separator() {
    for (name, text) in odd::texts() {
        let card = card_of(&odd_row(Some(Kind::Text), &text, false), 2_000_000, None, 2);
        let said = card.squeezed.as_str();
        assert!(
            !said.starts_with(' ') && !said.ends_with(' ') && !said.contains("  "),
            "{name}: {said:?}"
        );
        assert!(
            !said
                .chars()
                .any(|one| hard_break(one) || unicode_break(one)),
            "{name}: {said:?}"
        );
    }
}

#[test]
fn odd_text_gets_a_face_with_a_finite_positive_height_in_every_density() {
    let mut failed = Vec::new();
    for density in DENSITIES {
        for kind in EVERY_KIND {
            for (name, text) in odd::texts() {
                for (found, thumb) in [(false, false), (true, false), (false, true)] {
                    let face = face_for(&odd_row(kind, &text, found), thumb, density.shut_lines());
                    let shut = face.shut_px();
                    if !(shut.is_finite() && shut > 0.0 && face.lines() >= 1) {
                        failed.push(format!(
                            "{density:?} {kind:?} {name} found={found} thumb={thumb}: {shut}"
                        ));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_link_with_an_odd_host_names_a_one_line_domain() {
    for (name, text) in odd::texts() {
        let card = card_of(&odd_row(Some(Kind::Link), &text, false), 2_000_000, None, 2);
        assert!(
            !card.link_domain.chars().any(hard_break),
            "{name}: {:?}",
            card.link_domain
        );
        assert!(!card.headline.is_empty(), "{name} has a headline");
    }
}

#[test]
fn the_counts_and_the_empty_states_speak_chinese() {
    let zh = zh();
    assert_eq!(count_in(zh, 0), "没有记录");
    assert_eq!(count_in(zh, 1), "1 条记录");
    assert_eq!(count_in(zh, 42), "42 条记录");
    assert_eq!(empty_in(zh, "", false, false).0, "这里还没有内容");
    assert_eq!(empty_in(zh, "", true, false).0, "还没有固定内容");
    assert_eq!(empty_in(zh, "", false, true).0, "没有此类型的内容");
    let (asked, hint) = empty_in(zh, "丢失", false, false);
    assert_eq!(asked, "没有与“丢失”匹配的内容");
    assert_eq!(hint, "尝试缩短关键词");
    assert_eq!(
        empty_in(zh, "丢失", false, true).1,
        "尝试缩短关键词，或移除筛选条件"
    );
    assert_eq!(
        empty_in(zh, "!!", false, false).1,
        "搜索按文字匹配，无法仅搜索标点符号"
    );
}

#[test]
fn large_counts_read_in_chinese_units() {
    let zh = zh();
    assert_eq!(compact_in(zh, 999), "999");
    assert_eq!(compact_in(zh, 10_000), "1万");
    assert_eq!(compact_in(zh, 15_000), "1.5万");
    assert_eq!(compact_in(zh, 99_999_999), "9999.9万");
    assert_eq!(compact_in(zh, 1_500), "1500");
    assert_eq!(compact_in(zh, 123_456), "12.3万");
    assert_eq!(compact_in(zh, 100_000_000), "1亿");
    assert_eq!(compact_in(zh, 250_000_000), "2.5亿");
    assert_eq!(compact_in(en(), 15_000), "15k");
}

#[test]
fn the_lines_left_out_are_counted_in_chinese() {
    let mut long = row(Some(Kind::Text));
    long.preview = "一\n二\n三".into();
    assert_eq!(more_than_shown(zh(), &long), "另有 2 行");
    assert_eq!(more_than_shown(en(), &long), "+2 more lines");
}

#[test]
fn a_chinese_tag_filters_by_its_kind() {
    for (word, kind) in [
        ("图片", Kind::Image),
        ("图像", Kind::Image),
        ("文件夹", Kind::Folder),
        ("文件", Kind::File),
        ("文本", Kind::Text),
        ("文字", Kind::Text),
        ("代码", Kind::Code),
        ("链接", Kind::Link),
        ("网址", Kind::Link),
        ("电子邮件", Kind::Email),
        ("邮箱", Kind::Email),
        ("邮件", Kind::Email),
        ("电话", Kind::Phone),
        ("电话号码", Kind::Phone),
        ("颜色", Kind::Color),
        ("音频", Kind::Audio),
        ("视频", Kind::Video),
        ("令牌", Kind::Token),
    ] {
        assert_eq!(kind_from_word(word), Some(kind), "{word}");
    }
    assert_eq!(
        harvest("#图片 报告 "),
        (vec!["image".to_owned()], "报告 ".to_owned())
    );
}

#[test]
fn every_form_has_a_chinese_name_of_its_own() {
    for form in Form::ALL {
        let (_, en, zh, _) = four(form_text(form));
        assert_ne!(zh, en, "{form:?}");
    }
    assert_eq!(four(kind_text(Some(Kind::Image))).2, "图片");
    assert_eq!(four(kind_text(None)).2, "文本");
}

#[test]
fn the_counts_and_the_empty_states_speak_traditional_chinese() {
    let zh = zh_hant();
    assert_eq!(count_in(zh, 0), "沒有紀錄");
    assert_eq!(count_in(zh, 1), "1 條紀錄");
    assert_eq!(count_in(zh, 42), "42 條紀錄");
    assert_eq!(empty_in(zh, "", false, false).0, "這裡還沒有內容");
    assert_eq!(empty_in(zh, "", true, false).0, "還沒有固定內容");
    assert_eq!(empty_in(zh, "", false, true).0, "沒有此類型的內容");
    let (asked, hint) = empty_in(zh, "丟失", false, false);
    assert_eq!(asked, "沒有與「丟失」匹配的內容");
    assert_eq!(hint, "嘗試縮短關鍵字");
    assert_eq!(
        empty_in(zh, "丟失", false, true).1,
        "嘗試縮短關鍵字，或移除篩選條件"
    );
    assert_eq!(
        empty_in(zh, "!!", false, false).1,
        "搜尋按文字匹配，無法僅搜尋標點符號"
    );
}

#[test]
fn large_counts_read_in_traditional_chinese_units() {
    let zh = zh_hant();
    assert_eq!(compact_in(zh, 999), "999");
    assert_eq!(compact_in(zh, 123_456), "12.3萬");
    assert_eq!(compact_in(zh, 10_000), "1萬");
    assert_eq!(compact_in(zh, 15_000), "1.5萬");
    assert_eq!(compact_in(zh, 99_999_999), "9999.9萬");
    assert_eq!(compact_in(zh, 100_000_000), "1億");
    assert_eq!(compact_in(zh, 250_000_000), "2.5億");
    assert_eq!(compact_in(en(), 15_000), "15k");
}

#[test]
fn traditional_chinese_tags_and_form_names_match_the_panel() {
    for (word, kind) in [
        ("圖片", Kind::Image),
        ("圖像", Kind::Image),
        ("資料夾", Kind::Folder),
        ("檔案", Kind::File),
        ("文字", Kind::Text),
        ("程式碼", Kind::Code),
        ("連結", Kind::Link),
        ("網址", Kind::Link),
        ("電子郵件", Kind::Email),
        ("郵箱", Kind::Email),
        ("郵件", Kind::Email),
        ("電話", Kind::Phone),
        ("電話號碼", Kind::Phone),
        ("顏色", Kind::Color),
        ("音訊", Kind::Audio),
        ("影片", Kind::Video),
        ("令牌", Kind::Token),
    ] {
        assert_eq!(kind_from_word(word), Some(kind), "{word}");
    }
    assert_eq!(
        harvest("#圖片 報告 "),
        (vec!["image".to_owned()], "報告 ".to_owned())
    );
    assert_eq!(sweeten("#資料夾 "), "k:folder ");
    for form in Form::ALL {
        let (_, en, _, zh_hant) = four(form_text(form));
        assert!(!zh_hant.is_empty());
        assert_ne!(zh_hant, en, "{form:?}");
    }
    assert_eq!(four(kind_text(Some(Kind::Image))).3, "圖片");
    let mut long = row(Some(Kind::Text));
    long.preview = "一\n二\n三".into();
    assert_eq!(more_than_shown(zh_hant(), &long), "另有 2 行");
}

#[test]
fn a_hash_word_is_understood_by_name_plural_or_start() {
    for typed in ["#Enlaces", "#enlaces", "#enl", "#enlace", "#links", "#link"] {
        assert_eq!(sweeten(typed), "k:link", "{typed}");
    }
    assert_eq!(sweeten("#imágenes"), "k:image");
    assert_eq!(sweeten("#图像"), "k:image");
    assert_eq!(sweeten("#图片 x"), "k:image x");
    assert_eq!(sweeten("-#enl"), "-k:link");
    assert_eq!(kind_from_word("enl"), Some(Kind::Link));
    assert_eq!(kind_from_word("loquesea"), None);
}

#[test]
fn a_hash_that_is_not_a_kind_is_left_for_the_store_or_dropped() {
    for kept in ["#red", "#re", "#3", "#270", "#ff8800", "#fff", "#FF8800"] {
        assert_eq!(sweeten(kept), kept, "{kept}");
    }
    assert_eq!(sweeten("#c"), "", "ambiguous is dropped");
    assert_eq!(sweeten("#t jira"), "jira");
    assert_eq!(sweeten("-#loquesea jira"), "jira");
    assert_eq!(
        sweeten("#p"),
        "#p",
        "on the way to #purple a color wins over the phone kind"
    );
    assert_eq!(sweeten("#ph"), "k:phone");
}

#[test]
fn a_finished_hash_word_is_harvested_as_a_chip() {
    assert_eq!(
        harvest("#enlaces "),
        (vec!["link".to_owned()], String::new())
    );
    assert_eq!(
        harvest("#imágenes playa"),
        (vec!["image".to_owned()], "playa".to_owned())
    );
    assert_eq!(
        harvest("#enlace"),
        (Vec::new(), "#enlace".to_owned()),
        "while it is still being typed it stays in the box"
    );
    assert_eq!(
        harvest("#loquesea "),
        (Vec::new(), "#loquesea ".to_owned()),
        "an unknown word is no chip; sweeten drops it later"
    );
}

#[test]
fn a_hash_being_typed_suggests_the_kind_it_starts() {
    let hint = kind_hint_in(Language::for_locale("es"), "#en", &[]);
    assert!(hint.ready);
    assert!(hint.said.contains("Enlace"), "{}", hint.said);
    let english = kind_hint_in(Language::EN, "jira #enl", &[]);
    assert!(english.ready);
    assert!(english.said.contains("Link"), "{}", english.said);
    assert_eq!(
        kind_hint_in(Language::EN, "#enlace ", &[]),
        KindHint::default()
    );
    assert_eq!(kind_hint_in(Language::EN, "jira", &[]), KindHint::default());
    assert_eq!(kind_hint_in(Language::EN, "#c", &[]), KindHint::default());
}

#[test]
fn an_unknown_hash_word_says_so_without_offering_anything() {
    let hint = kind_hint_in(Language::for_locale("es"), "#loquesea jira", &[]);
    assert!(!hint.ready);
    assert!(hint.said.contains("loquesea"), "{}", hint.said);
    assert_eq!(
        hint.said,
        Language::for_locale("es").fill(panel::KIND_UNKNOWN, &[("name", &"loquesea")])
    );
    assert!(!kind_hint_in(Language::EN, "-#loquesea", &[]).ready);
    assert!(
        !kind_hint_in(Language::EN, "-#loquesea", &[])
            .said
            .is_empty()
    );
}

fn files_row(kind: Kind, files: Option<i64>) -> Listed {
    Listed {
        files,
        ..row(Some(kind))
    }
}

fn aside_with(row: &Listed, meta: Option<&MetaOfOne>) -> String {
    let shape = crate::shape::Said {
        root: String::new(),
        counted: String::new(),
        keys: String::new(),
        pairs: String::new(),
    };
    let token = crate::token::Said::default();
    let knows = Knows {
        shape: &shape,
        token: &token,
        folder: None,
        papers: None,
        clock: "",
        measures: "800 × 600",
    };
    aside_of(row, &knows, meta)
}

#[test]
fn a_clip_with_one_file_or_none_counted_says_nothing_about_files() {
    for files in [None, Some(0), Some(1)] {
        let row = files_row(Kind::File, files);
        assert_eq!(files_in(&row), None);
        assert_eq!(files_badge_of(&row), "");
        assert_eq!(files_said_of(en(), &row), "");
    }
}

#[test]
fn a_clip_with_three_files_says_how_many_and_badges_the_rest() {
    let row = files_row(Kind::File, Some(3));
    assert_eq!(files_in(&row), Some(3));
    assert_eq!(files_badge_of(&row), "+2");
    assert_eq!(files_said_of(en(), &row), "3 files");
}

#[test]
fn the_aside_of_a_clip_with_files_is_its_count_over_its_own_kind() {
    let plain = files_row(Kind::Image, None);
    assert_eq!(aside_with(&plain, None), "800 × 600");
    assert_eq!(
        aside_with(&files_row(Kind::Image, Some(1)), None),
        "800 × 600"
    );

    for kind in [Kind::Image, Kind::Folder, Kind::File] {
        let row = files_row(kind, Some(3));
        assert_eq!(
            aside_with(&row, None),
            files_said_of(crate::say::current(), &row)
        );
    }
}

#[test]
fn a_card_of_many_files_shows_the_count_instead_of_the_measures_of_one() {
    let meta = [
        (crate::media::WIDTH.to_owned(), "800".to_owned()),
        (crate::media::HEIGHT.to_owned(), "600".to_owned()),
    ]
    .into_iter()
    .collect::<MetaOfOne>();
    for kind in [Kind::Image, Kind::File, Kind::Folder] {
        let row = files_row(kind, Some(3));
        let said = files_said_of(crate::say::current(), &row);
        let card = card_of(&row, 1_000_000, Some(&meta), 2);
        assert_eq!(card.files_badge.as_str(), "+2");
        assert_eq!(card.files_said.as_str(), said);
        assert_eq!(card.media_measures.as_str(), said);
        assert_eq!(card.media_clock.as_str(), "");
        assert_eq!(card.folder_said.as_str(), said);
        assert!(!card.under.contains("800"), "{}", card.under);
    }

    let single = card_of(&files_row(Kind::Image, Some(1)), 1_000_000, Some(&meta), 2);
    assert_eq!(single.files_badge.as_str(), "");
    assert_eq!(single.files_said.as_str(), "");
    assert!(single.media_measures.contains("800"));
}

#[test]
fn an_image_file_keeps_its_name_beside_its_size_under_the_open_picture() {
    let meta = [
        (crate::media::WIDTH.to_owned(), "360".to_owned()),
        (crate::media::HEIGHT.to_owned(), "480".to_owned()),
    ]
    .into_iter()
    .collect::<super::MetaOfOne>();
    let under = |row: &Listed, meta: Option<&MetaOfOne>| {
        let card = card_of(row, 1_000_000, meta, 2);
        [card.under_picture.to_string(), card.under_size.to_string()]
    };
    let named = |row: Listed| Listed {
        preview: "photo.jpg".into(),
        ..row
    };
    let file = named(files_row(Kind::Image, Some(1)));
    assert_eq!(under(&file, Some(&meta)), ["photo.jpg", "360×480"]);
    assert_eq!(under(&file, None), ["photo.jpg", ""], "nobody measured it");
    let pixels = named(files_row(Kind::Image, None));
    assert_eq!(under(&pixels, Some(&meta)), ["360×480", ""]);
    let video = named(files_row(Kind::Video, Some(1)));
    assert_eq!(under(&video, Some(&meta)), ["360×480", ""]);
    let group = named(files_row(Kind::Image, Some(3)));
    assert_eq!(under(&group, Some(&meta)), ["photo.jpg", ""]);
}

#[test]
fn a_card_of_eight_images_offers_to_show_them_all() {
    let card = card_of(&files_row(Kind::Image, Some(8)), 1_000_000, None, 2);
    assert_eq!(
        card.files_show.as_str(),
        crate::spread::show_said(crate::say::current(), 8)
    );
    assert!(!card.files_show.is_empty());
    assert_eq!(card.files_count, 8);
}

#[test]
fn a_card_of_a_single_file_has_nothing_to_unfold() {
    for files in [None, Some(0), Some(1)] {
        let card = card_of(&files_row(Kind::Image, files), 1_000_000, None, 2);
        assert_eq!(card.files_show.as_str(), "");
        assert_eq!(card.files_count, 0);
    }
}

#[test]
fn the_open_height_of_a_group_of_files_is_its_grid_inside_the_open_card() {
    for count in [2_i64, 4, 5, 8, 13, 50] {
        let size = usize::try_from(count).expect("small");
        let row = files_row(Kind::Image, Some(count));
        assert_eq!(
            mixed_open_px(&row, false, 1_000_000, 300.0, 2),
            crate::face::open_px(crate::spread::grid_px(size)),
            "{count}"
        );
    }
}

#[test]
fn a_lost_group_of_files_opens_with_the_lost_note() {
    let row = Listed {
        broken_since: Some(1),
        ..files_row(Kind::Image, Some(8))
    };
    assert_eq!(
        mixed_open_px(&row, false, 1_000_000, 300.0, 2),
        crate::face::open_lost_px(crate::spread::grid_px(8))
    );
}

fn marked(since: &str) -> MetaOfOne {
    MetaOfOne::from([(cp_store::PRIVATE.to_owned(), since.to_owned())])
}

#[test]
fn what_is_private_counts_down_what_is_left_of_its_span() {
    let hour = 60 * 60 * 1_000;
    let meta = marked("1000");
    let lasts = cp_store::PRIVATE_FOR;
    assert_eq!(
        private_left(Some(&meta), 1_000 + 2 * hour, lasts),
        Some(lasts - 2 * hour)
    );
    assert_eq!(private_left(Some(&meta), 1_000, lasts), Some(lasts));
    assert_eq!(
        private_left(Some(&meta), 1_000 + lasts + hour, lasts),
        Some(0),
        "never below nothing"
    );
    assert_eq!(
        private_left(Some(&meta), 1_000 + hour, 7 * 24 * hour),
        Some(7 * 24 * hour - hour),
        "a longer span counts from the same mark"
    );
}

#[test]
fn what_is_not_private_has_no_time_left() {
    let lasts = cp_store::PRIVATE_FOR;
    assert_eq!(private_left(None, 0, lasts), None);
    let other = MetaOfOne::from([("other".to_owned(), "1".to_owned())]);
    assert_eq!(private_left(Some(&other), 0, lasts), None);
}

#[test]
fn a_mark_that_cannot_be_read_counts_as_run_out() {
    assert_eq!(
        private_left(Some(&marked("junk")), 1_000_000_000, cp_store::PRIVATE_FOR),
        Some(0)
    );
}

#[test]
fn a_private_card_wears_its_time_left_instead_of_the_token_badge() {
    let hour = 60 * 60 * 1_000;
    let meta = marked("0");
    let badge = badge_of(None, Some(&meta), 2 * hour);
    assert!(badge.starts_with("PRIVADO · "), "{badge}");
    assert!(badge.len() > "PRIVADO · ".len(), "{badge}");
    let mut token = row(Some(Kind::Token));
    token.preview = EXPIRED.into();
    let claims = claims_in(&token);
    assert_ne!(badge_of(claims.as_ref(), Some(&meta), 0), "JWT");
    assert_eq!(badge_of(claims.as_ref(), None, 0), "JWT");
}

#[test]
fn a_card_that_is_not_private_has_no_private_badge_whatever_the_span() {
    for span in [
        cp_config::PrivateFor::UntilClosed,
        cp_config::PrivateFor::TwelveHours,
        cp_config::PrivateFor::SevenDays,
        cp_config::PrivateFor::LikeHistory,
    ] {
        assert_eq!(private_badge(None, 0, span), None);
        let other = MetaOfOne::from([("other".to_owned(), "1".to_owned())]);
        assert_eq!(private_badge(Some(&other), 0, span), None);
    }
}

#[test]
fn until_closed_says_so_only_when_the_card_is_tied_to_a_window() {
    let language = crate::say::current();
    let mut meta = marked("0");
    let span = cp_config::PrivateFor::UntilClosed;
    let untied = private_badge(Some(&meta), 0, span).expect("private");
    assert_ne!(untied, language.say(panel::PRIVATE_UNTIL_CLOSED));
    assert!(
        untied.starts_with(language.say(panel::PRIVATE_MARK)),
        "{untied}"
    );
    meta.insert(cp_store::PRIVATE_WINDOW.to_owned(), "1:2:3".to_owned());
    assert_eq!(
        private_badge(Some(&meta), 0, span).as_deref(),
        Some(language.say(panel::PRIVATE_UNTIL_CLOSED))
    );
}

#[test]
fn like_history_wears_a_plain_private_mark_with_no_time() {
    let language = crate::say::current();
    let meta = marked("0");
    assert_eq!(
        private_badge(
            Some(&meta),
            1_000_000_000_000,
            cp_config::PrivateFor::LikeHistory
        )
        .as_deref(),
        Some(language.say(panel::PRIVATE_MARK))
    );
}

#[test]
fn twelve_hours_and_seven_days_count_down_from_their_own_length() {
    let hour = 60 * 60 * 1_000;
    let meta = marked("0");
    let twelve =
        private_badge(Some(&meta), hour, cp_config::PrivateFor::TwelveHours).expect("private");
    let week = private_badge(Some(&meta), hour, cp_config::PrivateFor::SevenDays).expect("private");
    assert_ne!(twelve, week);
}

fn hit_in(found_in: FoundIn, name: &str) -> Option<Snippet> {
    Some(Snippet {
        found_in,
        excerpt: excerpt_of(&[(name, true)]),
    })
}

fn command_row(found_in: Option<FoundIn>) -> Listed {
    let mut one = row(Some(Kind::Text));
    one.preview = "cargo build\n  --release\n  --locked".into();
    one.label = Some("build".into());
    one.snippet = found_in.and_then(|place| hit_in(place, "build"));
    one
}

#[test]
fn a_hit_in_the_label_shows_the_content_and_not_the_name_again() {
    let hit = command_row(Some(FoundIn::Label));
    let plain = command_row(None);
    assert!(!was_found(&hit));
    let card = card_of(&hit, 2_000_000, None, 2);
    assert!(!card.found);
    assert!(card.lead.is_empty() && card.hit.is_empty() && card.tail.is_empty());
    assert_ne!(card.face.as_str(), "found");
    assert_ne!(card.face.as_str(), "found-thumb");
    assert_eq!(body_of(&hit), hit.preview);
    assert_eq!(card.squeezed.as_str(), "cargo build --release --locked");
    assert_eq!(
        card.face.as_str(),
        card_of(&plain, 2_000_000, None, 2).face.as_str()
    );
}

#[test]
fn a_hit_in_the_app_shows_the_content_and_not_the_name_again() {
    let hit = command_row(Some(FoundIn::App));
    assert!(!was_found(&hit));
    let card = card_of(&hit, 2_000_000, None, 2);
    assert!(!card.found);
    assert!(card.lead.is_empty() && card.hit.is_empty() && card.tail.is_empty());
    assert_ne!(card.face.as_str(), "found");
    assert_eq!(body_of(&hit), hit.preview);
    assert_eq!(card.squeezed.as_str(), "cargo build --release --locked");
}

#[test]
fn a_hit_in_the_text_still_shows_the_excerpt_with_its_hit() {
    let mut hit = command_row(None);
    hit.snippet = Some(Snippet {
        found_in: FoundIn::Text,
        excerpt: excerpt_of(&[("cargo ", false), ("build", true), (" --release", false)]),
    });
    assert!(was_found(&hit));
    let card = card_of(&hit, 2_000_000, None, 2);
    assert!(card.found);
    assert_eq!(card.face.as_str(), "found");
    assert_eq!(card.lead.as_str(), "cargo ");
    assert_eq!(card.hit.as_str(), "build");
    assert_eq!(card.tail.as_str(), " --release");
    assert_eq!(body_of(&hit), "cargo build --release");
}

#[test]
fn a_hit_in_the_text_read_from_a_picture_keeps_the_found_thumb_face() {
    let mut picture = row(Some(Kind::Image));
    picture.preview = String::new();
    picture.snippet = hit_in(FoundIn::Ocr, "factura");
    assert!(was_found(&picture));
    assert_eq!(
        card_of(&picture, 2_000_000, None, 2).face.as_str(),
        "found-thumb"
    );
}

#[test]
fn a_label_or_app_hit_keeps_the_height_of_the_row_without_a_snippet() {
    let plain = command_row(None);
    for place in [FoundIn::Label, FoundIn::App] {
        let hit = command_row(Some(place));
        for thumb in [false, true] {
            assert_eq!(
                face_for(&hit, thumb, 2).shut_px(),
                face_for(&plain, thumb, 2).shut_px()
            );
        }
        assert_eq!(was_found(&hit), was_found(&plain));
    }
}

#[test]
fn a_label_hit_on_a_row_with_nothing_to_see_says_nothing_like_a_row_without_snippet() {
    let mut plain = row(Some(Kind::Text));
    plain.preview = " \n\t ".into();
    let mut hit = plain.clone();
    hit.snippet = hit_in(FoundIn::Label, "build");
    assert!(says_nothing(&plain));
    assert!(says_nothing(&hit));
    assert_eq!(body_of(&hit), body_of(&plain));
    assert!(card_of(&hit, 1_000_000, None, 2).blank);
}

fn aside_of_card(row: &Listed, meta: Option<&MetaOfOne>) -> String {
    card_of(row, 1_000_000, meta, 2).aside_said.to_string()
}

#[test]
fn the_aside_of_a_json_card_counts_what_it_holds() {
    let mut json = row(Some(Kind::Json));
    json.preview = r#"{"a": 1, "b": {"c": 2}}"#.into();
    let counted = crate::shape::said_of(&json.preview, crate::say::current())
        .expect("a shape")
        .counted;
    assert!(!counted.is_empty());
    assert!(aside_of_card(&json, None).starts_with(&counted));
}

#[test]
fn the_aside_of_a_token_card_says_who_it_is_for_and_how_long_it_lives() {
    let mut token = row(Some(Kind::Token));
    token.preview = TOKEN.into();
    let said = crate::token::said_of(TOKEN, 1_000_000, crate::say::current()).expect("claims");
    let expected = crate::face::aside_said(&[&said.who, &said.life]);
    assert!(!expected.is_empty());
    assert!(aside_of_card(&token, None).starts_with(&expected));
}

#[test]
fn the_aside_of_a_folder_card_counts_its_entries() {
    let mut folder = row(Some(Kind::Folder));
    folder.preview = r"D:\Mario\Downloads".into();
    let meta: MetaOfOne = [(crate::folder::ENTRIES.to_owned(), "12".to_owned())].into();
    let counted = crate::folder::said_in(Some(&meta), crate::say::current());
    assert!(!counted.is_empty());
    assert!(aside_of_card(&folder, Some(&meta)).starts_with(&counted));
}

#[test]
fn the_aside_of_a_long_text_says_how_many_lines_it_has() {
    for kind in [None, Some(Kind::Text), Some(Kind::Code)] {
        let mut text = row(kind);
        text.preview = (1..=30)
            .map(|at| format!("line {at}"))
            .collect::<Vec<_>>()
            .join("\n");
        let shown = face_for(&text, false, 2).lines();
        let said = crate::face::lines_said(30, shown, crate::say::current());
        assert!(!said.is_empty(), "{kind:?}");
        assert!(aside_of_card(&text, None).ends_with(&said), "{kind:?}");
    }
}

#[test]
fn the_aside_of_a_group_of_files_counts_them_before_anything_else() {
    let mut picture = row(Some(Kind::Image));
    picture.files = Some(3);
    let counted = files_said_of(crate::say::current(), &picture);
    assert!(!counted.is_empty());
    assert!(aside_of_card(&picture, None).starts_with(&counted));
    let mut single = row(Some(Kind::Image));
    single.files = None;
    assert!(aside_of_card(&single, None).starts_with("Mail"));
}

#[test]
fn only_a_link_card_carries_its_domain() {
    let mut link = row(Some(Kind::Link));
    link.preview = "https://example.com/some/path".into();
    assert_eq!(
        card_of(&link, 1_000_000, None, 2).link_domain.as_str(),
        "example.com"
    );
    let mut text = row(Some(Kind::Text));
    text.preview = "https://example.com/some/path".into();
    assert_eq!(card_of(&text, 1_000_000, None, 2).link_domain.as_str(), "");
}

#[test]
fn only_a_file_card_carries_its_format() {
    let mut file = row(Some(Kind::File));
    file.preview = r"D:\Mario\Downloads\one.yml".into();
    assert_eq!(
        card_of(&file, 1_000_000, None, 2).papers_format.as_str(),
        "YML"
    );
    let mut text = row(Some(Kind::Text));
    text.preview = r"D:\Mario\Downloads\one.yml".into();
    assert_eq!(
        card_of(&text, 1_000_000, None, 2).papers_format.as_str(),
        ""
    );
}

#[test]
fn a_text_that_is_not_a_token_opens_to_as_many_lines_as_it_has() {
    let text = row(Some(Kind::Text));
    assert_eq!(
        super::open_lines_of(&text, "one\ntwo\nthree\nfour\nfive", 1_000_000),
        5
    );
}

#[test]
fn a_private_mark_whose_time_cannot_be_read_has_no_time_left() {
    let meta: MetaOfOne = [(cp_store::PRIVATE.to_owned(), "never".to_owned())].into();
    assert_eq!(private_left(Some(&meta), 0, 60_000), Some(0));
}

#[test]
fn every_form_is_named_in_the_tongue_in_use() {
    for form in Form::ALL {
        assert_eq!(label_of_form(form), crate::say::say(form_text(form)));
    }
}

#[test]
fn only_colours_have_a_shorthand() {
    assert_eq!(shorthand_of(Form::ColorHex), Some("hex"));
    assert_eq!(shorthand_of(Form::ColorRgb), Some("rgb"));
    assert_eq!(shorthand_of(Form::ColorHsl), Some("hsl"));
    assert_eq!(
        shorthand_of(Form::ColorName),
        Some(crate::say::say(forms::SHORTHAND_NAME))
    );
    for form in Form::ALL {
        let colour = matches!(
            form,
            Form::ColorHex | Form::ColorRgb | Form::ColorHsl | Form::ColorName
        );
        assert_eq!(shorthand_of(form).is_some(), colour, "{form:?}");
    }
}

#[test]
fn pasting_as_it_is_says_what_each_kind_is() {
    let say = crate::say::say;
    assert_eq!(as_is_label(Some(Kind::Token)), say(kinds::AS_IS_TOKEN));
    assert_eq!(as_is_label(Some(Kind::File)), say(kinds::AS_IS_FILE));
    assert_eq!(as_is_label(Some(Kind::Folder)), say(kinds::AS_IS_FILE));
    assert_eq!(as_is_label(Some(Kind::Image)), say(kinds::AS_IS_IMAGE));
    assert_eq!(as_is_label(Some(Kind::Link)), say(kinds::AS_IS_LINK));
    assert_eq!(as_is_label(Some(Kind::Text)), say(kinds::AS_IS_OTHER));
    assert_eq!(as_is_label(None), say(kinds::AS_IS_OTHER));
}

#[test]
fn the_kind_hint_speaks_the_tongue_in_use() {
    let hint = kind_hint("#nosuchkind", &[]);
    assert_ne!(hint, KindHint::default());
    assert_eq!(
        hint,
        kind_hint_in(crate::say::current(), "#nosuchkind", &[])
    );
}

#[test]
fn the_second_line_of_a_json_card_says_its_root_and_what_it_counts() {
    let mut json = row(Some(Kind::Json));
    json.preview = r#"{"a": 1, "b": {"c": 2}}"#.into();
    let shape = crate::shape::said_of(&json.preview, crate::say::current()).expect("a shape");
    let said = card_of(&json, 1_000_000, None, 2).under.to_string();
    assert!(!shape.root.is_empty());
    assert!(said.starts_with(&shape.root), "«{said}»");
    assert!(said.contains(&shape.counted), "«{said}»");
}

#[test]
fn a_json_card_whose_keys_do_not_fit_one_line_takes_two() {
    let mut json = row(Some(Kind::Json));
    json.preview = (1..=12)
        .map(|at| format!("\"a_rather_long_key_number_{at}\": {at}"))
        .collect::<Vec<_>>()
        .join(", ");
    json.preview = format!("{{{}}}", json.preview);
    assert_eq!(face_for(&json, false, 2), crate::face::Face::Keys(2));
}

fn known(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn a_finished_known_tag_is_harvested_as_a_chip() {
    let tags = known(&["search_cmds", "Work"]);
    assert_eq!(
        harvest_in("#search_cmds ", &tags),
        (vec!["#search_cmds".to_owned()], String::new())
    );
    assert_eq!(
        harvest_in("#work jira", &tags),
        (vec!["#Work".to_owned()], "jira".to_owned())
    );
    assert_eq!(
        harvest_in("#imagen #WORK playa", &tags),
        (
            vec!["image".to_owned(), "#Work".to_owned()],
            "playa".to_owned()
        )
    );
}

#[test]
fn a_known_tag_still_being_typed_stays_in_the_box() {
    let tags = known(&["search_cmds", "Work"]);
    assert_eq!(
        harvest_in("#search_cmds", &tags),
        (Vec::new(), "#search_cmds".to_owned())
    );
    assert_eq!(
        harvest_in("jira #work", &tags),
        (Vec::new(), "jira #work".to_owned())
    );
}

#[test]
fn an_unknown_hash_word_behaves_as_before_with_tags_around() {
    let tags = known(&["search_cmds", "Work"]);
    assert_eq!(
        harvest_in("#nope ", &tags),
        (Vec::new(), "#nope ".to_owned())
    );
    assert_eq!(sweeten_in("#nope jira", &tags), "jira");
    assert_eq!(harvest_in("#enlaces ", &tags), harvest("#enlaces "));
    assert_eq!(sweeten_in("#imagen playa", &tags), sweeten("#imagen playa"));
}

#[test]
fn a_known_tag_is_sweetened_into_its_operator_with_its_spelling() {
    let tags = known(&["search_cmds", "Work"]);
    assert_eq!(sweeten_in("#work jira", &tags), "tag:Work jira");
    assert_eq!(sweeten_in("-#WORK jira", &tags), "jira");
    assert_eq!(
        sweeten_in("#search_cmds #imagen", &tags),
        "tag:search_cmds k:image"
    );
    assert_eq!(sweeten_in("jira #work ", &tags), "jira tag:Work ");
}

#[test]
fn kinds_and_colours_win_over_a_known_tag_with_the_same_word() {
    let tags = known(&["red", "link"]);
    assert_eq!(sweeten_in("#red", &tags), "#red");
    assert_eq!(sweeten_in("#link", &tags), "k:link");
    assert_eq!(
        harvest_in("#link ", &tags),
        (vec!["link".to_owned()], String::new())
    );
    assert_eq!(harvest_in("#red ", &tags), (Vec::new(), "#red ".to_owned()));
}

#[test]
fn a_known_tag_being_typed_is_a_ready_hint_that_names_it() {
    let tags = known(&["search_cmds", "Work"]);
    let hint = kind_hint_in(Language::EN, "jira #work", &tags);
    assert!(hint.ready);
    assert!(hint.said.contains("#Work"), "{}", hint.said);
    assert_eq!(
        kind_hint_in(Language::EN, "#work ", &tags),
        KindHint::default()
    );
    let unknown = kind_hint_in(Language::EN, "#nope", &tags);
    assert!(!unknown.ready);
    assert!(unknown.said.contains("nope"), "{}", unknown.said);
}

#[test]
fn a_tag_that_would_be_a_kind_or_a_colour_is_refused() {
    for said in ["red", "link", "enlace", "", "#", " - ", "#RED", "image"] {
        assert!(tag_refused(said), "{said:?}");
    }
    for said in ["search_cmds", "cafe", "2024", "#Work", "my notes"] {
        assert!(!tag_refused(said), "{said:?}");
    }
}

#[test]
fn a_tag_chip_is_its_hash_and_reads_back_as_the_tag() {
    assert_eq!(tag_chip("Work"), "#Work");
    assert_eq!(chip_tag("#Work"), Some("Work"));
    assert_eq!(chip_tag("link"), None);
}

fn counted(tag: &str, count: i64) -> cp_store::TagCount {
    cp_store::TagCount {
        tag: tag.into(),
        count,
    }
}

#[test]
fn the_tag_chips_come_after_the_kinds_without_the_empty_ones() {
    let facets = [
        Facet {
            kind: Kind::Text,
            count: 3,
        },
        Facet {
            kind: Kind::File,
            count: 2,
        },
    ];
    let tags = [counted("Work", 5), counted("old", 0), counted("cmds", 1200)];
    let chips = chips_with_tags(&facets, &tags, &[], &Default::default());
    let keys: Vec<&str> = chips.iter().map(|one| one.key.as_str()).collect();
    assert_eq!(keys, ["text", "file", "#Work", "#cmds"]);
    assert_eq!(chips[2].label.as_str(), "#Work");
    assert_eq!(chips[2].count.as_str(), "5");
    assert_eq!(chips[3].count.as_str(), compact(1200));
    assert!(chips.iter().all(|one| !one.selected));
    assert!(chips[2..].iter().all(|one| !one.has_ways));
}

#[test]
fn a_tag_chip_is_marked_by_its_folded_key() {
    let tags = [counted("Work", 5), counted("cmds", 2)];
    let chosen = ["text".to_owned(), "#WORK".to_owned()];
    let chips = chips_with_tags(&[], &tags, &chosen, &Default::default());
    assert!(chips[0].selected);
    assert!(!chips[1].selected);
    assert!(chips_with_tags(&[], &[], &[], &Default::default()).is_empty());
}

#[test]
fn the_tags_of_an_item_are_said_in_order_with_their_hash() {
    let meta = MetaOfOne::from([
        ("tag:zeta".to_owned(), "Zeta".to_owned()),
        ("tag:alpha".to_owned(), "alpha".to_owned()),
        ("duration".to_owned(), "12".to_owned()),
    ]);
    assert_eq!(tags_said(Some(&meta)), "#alpha #Zeta");
    assert_eq!(tags_said(Some(&MetaOfOne::new())), "");
    assert_eq!(tags_said(None), "");
}

#[test]
fn the_card_shows_the_tags_of_its_item() {
    let meta = MetaOfOne::from([("tag:work".to_owned(), "Work".to_owned())]);
    let card = card_of(&row(Some(Kind::Text)), 1_000_000, Some(&meta), 2);
    assert_eq!(card.tags.as_str(), "#Work");
    let bare = card_of(&row(Some(Kind::Text)), 1_000_000, None, 2);
    assert_eq!(bare.tags.as_str(), "");
}

#[test]
fn a_hash_that_starts_only_one_tag_reaches_it() {
    let known = vec![
        "Work".to_owned(),
        "search_cmds".to_owned(),
        "seattle".to_owned(),
    ];
    assert_eq!(sweeten_in("#wo", &known), "tag:Work");
    assert_eq!(sweeten_in("#se", &known), "", "two tags start the same way");
    assert_eq!(
        kind_hint_in(Language::EN, "#se", &known),
        KindHint::default(),
        "two tags that start alike are no unknown word"
    );
    assert_eq!(
        sweeten_in("-#work jira", &known),
        "jira",
        "a tag is never left out"
    );
    assert_eq!(sweeten_in("#sea", &known), "", "still two");
    assert_eq!(sweeten_in("#searc jira", &known), "tag:search_cmds jira");
    let hint = kind_hint_in(Language::EN, "#wo", &known);
    assert!(hint.ready);
    assert!(hint.said.contains("#Work"), "{}", hint.said);
}

fn facet(kind: Kind, count: i64) -> Facet {
    Facet { kind, count }
}

fn tag_count(tag: &str, count: i64) -> cp_store::TagCount {
    cp_store::TagCount {
        tag: tag.to_owned(),
        count,
    }
}

#[test]
fn hidden_chips_leave_the_strip_and_by_hand_follows_the_order_kept() {
    let facets = [
        facet(Kind::Text, 9),
        facet(Kind::Link, 4),
        facet(Kind::Image, 2),
    ];
    let tags = [
        tag_count("Work", 5),
        tag_count("cmds", 3),
        tag_count("home", 1),
    ];
    let chips = crate::kept::Chips {
        by_hand: true,
        order: vec![
            "image".into(),
            "#home".into(),
            "text".into(),
            "#WORK".into(),
        ],
        hidden: vec!["link".into(), "#Cmds".into()],
        own: Vec::new(),
    };
    let made = chips_with_tags(&facets, &tags, &[], &chips);
    let keys: Vec<String> = made.iter().map(|chip| chip.key.to_string()).collect();
    assert_eq!(keys, vec!["image", "text", "#home", "#Work"]);
    let firsts: Vec<bool> = made.iter().map(|chip| chip.first_own).collect();
    assert_eq!(firsts, vec![false, false, true, false]);
}

#[test]
fn by_use_keeps_the_counts_and_what_is_not_in_the_order_goes_last() {
    let facets = [facet(Kind::Text, 9), facet(Kind::Link, 4)];
    let tags = [tag_count("Work", 5), tag_count("cmds", 3)];
    let by_use = crate::kept::Chips {
        by_hand: false,
        order: vec!["link".into(), "#cmds".into()],
        hidden: Vec::new(),
        own: Vec::new(),
    };
    let keys = |chips: &crate::kept::Chips| -> Vec<String> {
        chips_with_tags(&facets, &tags, &[], chips)
            .iter()
            .map(|chip| chip.key.to_string())
            .collect()
    };
    assert_eq!(keys(&by_use), vec!["text", "link", "#Work", "#cmds"]);
    let by_hand = crate::kept::Chips {
        by_hand: true,
        ..by_use
    };
    assert_eq!(keys(&by_hand), vec!["link", "text", "#cmds", "#Work"]);
}

#[test]
fn tags_alone_have_no_divider_before_them() {
    let made = chips_with_tags(&[], &[tag_count("Work", 1)], &[], &Default::default());
    assert!(made.iter().all(|chip| !chip.first_own && chip.own));
}

#[test]
fn a_chip_key_matches_a_tag_in_any_spelling_but_never_a_kind() {
    assert!(same_chip("#Work", "#work"));
    assert!(same_chip("text", "text"));
    assert!(!same_chip("#text", "text"));
    assert!(!same_chip("text", "link"));
}
