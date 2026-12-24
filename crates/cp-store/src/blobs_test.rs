use super::*;
use std::time::Duration;

fn where_it_goes(blobs: &Blobs, digest: &str) -> PathBuf {
    blobs
        .path_for(digest)
        .expect("what put() returned is a digest")
}

fn temporary() -> (tempfile::TempDir, Blobs) {
    let dir = tempfile::tempdir().expect("a folder");
    let blobs = Blobs::at(&dir.path().join("blobs")).expect("a store");
    (dir, blobs)
}

#[test]
fn what_goes_in_comes_out() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"some arbitrary bytes").expect("stored");
    assert_eq!(
        blobs.get(&digest).expect("read").as_deref(),
        Some(&b"some arbitrary bytes"[..])
    );
}

#[test]
fn the_same_content_is_stored_once() {
    let (_dir, blobs) = temporary();
    let first = blobs.put(b"repeated").expect("stored");
    let second = blobs.put(b"repeated").expect("stored again");
    assert_eq!(first, second, "the name is the content");
}

#[test]
fn different_content_never_shares_a_name() {
    let (_dir, blobs) = temporary();
    assert_ne!(
        blobs.put(b"one").expect("a"),
        blobs.put(b"other").expect("b")
    );
}

#[test]
fn an_io_error_that_is_not_a_missing_file_is_not_swallowed() {
    let (_dir, blobs) = temporary();
    let digest = "a".repeat(64);
    std::fs::create_dir_all(where_it_goes(&blobs, &digest)).expect("creates a folder");
    assert!(
        blobs.get(&digest).is_err(),
        "a genuine I/O error cannot come back as Ok(None)"
    );
}

#[test]
fn asking_for_something_that_is_not_there_is_not_an_error() {
    let (_dir, blobs) = temporary();
    let missing = "0".repeat(64);
    assert!(blobs.get(&missing).expect("read").is_none());
    assert!(!blobs.exists(&missing));
    assert!(
        !blobs
            .remove_if_settled(&missing)
            .expect("deleting what is not there does not fail")
    );
}

#[test]
fn deleting_overwrites_before_unlinking() {
    let (dir, blobs) = temporary();
    let digest = blobs.put(b"the bank password").expect("stored");
    let twin = dir.path().join("twin");
    std::fs::hard_link(where_it_goes(&blobs, &digest), &twin).expect("a hard link");
    aged(&twin);
    assert!(blobs.remove_if_settled(&digest).expect("removed"));
    assert!(!blobs.exists(&digest));
    assert!(blobs.get(&digest).expect("read").is_none());
    let bytes = std::fs::read(&twin).expect("the other name still stands");
    assert_eq!(bytes.len(), b"the bank password".len());
    assert!(
        bytes.iter().all(|b| *b == 0),
        "the blocks were overwritten with zeros before the name was let go"
    );
}

#[cfg(unix)]
fn linked(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).expect("a link");
    true
}

#[cfg(windows)]
const ERROR_PRIVILEGE_NOT_HELD: i32 = 1314;

#[cfg(windows)]
fn linked(target: &Path, link: &Path) -> bool {
    match std::os::windows::fs::symlink_file(target, link) {
        Err(why) if why.raw_os_error() == Some(ERROR_PRIVILEGE_NOT_HELD) => false,
        made => {
            made.expect("a link");
            true
        }
    }
}

#[test]
fn a_symlink_named_like_a_digest_is_unlinked_never_followed() {
    let (dir, blobs) = temporary();
    let victim = dir.path().join("not-ours.txt");
    std::fs::write(&victim, b"do not touch me").expect("a file");
    let digest = "c".repeat(64);
    let link = where_it_goes(&blobs, &digest);
    std::fs::create_dir_all(link.parent().expect("a parent")).expect("a folder");
    if !linked(&victim, &link) {
        eprintln!("SKIPPED: this account may not create symlinks, so nothing was checked");
        return;
    }
    aged(&victim);
    assert_eq!(blobs.sweep(&|_| Ok(false)).expect("swept"), 1);
    assert!(!link.exists() && std::fs::symlink_metadata(&link).is_err());
    assert_eq!(
        std::fs::read(&victim).expect("still there"),
        b"do not touch me",
        "the link gets removed, never what is behind it"
    );
}

