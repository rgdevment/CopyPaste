use super::*;

#[test]
fn a_file_that_is_not_there_has_no_metadata() {
    assert_eq!(
        info_for(std::path::Path::new(r"C:\no-existe-nada.mp3")),
        None
    );
}

#[test]
fn a_file_without_media_metadata_says_nothing() {
    let dir = std::env::temp_dir().join("cp-media");
    std::fs::create_dir_all(&dir).expect("carpeta");
    let path = dir.join("texto.txt");
    std::fs::write(&path, b"no soy un video").expect("archivo");
    assert_eq!(info_for(&path), None);
}

#[test]
fn nothing_known_is_nothing_to_search() {
    assert!(MediaInfo::default().is_empty());
    assert_eq!(MediaInfo::default().searchable(), "");
}

#[test]
fn what_is_known_becomes_searchable() {
    let info = MediaInfo {
        title: Some("Canción".into()),
        artist: Some("Alguien".into()),
        album: None,
        ..Default::default()
    };
    assert!(!info.is_empty());
    assert_eq!(info.searchable(), "Canción Alguien");
}

#[test]
fn a_duration_alone_is_metadata_too() {
    let info = MediaInfo {
        duration: Some(12.5),
        ..Default::default()
    };
    assert!(!info.is_empty());
    assert_eq!(
        info.searchable(),
        "",
        "a duration is not searched for by text"
    );
}

fn a_photo(name: &str, orientation: Option<u8>) -> std::path::PathBuf {
    let mut out = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(64, 32, image::Rgb([12, 200, 140]))
        .write_to(&mut out, image::ImageFormat::Jpeg)
        .expect("jpeg");
    let mut bytes = out.into_inner();
    if let Some(orientation) = orientation {
        let mut exif = vec![0xFF, 0xE1, 0, 34];
        exif.extend_from_slice(b"Exif\0\0II*\0\x08\0\0\0\x01\0");
        exif.extend_from_slice(&[0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
        exif.extend_from_slice(&[0; 4]);
        bytes.splice(2..2, exif);
    }
    let dir = std::env::temp_dir().join("cp-media");
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("written");
    path
}

fn sides(path: &std::path::Path) -> (Option<u32>, Option<u32>) {
    let info = info_for(path).expect("the shell knows it");
    (info.width, info.height)
}

#[test]
fn a_picture_says_its_size() {
    let photo = a_photo("plain.jpg", None);
    assert_eq!(sides(&photo), (Some(64), Some(32)));
}

#[test]
fn a_photo_taken_on_its_side_says_the_size_it_is_seen_with() {
    let turned = a_photo("turned.jpg", Some(6));
    assert_eq!(sides(&turned), (Some(32), Some(64)));
    let upside_down = a_photo("upside-down.jpg", Some(3));
    assert_eq!(sides(&upside_down), (Some(64), Some(32)));
}
