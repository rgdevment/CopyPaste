use super::*;

#[test]
fn nothing_heard_is_no_wave_at_all() {
    assert!(shrunk(&[]).is_empty());
}

#[test]
fn a_wave_always_has_the_same_number_of_bars() {
    for how_many in [1usize, 2, 7, BARS, BARS + 1, 500, 3_000] {
        let peaks: Vec<f32> = (0..how_many).map(|at| (at % 10) as f32 / 10.0).collect();
        assert_eq!(shrunk(&peaks).len(), BARS, "{how_many} peaks");
    }
}

#[test]
fn the_loudest_moment_reaches_the_top_and_nothing_goes_over() {
    let peaks: Vec<f32> = (0..BARS).map(|at| at as f32 / BARS as f32).collect();
    let bars = shrunk(&peaks);
    assert_eq!(*bars.last().expect("a bar"), TALLEST);
    for bar in &bars {
        assert!(*bar <= TALLEST, "{bar} is taller than the tallest");
    }
}

#[test]
fn silence_draws_a_flat_line_instead_of_dividing_by_nothing() {
    let bars = shrunk(&[0.0, 0.0, 0.0, 0.0]);
    assert_eq!(bars.len(), BARS);
    assert!(
        bars.iter().all(|bar| *bar == 0),
        "silence is flat, not loud"
    );
}

#[test]
fn a_quiet_recording_is_lifted_so_its_shape_can_be_seen() {
    let bars = shrunk(&[0.01, 0.002, 0.01]);
    assert_eq!(
        *bars.iter().max().expect("a bar"),
        TALLEST,
        "scaled to its own loudest"
    );
}

#[test]
fn every_bar_comes_from_its_own_slice_of_the_sound() {
    let mut peaks = vec![0.0f32; BARS * 4];
    peaks[0] = 1.0;
    let bars = shrunk(&peaks);
    assert_eq!(bars[0], TALLEST, "the shout is in the first bar");
    assert!(bars[1..].iter().all(|bar| *bar == 0), "and nowhere else");
}

