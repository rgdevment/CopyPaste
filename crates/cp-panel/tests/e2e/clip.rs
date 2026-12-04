use crate::panel::{WAIT, poll};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

pub struct Borrowed {
    _turn: MutexGuard<'static, ()>,
    before: imp::Saved,
}

pub fn borrow() -> Borrowed {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    Borrowed {
        _turn: turn,
        before: imp::save(),
    }
}

impl Drop for Borrowed {
    fn drop(&mut self) {
        imp::put_back(&self.before);
    }
}

pub use imp::{set_concealed_text, set_files, set_html, set_image, set_text};

pub fn png_of(width: u32, height: u32, tint: u8) -> Vec<u8> {
    let image = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([
            (x % 251) as u8,
            (y % 241) as u8,
            tint.wrapping_add((x / 7 + y / 5) as u8),
            255,
        ])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a png");
    png.into_inner()
}

fn retry(what: &str, mut once: impl FnMut() -> bool) {
    poll(WAIT, || once().then_some(()))
        .unwrap_or_else(|| panic!("the clipboard would not take {what}"));
}

#[allow(dead_code)]
fn paths_text(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use cp_win_sys::clipboard::Clipboard;
    use cp_win_sys::formats::{CF_DIB, CF_HDROP, CF_UNICODETEXT, id_of};
    use cp_win_sys::writing::{Written, utf16_of};

    pub struct Saved(Vec<(u32, Vec<u8>)>);

    const NOT_BYTES: [u32; 4] = [2, 3, 9, 14];

    fn place(entries: &[(u32, &[u8])]) {
        retry("what was offered", || {
            Clipboard::to_write()
                .is_some_and(|open| matches!(open.replace(entries), Written::Placed { .. }))
        });
    }

    pub fn save() -> Saved {
        let Some(open) = Clipboard::open() else {
            return Saved(Vec::new());
        };
        let held = open
            .offered()
            .into_iter()
            .filter(|id| !NOT_BYTES.contains(id) && !(0x80..=0x3FF).contains(id))
            .filter_map(|id| Some((id, open.bytes(id)?)))
            .collect();
        Saved(held)
    }

    pub fn put_back(saved: &Saved) {
        if saved.0.is_empty() {
            return;
        }
        let entries: Vec<(u32, &[u8])> =
            saved.0.iter().map(|(id, b)| (*id, b.as_slice())).collect();
        let _ = poll(WAIT, || {
            Clipboard::to_write()
                .is_some_and(|open| matches!(open.replace(&entries), Written::Placed { .. }))
                .then_some(())
        });
    }

    pub fn set_text(text: &str) {
        place(&[(CF_UNICODETEXT, &utf16_of(text))]);
    }

    pub fn set_html(text: &str, fragment: &str) {
        let html = cf_html(fragment);
        let id = id_of("HTML Format").expect("the HTML format is registered");
        place(&[(CF_UNICODETEXT, &utf16_of(text)), (id, html.as_bytes())]);
    }

    fn cf_html(fragment: &str) -> String {
        let (head, tail) = (
            "<html><body><!--StartFragment-->",
            "<!--EndFragment--></body></html>",
        );
        let header = |start: usize, end: usize, fragment_start: usize, fragment_end: usize| {
            format!(
                "Version:0.9\r\nStartHTML:{start:010}\r\nEndHTML:{end:010}\r\nStartFragment:{fragment_start:010}\r\nEndFragment:{fragment_end:010}\r\n"
            )
        };
        let size = header(0, 0, 0, 0).len();
        let start = size + head.len();
        let end = start + fragment.len();
        let all = end + tail.len();
        format!("{}{head}{fragment}{tail}\0", header(size, all, start, end))
    }

    pub fn set_image(png: &[u8]) {
        let image = image::load_from_memory(png).expect("a png").to_rgba8();
        let (width, height) = image.dimensions();
        let mut dib = Vec::new();
        for field in [40u32, width, height] {
            dib.extend_from_slice(&field.to_le_bytes());
        }
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&32u16.to_le_bytes());
        dib.extend_from_slice(&[0; 24]);
        for y in (0..height).rev() {
            for x in 0..width {
                let [r, g, b, a] = image.get_pixel(x, y).0;
                dib.extend_from_slice(&[b, g, r, a]);
            }
        }
        place(&[(CF_DIB, &dib)]);
    }

    pub fn set_files(paths: &[PathBuf]) {
        let mut drop = Vec::new();
        drop.extend_from_slice(&20u32.to_le_bytes());
        drop.extend_from_slice(&[0; 12]);
        drop.extend_from_slice(&1u32.to_le_bytes());
        for path in paths_text(paths) {
            let wide = utf16_of(&path);
            drop.extend_from_slice(&wide);
        }
        drop.extend_from_slice(&[0, 0]);
        place(&[(CF_HDROP, &drop)]);
    }

    pub fn set_concealed_text(text: &str) {
        let id = id_of("ExcludeClipboardContentFromMonitorProcessing").expect("registered");
        place(&[(CF_UNICODETEXT, &utf16_of(text)), (id, &[0; 4])]);
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    pub struct Saved(Option<Vec<u8>>);

    fn jxa(script: &str) {
        retry("what was offered", || {
            Command::new("osascript")
                .args(["-l", "JavaScript", "-e", script])
                .status()
                .is_ok_and(|status| status.success())
        });
    }

    fn quoted(text: &str) -> String {
        serde_json::to_string(text).expect("a quoted string")
    }

    pub fn save() -> Saved {
        let held = Command::new("pbpaste")
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| out.stdout);
        Saved(held)
    }

    pub fn put_back(saved: &Saved) {
        match &saved.0 {
            Some(bytes) if !bytes.is_empty() => pbcopy(bytes),
            _ => jxa("ObjC.import('AppKit'); $.NSPasteboard.generalPasteboard.clearContents"),
        }
    }

    fn pbcopy(bytes: &[u8]) {
        retry("text", || {
            let Ok(mut child) = Command::new("pbcopy")
                .env("LANG", "en_US.UTF-8")
                .stdin(Stdio::piped())
                .spawn()
            else {
                return false;
            };
            let wrote = child
                .stdin
                .take()
                .is_some_and(|mut stdin| stdin.write_all(bytes).is_ok());
            child.wait().is_ok_and(|status| status.success()) && wrote
        });
    }

    pub fn set_text(text: &str) {
        pbcopy(text.as_bytes());
    }

    pub fn set_html(text: &str, fragment: &str) {
        jxa(&format!(
            "ObjC.import('AppKit'); var pb = $.NSPasteboard.generalPasteboard; pb.clearContents; \
             pb.setStringForType($({}), 'public.html'); pb.setStringForType($({}), 'public.utf8-plain-text');",
            quoted(fragment),
            quoted(text)
        ));
    }

    pub fn set_image(png: &[u8]) {
        let file = std::env::temp_dir().join(format!("cp-e2e-{}.png", std::process::id()));
        std::fs::write(&file, png).expect("a png file");
        jxa(&format!(
            "ObjC.import('AppKit'); var pb = $.NSPasteboard.generalPasteboard; pb.clearContents; \
             pb.setDataForType($.NSData.dataWithContentsOfFile($({})), 'public.png');",
            quoted(&file.to_string_lossy())
        ));
        let _ = std::fs::remove_file(file);
    }

    pub fn set_files(paths: &[PathBuf]) {
        let urls: Vec<String> = paths_text(paths)
            .iter()
            .map(|path| file_url(path))
            .collect();
        let items: Vec<Vec<(&str, &str)>> = urls
            .iter()
            .map(|url| vec![("public.file-url", url.as_str())])
            .collect();
        retry("the files", || {
            cp_mac_sys::pasteboard::Pasteboard::general_from_any_thread().write_items(&items)
        });
    }

    fn file_url(path: &str) -> String {
        let mut url = String::from("file://");
        for byte in path.bytes() {
            if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
                url.push(byte as char);
            } else {
                url.push_str(&format!("%{byte:02X}"));
            }
        }
        url
    }

    pub fn set_concealed_text(text: &str) {
        jxa(&format!(
            "ObjC.import('AppKit'); var pb = $.NSPasteboard.generalPasteboard; pb.clearContents; \
             pb.setStringForType($({}), 'public.utf8-plain-text'); \
             pb.setStringForType($(''), 'org.nspasteboard.ConcealedType');",
            quoted(text)
        ));
    }
}