#[test]
fn a_directory_named_like_a_digest_is_left_alone() {
    let (_dir, blobs) = temporary();
    let digest = "d".repeat(64);
    let folder = where_it_goes(&blobs, &digest);
    std::fs::create_dir_all(&folder).expect("a folder");
    assert_eq!(blobs.sweep(&|_| Ok(false)).expect("swept"), 0);
    assert!(folder.is_dir());
    remove_at(&folder).expect("deleting a folder is not deleting a blob");
    assert!(folder.is_dir());
}

#[test]
fn an_empty_blob_is_still_a_blob() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"").expect("stored");
    assert_eq!(blobs.get(&digest).expect("read"), Some(Vec::new()));
}

#[test]
fn nothing_is_left_behind_when_writing_succeeds() {
    let (dir, blobs) = temporary();
    blobs.put(b"something").expect("stored");
    let partials = files_under(&dir.path().join("blobs"))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "partial"))
        .count();
    assert_eq!(
        partials, 0,
        "the temporary file gets renamed, not left behind"
    );
}

fn aged(path: &Path) {
    let file = std::fs::File::options()
        .write(true)
        .open(path)
        .expect("opened");
    file.set_modified(std::time::UNIX_EPOCH).expect("aged");
}

#[test]
fn a_blob_nobody_references_is_removed_once_it_is_old_enough() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"orphaned").expect("stored");
    assert_eq!(
        blobs.sweep(&|_| Ok(false)).expect("swept"),
        0,
        "freshly written: it might belong to an item that is only half stored"
    );
    aged(&where_it_goes(&blobs, &digest));
    assert_eq!(blobs.sweep(&|_| Ok(false)).expect("swept"), 1);
    assert!(!blobs.exists(&digest));
}

#[test]
fn a_referenced_blob_survives_the_sweep_however_old() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"has an owner").expect("stored");
    aged(&where_it_goes(&blobs, &digest));
    let keep = digest.clone();
    assert_eq!(blobs.sweep(&|name| Ok(name == keep)).expect("swept"), 0);
    assert!(blobs.exists(&digest));
}

#[test]
fn a_partial_file_left_by_a_crash_goes_too() {
    let (_dir, blobs) = temporary();
    let digest = "b".repeat(64);
    let leftover = where_it_goes(&blobs, &digest).with_extension("partial");
    std::fs::create_dir_all(leftover.parent().expect("a parent")).expect("a folder");
    std::fs::write(&leftover, b"halfway done").expect("written");
    aged(&leftover);
    assert_eq!(blobs.sweep(&|_| Ok(true)).expect("swept"), 1);
    assert!(!leftover.exists(), "even though its digest is referenced");
}

#[test]
fn a_fresh_blob_is_not_removed_by_a_release_only_by_the_sweep_later() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"freshly written").expect("stored");
    assert!(
        !blobs.remove_if_settled(&digest).expect("does not touch it"),
        "another connection might be about to reference it"
    );
    assert!(blobs.exists(&digest));
    aged(&where_it_goes(&blobs, &digest));
    assert!(blobs.remove_if_settled(&digest).expect("now it does"));
    assert!(!blobs.exists(&digest));
    assert!(
        !blobs.remove_if_settled(&digest).expect("it is gone now"),
        "deleting twice is not an error"
    );
}

#[test]
fn a_file_taken_up_again_while_it_was_being_removed_is_not_lost() {
    taken_up_while(|blobs, digest| {
        blobs.remove_if_settled(digest).expect("asked");
    });
}

#[test]
fn a_file_taken_up_again_while_it_was_being_swept_is_not_lost() {
    taken_up_while(|blobs, _| {
        blobs.sweep(&|_| Ok(false)).expect("swept");
    });
}

