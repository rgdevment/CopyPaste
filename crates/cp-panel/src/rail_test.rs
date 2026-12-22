use super::*;

const VISIBLE: f32 = 446.0;
const TRACK: f32 = VISIBLE - SHORTEST;

fn mixed(rows: usize) -> Vec<f32> {
    let mut at = 0.0;
    let mut tops = vec![at];
    for row in 0..rows {
        at += match (row * 7 + row / 50) % 5 {
            0 => 47.0,
            1 => 72.0,
            2 => 103.0,
            3 if row > rows / 2 => 340.0,
            _ => 91.0,
        };
        tops.push(at);
    }
    tops
}

fn end_of(tops: &[f32]) -> f32 {
    tops[tops.len() - 1] - VISIBLE
}

#[test]
fn going_down_never_takes_the_knob_back_whatever_the_heights_and_the_pages() {
    let whole = mixed(512);
    let mut before = -1.0;
    let mut top = 0.0;
    while top <= end_of(&whole) {
        let seen = rank(&whole, top + VISIBLE) as usize;
        let loaded = ((seen + 40) / 120 + 1) * 120;
        let tops = &whole[..=loaded.min(512)];
        let now = standing(tops, 512, VISIBLE, top);
        assert!(now.share >= before, "{before} to {} at {top}", now.share);
        assert_eq!(now.knob, SHORTEST);
        before = now.share;
        top += 7.0;
    }
    assert!(before > 0.999, "it ended at {before}");
}

#[test]
fn it_stands_at_nothing_at_the_top_and_at_all_at_the_bottom() {
    for rows in [8, 30, 120, 512, 5_000] {
        let tops = mixed(rows);
        assert_eq!(standing(&tops, rows, VISIBLE, 0.0).share, 0.0);
        let last = standing(&tops, rows, VISIBLE, end_of(&tops)).share;
        assert!((last - 1.0).abs() < 1e-4, "{rows} rows end at {last}");
    }
}

#[test]
fn a_share_of_the_rail_leads_to_the_place_that_stands_at_that_share() {
    for rows in [30, 120, 512] {
        let tops = mixed(rows);
        for step in 0..=40 {
            let share = step as f32 / 40.0;
            let top = top_for(&tops, rows, VISIBLE, share);
            let back = standing(&tops, rows, VISIBLE, top).share;
            let off = (back - share).abs() * TRACK;
            assert!(off < 0.5, "{rows} rows, {share} leads to {back}");
        }
        assert_eq!(top_for(&tops, rows, VISIBLE, 0.0), 0.0);
        assert_eq!(top_for(&tops, rows, VISIBLE, 1.0), end_of(&tops));
    }
}

#[test]
fn a_share_past_what_is_loaded_leads_to_the_end_of_it() {
    let tops = mixed(120);
    assert_eq!(top_for(&tops, 5_000, VISIBLE, 0.9), end_of(&tops));
}

#[test]
fn a_list_that_fits_or_is_empty_has_no_knob() {
    for tops in [vec![], vec![0.0], vec![0.0, 90.0, 180.0]] {
        let rows = tops.len().saturating_sub(1);
        let now = standing(&tops, rows, VISIBLE, 0.0);
        assert_eq!(now, Standing::default());
        assert_eq!(top_for(&tops, rows, VISIBLE, 0.7), 0.0);
    }
}

#[test]
fn a_short_list_has_a_knob_as_long_as_what_shows_of_it() {
    let tops = vec![0.0, 446.0, 892.0];
    assert_eq!(standing(&tops, 2, VISIBLE, 0.0).knob, 223.0);
}

#[test]
fn even_rows_stand_where_their_distance_says() {
    assert_eq!(even_standing(4_460.0, VISIBLE, 0.0).share, 0.0);
    assert_eq!(even_standing(4_460.0, VISIBLE, 4_014.0).share, 1.0);
    assert_eq!(even_standing(4_460.0, VISIBLE, 2_007.0).share, 0.5);
    assert_eq!(even_standing(400.0, VISIBLE, 0.0), Standing::default());
}

#[test]
fn the_rows_wanted_reach_the_share_and_never_pass_the_count() {
    assert_eq!(rows_wanted(5_000, 0.0, 40), 40);
    assert_eq!(rows_wanted(5_000, 0.5, 40), 2_540);
    assert_eq!(rows_wanted(5_000, 1.0, 40), 5_000);
}
