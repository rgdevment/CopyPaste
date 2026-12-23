use super::*;
use objc2::rc::autoreleasepool;
use std::time::Instant;

const TEXT: &str = "public.utf8-plain-text";
const HTML: &str = "public.html";

struct Own(Pasteboard);

impl std::ops::Deref for Own {
    type Target = Pasteboard;

    fn deref(&self) -> &Pasteboard {
        &self.0
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _: () = unsafe { objc2::msg_send![&*self.0.inner, releaseGlobally] };
    }
}

fn own() -> Own {
    Own(Pasteboard {
        inner: NSPasteboard::pasteboardWithUniqueName(),
    })
}

fn named(name: &str) -> Pasteboard {
    Pasteboard {
        inner: NSPasteboard::pasteboardWithName(&NSString::from_str(name)),
    }
}

fn reference_of(path: &std::path::Path) -> String {
    NSURL::fileURLWithPath(&NSString::from_str(&path.display().to_string()))
        .fileReferenceURL()
        .and_then(|url| url.absoluteString())
        .map(|url| url.to_string())
        .expect("a file that exists has a reference")
}

#[test]
fn a_finder_reference_becomes_the_path_it_points_at() {
    let dir = std::env::temp_dir().join(format!("cp-ref-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("profile picture.png");
    std::fs::write(&file, b"png").unwrap();
    let reference = reference_of(&file);
    assert!(reference.starts_with("file:///.file/id="), "{reference}");
    let resolved = resolved_file_url(&reference).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    assert!(resolved.starts_with("file:///"), "{resolved}");
    assert!(resolved.ends_with("/profile%20picture.png"), "{resolved}");
    assert!(!resolved.contains(".file/id="));
}

#[test]
fn a_path_url_comes_back_as_it_was() {
    assert_eq!(
        resolved_file_url("file:///tmp/one.txt").as_deref(),
        Some("file:///tmp/one.txt")
    );
    assert_eq!(
        resolved_file_url("file:///tmp/with%20space.txt").as_deref(),
        Some("file:///tmp/with%20space.txt")
    );
}

#[test]
fn what_is_not_a_file_has_no_path() {
    assert_eq!(resolved_file_url("https://example.com/x.png"), None);
    assert_eq!(resolved_file_url("not a url"), None);
    assert_eq!(resolved_file_url(""), None);
}

#[test]
fn a_dead_reference_has_no_path_either() {
    let file = std::env::temp_dir().join(format!("cp-dead-{}.txt", std::process::id()));
    std::fs::write(&file, b"ephemeral").unwrap();
    let reference = reference_of(&file);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(resolved_file_url(&reference), None);
}

#[test]
fn the_system_codes_become_the_access_they_name() {
    assert_eq!(Access::from_raw(0), Some(Access::Default));
    assert_eq!(Access::from_raw(1), Some(Access::Ask));
    assert_eq!(Access::from_raw(2), Some(Access::AlwaysAllow));
    assert_eq!(Access::from_raw(3), Some(Access::AlwaysDeny));
    assert_eq!(Access::from_raw(4), None);
    assert_eq!(Access::from_raw(-1), None);
}

#[test]
fn asking_for_the_access_never_fails_even_on_a_mac_that_lacks_it() {
    let _ = access_from_any_thread();
}

#[test]
fn a_written_text_is_read_back_and_counts_as_a_change() {
    let board = own();
    let before = board.change_count();
    assert!(board.write_text("one"));
    assert!(board.change_count() > before);
    assert!(board.types().iter().any(|one| one == TEXT));
    assert!(board.add_string(HTML, "<b>one</b>"));
    assert_eq!(board.data(TEXT).as_deref(), Some(b"one".as_slice()));
    assert_eq!(board.data(HTML).as_deref(), Some(b"<b>one</b>".as_slice()));
    assert_eq!(board.data("public.png"), None);
}

#[test]
fn written_bytes_are_read_back() {
    let board = own();
    assert!(board.write_data(HTML, b"<i>two</i>"));
    assert_eq!(board.data(HTML).as_deref(), Some(b"<i>two</i>".as_slice()));
    let entries: [(&str, &[u8]); 2] = [(TEXT, b"three"), (HTML, b"<p>three</p>")];
    assert_eq!(board.write_all(&entries), 0);
    assert_eq!(board.data(TEXT).as_deref(), Some(b"three".as_slice()));
    assert_eq!(
        board.data(HTML).as_deref(),
        Some(b"<p>three</p>".as_slice())
    );
}

#[test]
fn every_written_item_is_read_back_on_its_own() {
    let board = own();
    assert!(board.write_items(&[vec![(TEXT, "a")], vec![(TEXT, "b")]]));
    assert_eq!(board.item_count(), 2);
    assert_eq!(board.data_per_item(TEXT), [b"a".to_vec(), b"b".to_vec()]);
    assert!(board.data_per_item(HTML).is_empty());
    let items: [Vec<(&str, &[u8])>; 2] = [vec![(TEXT, b"c")], vec![(TEXT, b"d")]];
    assert_eq!(board.write_items_data(&items), Some(0));
    assert_eq!(board.item_count(), 2);
    assert_eq!(board.data_per_item(TEXT), [b"c".to_vec(), b"d".to_vec()]);
    assert_eq!(board.write_items_data(&[]), None);
    assert_eq!(board.item_count(), 0);
}

#[test]
fn the_change_count_can_be_asked_from_any_thread() {
    let asked = std::thread::spawn(change_count_from_any_thread);
    assert!(asked.join().unwrap() >= 0);
}

#[test]
fn threads_reading_while_another_writes_leave_the_process_alive() {
    let board = own();
    let name = board.inner.name().to_string();
    assert!(std::ptr::eq(&*board.inner, &*named(&name).inner));
    assert!(board.write_types(&[(TEXT, "first"), (HTML, "<b>first</b>")]));
    let until = Instant::now() + Duration::from_secs(2);
    let seen: usize = std::thread::scope(|scope| {
        let readers: Vec<_> = (0..3)
            .map(|_| {
                scope.spawn(|| {
                    let board = named(&name);
                    let mut seen = 0;
                    while Instant::now() < until {
                        autoreleasepool(|_| {
                            seen += usize::from(board.types().iter().any(|one| one == TEXT));
                            board.data(TEXT);
                        });
                    }
                    seen
                })
            })
            .collect();
        while Instant::now() < until {
            autoreleasepool(|_| {
                board.write_types(&[(TEXT, "next"), (HTML, "<b>next</b>")]);
            });
            std::thread::sleep(Duration::from_millis(1));
        }
        readers.into_iter().map(|one| one.join().unwrap()).sum()
    });
    assert!(seen > 0);
}