fn taken_up_while(goes: impl Fn(&Blobs, &str) + Sync) {
    let (_dir, blobs) = temporary();
    let bytes = vec![7; 4 * 1024 * 1024];
    for round in 0..40 {
        let digest = blobs.put(&bytes).expect("stored");
        let path = where_it_goes(&blobs, &digest);
        aged(&path);
        let start = std::sync::Barrier::new(2);
        std::thread::scope(|both| {
            both.spawn(|| {
                start.wait();
                goes(&blobs, &digest);
            });
            both.spawn(|| {
                start.wait();
                std::thread::sleep(std::time::Duration::from_micros(round * 50));
                Blobs::placed(&path, &bytes).expect("written again");
            });
        });
        assert!(
            blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]),
            "round {round} lost what was taken up again"
        );
    }
}

#[test]
fn what_an_erase_cut_short_left_behind_is_written_again() {
    let (_dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    let digest = blobs.put(&bytes).expect("stored");
    let path = where_it_goes(&blobs, &digest);
    for left in [
        vec![0; 100_000],
        [vec![0; 60_000], vec![7; 40_000]].concat(),
        vec![7; 40_000],
        Vec::new(),
    ] {
        std::fs::write(&path, left).expect("cut short");

        assert_eq!(blobs.put(&bytes).expect("written again"), digest);

        assert!(blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]));
    }
}

#[test]
fn a_file_being_looked_at_is_marked_as_in_use_before_it_is_read() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"what it should hold").expect("stored");
    let path = where_it_goes(&blobs, &digest);
    std::fs::write(&path, b"something else").expect("cut short");
    aged(&path);

    assert!(!taken_up(&path, b"what it should hold").expect("looked at"));

    assert!(is_fresh(&path), "nobody erases it while it is looked at");
}

type Hand = fn(&Blobs, &str) -> Result<usize>;

fn removing(blobs: &Blobs, digest: &str) -> Result<usize> {
    blobs.remove_if_settled(digest).map(usize::from)
}

fn sweeping(blobs: &Blobs, _: &str) -> Result<usize> {
    blobs.sweep(&|_| Ok(false))
}

fn at_once(blobs: &Blobs, digest: &str, hands: [Hand; 2]) -> Vec<Result<usize>> {
    let start = &std::sync::Barrier::new(hands.len());
    std::thread::scope(|all| {
        let working: Vec<_> = hands
            .into_iter()
            .map(|hand| {
                all.spawn(move || {
                    start.wait();
                    hand(blobs, digest)
                })
            })
            .collect();
        working
            .into_iter()
            .map(|one| one.join().expect("no panic"))
            .collect()
    })
}

fn only_one_removes_it(hands: [Hand; 2]) {
    let (dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    for round in 0..100 {
        let digest = blobs.put(&bytes).expect("stored");
        aged(&where_it_goes(&blobs, &digest));
        let removed: usize = at_once(&blobs, &digest, hands)
            .into_iter()
            .map(|one| one.expect("no failure"))
            .sum();
        let left = files_under(&dir.path().join("blobs"));
        assert!(left.is_empty(), "round {round} left {left:?}");
        assert_eq!(removed, 1, "round {round}");
    }
}

fn the_next_one_is_whole(hands: [Hand; 2]) {
    let (_dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    for round in 0..100 {
        let digest = blobs.put(&bytes).expect("stored");
        aged(&where_it_goes(&blobs, &digest));
        let _ = at_once(&blobs, &digest, hands);
        blobs.put(&bytes).expect("written again");
        assert!(
            blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]),
            "round {round} gave back something else"
        );
    }
}

#[test]
fn two_that_remove_the_same_file_at_once_leave_nothing_and_one_counts_it() {
    only_one_removes_it([removing, removing]);
}

#[test]
fn a_sweep_and_a_removal_of_the_same_file_at_once_leave_nothing_and_one_counts_it() {
    only_one_removes_it([removing, sweeping]);
}

#[test]
fn what_is_written_after_two_removed_it_at_once_is_whole() {
    the_next_one_is_whole([removing, removing]);
}

#[test]
fn what_is_written_after_a_sweep_and_a_removal_at_once_is_whole() {
    the_next_one_is_whole([removing, sweeping]);
}