#[test]
fn what_is_not_audio_at_all_gives_no_wave() {
    let dir = std::env::temp_dir().join(format!("cp-wave-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("no-es-audio.wav");
    std::fs::write(&path, b"ni de lejos un riff").expect("wrote");
    assert!(bars_of(&path).is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_real_wav_is_read_and_its_shape_survives() {
    let dir = std::env::temp_dir().join(format!("cp-wave-ok-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("tono.wav");
    std::fs::write(&path, tone()).expect("wrote");

    let bars = bars_of(&path).expect("a wave");
    assert_eq!(bars.len(), BARS);
    assert_eq!(*bars.iter().max().expect("a bar"), TALLEST);
    assert!(
        bars[..BARS / 3].iter().all(|bar| *bar == 0),
        "the file starts in silence and the wave says so"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_same_tone_draws_the_same_shape_whatever_the_samples_are_made_of() {
    let dir = std::env::temp_dir().join(format!("cp-wave-forms-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    for (name, bytes) in [
        ("entero-corto.wav", tone()),
        ("coma-flotante.wav", tone_in_floats()),
        ("entero-largo.wav", tone_in_long_ints()),
        ("un-byte.wav", tone_in_bytes()),
    ] {
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("wrote");
        let bars = bars_of(&path).unwrap_or_else(|| panic!("{name} gave no wave at all"));
        assert_eq!(bars.len(), BARS, "{name}");
        assert_eq!(
            *bars.iter().max().expect("a bar"),
            TALLEST,
            "{name} never reaches the top"
        );
        assert!(
            bars[..BARS / 3].iter().all(|bar| *bar == 0),
            "{name} starts in silence and the wave has to say so"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}

const RATE: u32 = 8_000;
const FRAMES: u32 = RATE * 2;

fn loudness(at: u32) -> f32 {
    let loud = if at < FRAMES / 2 { 0.0 } else { 0.8 };
    let turn = (at as f32) * 440.0 * std::f32::consts::TAU / RATE as f32;
    turn.sin() * loud
}

fn riff(tag: u16, bits: u16, samples: &[u8]) -> Vec<u8> {
    let wide = u32::from(bits / 8);
    let data = u32::try_from(samples.len()).expect("fits");
    let mut out = Vec::with_capacity(samples.len() + 44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * wide).to_le_bytes());
    out.extend_from_slice(&u16::try_from(wide).expect("fits").to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend_from_slice(samples);
    out
}

fn tone() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 2);
    for at in 0..FRAMES {
        let value = (loudness(at) * f32::from(i16::MAX)) as i16;
        samples.extend_from_slice(&value.to_le_bytes());
    }
    riff(1, 16, &samples)
}

fn tone_in_floats() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 4);
    for at in 0..FRAMES {
        samples.extend_from_slice(&loudness(at).to_le_bytes());
    }
    riff(3, 32, &samples)
}

fn tone_in_long_ints() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 4);
    for at in 0..FRAMES {
        let value = (f64::from(loudness(at)) * f64::from(i32::MAX)) as i32;
        samples.extend_from_slice(&value.to_le_bytes());
    }
    riff(1, 32, &samples)
}

fn stereo_riff(left: &[i16], right: &[i16]) -> Vec<u8> {
    let channels = 2u32;
    let wide = 2u32 * channels;
    let mut samples: Vec<u8> = Vec::with_capacity(left.len() * 4);
    for (l, r) in left.iter().zip(right.iter()) {
        samples.extend_from_slice(&l.to_le_bytes());
        samples.extend_from_slice(&r.to_le_bytes());
    }
    let data = u32::try_from(samples.len()).expect("fits");
    let mut out = Vec::with_capacity(samples.len() + 44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&u16::try_from(channels).expect("fits").to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * wide).to_le_bytes());
    out.extend_from_slice(&u16::try_from(wide).expect("fits").to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend_from_slice(&samples);
    out
}

fn riff_lying_about_length(tag: u16, bits: u16, samples: &[u8], claimed_extra: u32) -> Vec<u8> {
    let wide = u32::from(bits / 8);
    let data = u32::try_from(samples.len()).expect("fits") + claimed_extra;
    let mut out = Vec::with_capacity(samples.len() + 44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * wide).to_le_bytes());
    out.extend_from_slice(&u16::try_from(wide).expect("fits").to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend_from_slice(samples);
    out
}

#[test]
fn a_tone_only_on_the_right_channel_is_not_heard_by_the_wave() {
    let dir = std::env::temp_dir().join(format!("cp-wave-stereo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("solo-derecha.wav");
    let silence: Vec<i16> = (0..FRAMES).map(|_| 0).collect();
    let tone: Vec<i16> = (0..FRAMES)
        .map(|at| (loudness(at) * f32::from(i16::MAX)) as i16)
        .collect();
    std::fs::write(&path, stereo_riff(&silence, &tone)).expect("wrote");

    let bars = bars_of(&path).expect("a wave");
    assert!(
        bars.iter().all(|bar| *bar == 0),
        "the wave only reads the left channel, so a recording that is audible only on \
         the right shows up as flat silence"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_wav_with_no_samples_at_all_gives_no_wave() {
    let dir = std::env::temp_dir().join(format!("cp-wave-empty-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("vacio.wav");
    std::fs::write(&path, riff(1, 16, &[])).expect("wrote");
    assert!(bars_of(&path).is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_data_chunk_that_promises_more_than_it_delivers_does_not_crash_the_reader() {
    let dir = std::env::temp_dir().join(format!("cp-wave-lying-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("miente.wav");
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 2);
    for at in 0..FRAMES {
        let value = (loudness(at) * f32::from(i16::MAX)) as i16;
        samples.extend_from_slice(&value.to_le_bytes());
    }
    std::fs::write(&path, riff_lying_about_length(1, 16, &samples, 100_000)).expect("wrote");
    let _ = bars_of(&path);
    std::fs::remove_dir_all(&dir).ok();
}

fn tone_in_bytes() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize);
    for at in 0..FRAMES {
        let value = (loudness(at) * 127.0).round() as i16 + 128;
        samples.push(u8::try_from(value.clamp(0, 255)).expect("fits"));
    }
    riff(1, 8, &samples)
}

fn tone_in_24_bit_ints() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 3);
    for at in 0..FRAMES {
        let value = (loudness(at) * 8_388_607.0) as i32;
        samples.extend_from_slice(&value.to_le_bytes()[..3]);
    }
    riff(1, 24, &samples)
}

#[test]
fn a_twenty_four_bit_recording_is_heard_as_silence() {
    let dir = std::env::temp_dir().join(format!("cp-wave-24bit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let path = dir.join("24bit.wav");
    std::fs::write(&path, tone_in_24_bit_ints()).expect("wrote");

    let bars = bars_of(&path).expect("a wave");
    assert!(
        bars.iter().all(|bar| *bar == 0),
        "symphonia decodes 24-bit PCM as AudioBufferRef::S24, a variant loudest() has no \
         arm for, so every peak falls to the wildcard 0.0 and a recording with real audio \
         is drawn as a flat silent line"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_bar_takes_the_loudest_of_its_slice_not_only_the_first() {
    let mut peaks = vec![0.0f32; BARS * 4];
    peaks[0] = 0.5;
    peaks[1] = 1.0;
    assert_eq!(shrunk(&peaks)[0], TALLEST);
}

#[test]
fn fewer_peaks_than_bars_still_give_every_bar_a_peak() {
    let bars = shrunk(&[0.5, 1.0, 0.25]);
    assert_eq!(bars[0], 50);
    assert_eq!(bars[BARS - 1], 25);
}

fn tone_in_doubles() -> Vec<u8> {
    let mut samples: Vec<u8> = Vec::with_capacity(FRAMES as usize * 8);
    for at in 0..FRAMES {
        samples.extend_from_slice(&f64::from(loudness(at)).to_le_bytes());
    }
    riff(3, 64, &samples)
}

fn heard(name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).expect("wrote");
    bars_of(&path)
}

#[test]
fn a_tone_in_double_floats_draws_the_same_shape() {
    let bars = heard("doble.wav", &tone_in_doubles()).expect("a wave");
    assert_eq!(*bars.iter().max().expect("a bar"), TALLEST);
    assert!(bars[..BARS / 3].iter().all(|bar| *bar == 0));
}

fn silence_then_a_shout(seconds: u32, loud_from: u32) -> Vec<u8> {
    let frames = RATE * seconds;
    let mut samples: Vec<u8> = Vec::with_capacity(frames as usize * 2);
    for at in 0..frames {
        let value: i16 = if at >= loud_from && at % 2 == 0 {
            i16::MAX / 2
        } else {
            0
        };
        samples.extend_from_slice(&value.to_le_bytes());
    }
    riff(1, 16, &samples)
}

#[test]
fn a_shout_a_few_seconds_in_is_still_heard() {
    let bars = heard("tarde.wav", &silence_then_a_shout(3, RATE * 2)).expect("a wave");
    assert_eq!(*bars.iter().max().expect("a bar"), TALLEST);
}

#[test]
fn what_comes_after_the_time_it_listens_for_is_not_heard() {
    let listens = RATE * u32::try_from(LISTEN_FOR.as_secs()).expect("fits");
    let wav = silence_then_a_shout(31, listens + RATE / 2);
    let bars = heard("larga.wav", &wav).expect("a wave");
    assert!(bars.iter().all(|bar| *bar == 0), "{bars:?}");
}