#[test]
fn what_was_just_written_is_there_whoever_was_removing_it() {
    let (dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    for round in 0..100 {
        let digest = blobs.put(&bytes).expect("stored");
        aged(&where_it_goes(&blobs, &digest));
        let start = std::sync::Barrier::new(3);
        std::thread::scope(|all| {
            for hand in [removing as Hand, sweeping] {
                let (start, blobs, digest) = (&start, &blobs, &digest);
                all.spawn(move || {
                    start.wait();
                    hand(blobs, digest).expect("no failure");
                });
            }
            all.spawn(|| {
                start.wait();
                std::thread::sleep(std::time::Duration::from_micros(round * 10));
                blobs.put(&bytes).expect("written again");
            });
        });
        assert!(
            blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]),
            "round {round} lost what was just written"
        );
        assert_eq!(files_under(&dir.path().join("blobs")).len(), 1);
    }
}

fn put_while_erasing(erased: &Path, blobs: &Blobs, bytes: &[u8], waits: Duration) -> bool {
    let (done, heard) = std::sync::mpsc::channel();
    std::thread::scope(|all| {
        let erasing = Alone::with(erased);
        all.spawn(move || {
            blobs.put(bytes).expect("stored");
            let _ = done.send(());
        });
        let landed = heard.recv_timeout(waits).is_ok();
        drop(erasing);
        landed
    })
}

#[test]
fn a_copy_does_not_wait_for_the_other_files_that_are_being_erased() {
    let (_dir, blobs) = temporary();
    let other = blobs.put(b"the one that is going").expect("stored");
    let going = where_it_goes(&blobs, &other);
    let bytes = vec![7; 100_000];

    for what in ["a new copy", "a repeat"] {
        assert!(
            put_while_erasing(&going, &blobs, &bytes, Duration::from_secs(10)),
            "{what} waited for a file that is not its own"
        );
    }
}

#[test]
fn a_copy_waits_for_its_own_file_while_it_is_being_erased() {
    let (_dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    let digest = blobs.put(&bytes).expect("stored");
    let going = where_it_goes(&blobs, &digest);

    assert!(
        !put_while_erasing(&going, &blobs, &bytes, Duration::from_millis(300)),
        "that is the one that is going"
    );
    assert!(blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]));
}

#[test]
fn a_file_half_written_shares_its_turn_with_the_one_it_will_be() {
    let (_dir, blobs) = temporary();
    let digest = "b".repeat(64);
    let path = where_it_goes(&blobs, &digest);
    let half = path.with_extension("partial");
    std::fs::create_dir_all(half.parent().expect("a parent")).expect("a folder");
    std::fs::write(&half, b"halfway done").expect("written");
    aged(&half);
    let (done, heard) = std::sync::mpsc::channel();

    std::thread::scope(|all| {
        let writing = Alone::with(&path);
        let (started, ready) = std::sync::mpsc::channel();
        let blobs = &blobs;
        all.spawn(move || {
            started.send(()).expect("told");
            done.send(blobs.sweep(&|_| Ok(false))).expect("told");
        });
        ready.recv().expect("it started");
        assert!(
            heard.recv_timeout(Duration::from_millis(300)).is_err(),
            "someone has that file in hand"
        );
        assert!(half.exists());
        drop(writing);
    });

    assert_eq!(heard.recv().expect("told").expect("swept"), 1);
    assert!(!half.exists());
}

#[test]
fn a_hand_that_fails_leaves_the_file_free_for_the_next() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"free again").expect("stored");
    let path = where_it_goes(&blobs, &digest);
    let failed = std::thread::spawn({
        let path = path.clone();
        move || {
            let _alone = Alone::with(&path);
            panic!("the hand that fails");
        }
    });
    assert!(failed.join().is_err());

    aged(&path);
    assert!(blobs.remove_if_settled(&digest).expect("asked"));
}

#[test]
fn two_that_write_it_again_while_it_goes_leave_it_whole() {
    let (dir, blobs) = temporary();
    let bytes = vec![7; 100_000];
    for round in 0..60 {
        let digest = blobs.put(&bytes).expect("stored");
        aged(&where_it_goes(&blobs, &digest));
        let start = &std::sync::Barrier::new(4);
        std::thread::scope(|all| {
            for hand in [removing as Hand, sweeping] {
                let (blobs, digest) = (&blobs, &digest);
                all.spawn(move || {
                    start.wait();
                    hand(blobs, digest).expect("no failure");
                });
            }
            for late in [0, 1] {
                let (blobs, bytes) = (&blobs, &bytes);
                all.spawn(move || {
                    start.wait();
                    std::thread::sleep(Duration::from_micros(round * 10 * (late + 1)));
                    blobs.put(bytes).expect("written again");
                });
            }
        });
        assert!(
            blobs.get(&digest).expect("read").as_deref() == Some(&bytes[..]),
            "round {round} lost what was just written"
        );
        assert_eq!(files_under(&dir.path().join("blobs")).len(), 1);
    }
}

#[test]
fn two_writers_never_share_a_temporary_file() {
    let (dir, blobs) = temporary();
    let a = blobs.put(b"one").expect("a");
    let b = blobs.put(b"two").expect("b");
    assert_ne!(a, b);
    let leftovers = files_under(&dir.path().join("blobs"))
        .into_iter()
        .filter(|p| p.to_string_lossy().contains(".partial"))
        .count();
    assert_eq!(leftovers, 0);
}

#[test]
fn a_loose_file_that_cannot_be_removed_does_not_keep_the_others() {
    let (_dir, blobs) = temporary();
    let paths: Vec<_> = (0..4u8)
        .map(|byte| {
            let digest = blobs.put(&[byte; 9]).expect("stored");
            let path = where_it_goes(&blobs, &digest);
            std::fs::File::options()
                .write(true)
                .open(&path)
                .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
                .expect("aged");
            path
        })
        .collect();
    let mut only_read = std::fs::metadata(&paths[0]).expect("there").permissions();
    only_read.set_readonly(true);
    std::fs::set_permissions(&paths[0], only_read).expect("locked");

    assert!(blobs.sweep(&|_| Ok(false)).is_err(), "what stayed is told");

    assert_eq!(files_under(&blobs.root), [paths[0].clone()]);
}

#[cfg(windows)]
fn kept_from_going(path: &Path) -> impl Sized {
    use std::os::windows::fs::OpenOptionsExt;
    const READ_AND_WRITE: u32 = 3;
    std::fs::File::options()
        .read(true)
        .share_mode(READ_AND_WRITE)
        .open(path)
        .expect("held")
}

#[cfg(unix)]
fn kept_from_going(path: &Path) -> impl Sized {
    use std::os::unix::fs::PermissionsExt;
    struct Shut(PathBuf);
    impl Drop for Shut {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
        }
    }
    let folder = path.parent().expect("a folder").to_path_buf();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).expect("shut");
    Shut(folder)
}

#[test]
fn a_file_that_can_be_written_but_not_removed_is_emptied_once_and_not_again() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(&vec![7; 200_000]).expect("stored");
    let path = where_it_goes(&blobs, &digest);
    let held = kept_from_going(&path);

    assert!(remove_at(&path).is_err());
    assert_eq!(std::fs::metadata(&path).expect("it stays").len(), 0);

    std::fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
        .expect("aged");
    assert!(remove_at(&path).is_err());
    assert!(!is_fresh(&path), "nothing was written the second time");

    drop(held);
    remove_at(&path).expect("free");
    assert!(!path.exists());
}

#[test]
fn a_sweep_that_cannot_ask_who_holds_a_file_asks_once_and_leaves_them_all() {
    let (_dir, blobs) = temporary();
    for byte in 0..3u8 {
        let digest = blobs.put(&[byte; 9]).expect("stored");
        std::fs::File::options()
            .write(true)
            .open(where_it_goes(&blobs, &digest))
            .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
            .expect("aged");
    }
    let asked = std::cell::Cell::new(0);

    let swept = blobs.sweep(&|_| {
        asked.set(asked.get() + 1);
        Err(Error::Io(std::io::Error::other("no answer")))
    });

    assert!(swept.is_err());
    assert_eq!(asked.get(), 1, "each question may wait for seconds");
    assert_eq!(files_under(&blobs.root).len(), 3);
}

#[test]
fn sweeping_an_empty_store_is_nothing() {
    let (_dir, blobs) = temporary();
    assert_eq!(blobs.sweep(&|_| Ok(false)).expect("swept"), 0);
}

#[test]
fn a_file_that_is_not_a_blob_is_neither_touched_nor_counted() {
    let (dir, blobs) = temporary();
    let root = dir.path().join("blobs");
    let strays = [
        root.join(".DS_Store"),
        root.join("x"),
        root.join("façade.txt"),
        root.join("ab").join("cd").join("notes.partial"),
    ];
    for stray in &strays {
        std::fs::create_dir_all(stray.parent().expect("a parent")).expect("a folder");
        std::fs::write(stray, b"not ours").expect("written");
        aged(stray);
    }
    assert_eq!(blobs.sweep(&|_| Ok(false)).expect("swept"), 0);
    for stray in &strays {
        assert!(stray.exists(), "{} was not ours", stray.display());
    }
}

#[test]
fn only_a_digest_shaped_name_is_a_blob() {
    let digest = "0123456789abcdef".repeat(4);
    assert_eq!(digest_of(&digest), Some((digest.as_str(), false)));
    let partial = format!("{digest}.partial");
    assert_eq!(digest_of(&partial), Some((digest.as_str(), true)));
    let private = format!("{digest}.4242-7.partial");
    assert_eq!(digest_of(&private), Some((digest.as_str(), true)));
    assert_eq!(digest_of(".DS_Store"), None);
    assert_eq!(digest_of(&"g".repeat(64)), None, "is not hexadecimal");
    assert_eq!(digest_of(&"a".repeat(63)), None, "it is one short");
    assert_eq!(digest_of("x.partial"), None);
}

#[test]
fn reclaiming_a_blob_that_already_exists_makes_it_fresh_again() {
    let (_dir, blobs) = temporary();
    let digest = blobs.put(b"reclaimed").expect("stored");
    aged(&where_it_goes(&blobs, &digest));
    blobs.put(b"reclaimed").expect("again");
    assert_eq!(
        blobs.sweep(&|_| Ok(false)).expect("swept"),
        0,
        "whoever just reclaimed it has not written its row yet"
    );
    assert!(blobs.exists(&digest));
}

#[test]
fn a_digest_that_is_not_a_digest_is_refused_instead_of_panicking() {
    let (_dir, blobs) = temporary();
    for said in [
        "",
        "a",
        "abc",
        "añ",
        "zz",
        "../../etc/passwd",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdeg",
    ] {
        assert_eq!(
            blobs.get(said).expect("asking must not fail"),
            None,
            "«{said}» is not something this store ever wrote"
        );
        assert!(!blobs.exists(said), "«{said}»");
    }
}

#[test]
fn what_put_returns_is_always_something_a_path_can_be_built_from() {
    let (_dir, blobs) = temporary();
    for bytes in [&b""[..], b"one", &[0u8; 4096][..], "ñandú".as_bytes()] {
        let digest = blobs.put(bytes).expect("stored");
        assert!(is_a_digest(&digest), "{digest}");
        assert_eq!(digest.len(), IN_A_DIGEST);
    }
}

#[test]
fn a_digest_cannot_walk_out_of_the_store() {
    let (dir, blobs) = temporary();
    let outside = dir.path().join("outside.txt");
    std::fs::write(&outside, b"someone else's file").expect("a file");
    for said in [
        "../../outside.txt",
        "..",
        "/etc/passwd",
        "//server/share/file",
        r"\\server\share",
    ] {
        assert!(blobs.get(said).expect("asking is not an error").is_none());
        assert!(
            !blobs
                .remove_if_settled(said)
                .expect("and neither is removing")
        );
        assert!(!blobs.exists(said));
    }
    assert_eq!(
        std::fs::read(&outside).expect("still there"),
        b"someone else's file",
        "nothing outside the store was read, written or removed"
    );
}
