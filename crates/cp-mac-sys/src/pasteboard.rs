use cp_core::turns::Turns;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardWriting};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString, NSURL};
use std::time::Duration;

const STUCK_AFTER: Duration = Duration::from_millis(250);

// NSPasteboard rebuilds its cache with no lock, and two threads in it at once kill the process
static TURNS: Turns = Turns::new(STUCK_AFTER);

fn alone<T>(one_call: impl FnOnce() -> T) -> T {
    let _turn = TURNS.take();
    one_call()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Default,
    Ask,
    AlwaysAllow,
    AlwaysDeny,
}

impl Access {
    pub fn from_raw(raw: isize) -> Option<Self> {
        match raw {
            0 => Some(Self::Default),
            1 => Some(Self::Ask),
            2 => Some(Self::AlwaysAllow),
            3 => Some(Self::AlwaysDeny),
            _ => None,
        }
    }
}

pub fn access_from_any_thread() -> Option<Access> {
    let general = NSPasteboard::generalPasteboard();
    if !general.respondsToSelector(objc2::sel!(accessBehavior)) {
        return None;
    }
    Access::from_raw(alone(|| general.accessBehavior().0))
}

pub struct Pasteboard {
    inner: objc2::rc::Retained<NSPasteboard>,
}

impl Pasteboard {
    pub fn general(_mtm: MainThreadMarker) -> Self {
        Self {
            inner: NSPasteboard::generalPasteboard(),
        }
    }

    pub fn general_from_any_thread() -> Self {
        Self {
            inner: NSPasteboard::generalPasteboard(),
        }
    }

    pub fn change_count(&self) -> i64 {
        alone(|| self.inner.changeCount() as i64)
    }

    pub fn types(&self) -> Vec<String> {
        alone(|| {
            let Some(types) = self.inner.types() else {
                return Vec::new();
            };
            types.iter().map(|one| one.to_string()).collect()
        })
    }

    pub fn data(&self, uti: &str) -> Option<Vec<u8>> {
        let name = NSString::from_str(uti);
        let data = alone(|| self.inner.dataForType(&name))?;
        Some(data.to_vec())
    }

    pub fn data_per_item(&self, uti: &str) -> Vec<Vec<u8>> {
        let Some(items) = alone(|| Some(self.inner.pasteboardItems()?.to_vec())) else {
            return Vec::new();
        };
        let name = NSString::from_str(uti);
        items
            .iter()
            .filter_map(|item| alone(|| item.dataForType(&name)).map(|data| data.to_vec()))
            .collect()
    }

    pub fn item_count(&self) -> usize {
        alone(|| self.inner.pasteboardItems().map_or(0, |items| items.len()))
    }

    pub fn write_items(&self, items: &[Vec<(&str, &str)>]) -> bool {
        alone(|| self.inner.clearContents());
        let written: Vec<objc2::rc::Retained<NSPasteboardItem>> = items
            .iter()
            .map(|entries| {
                let item = NSPasteboardItem::new();
                for (uti, value) in entries {
                    let name = NSString::from_str(uti);
                    let text = NSString::from_str(value);
                    item.setString_forType(&text, &name);
                }
                item
            })
            .collect();
        let refs: Vec<&objc2::runtime::ProtocolObject<dyn NSPasteboardWriting>> = written
            .iter()
            .map(|item| objc2::runtime::ProtocolObject::from_ref(&**item))
            .collect();
        let array = objc2_foundation::NSArray::from_slice(&refs);
        alone(|| self.inner.writeObjects(&array))
    }

    pub fn write_items_data(&self, items: &[Vec<(&str, &[u8])>]) -> Option<usize> {
        alone(|| self.inner.clearContents());
        let mut refused = 0;
        let written: Vec<objc2::rc::Retained<NSPasteboardItem>> = items
            .iter()
            .filter_map(|entries| {
                let item = NSPasteboardItem::new();
                let mut took = false;
                for (uti, bytes) in entries {
                    let name = NSString::from_str(uti);
                    let data = objc2_foundation::NSData::with_bytes(bytes);
                    if item.setData_forType(&data, &name) {
                        took = true;
                    } else {
                        refused += 1;
                    }
                }
                took.then_some(item)
            })
            .collect();
        if written.is_empty() {
            return None;
        }
        let refs: Vec<&objc2::runtime::ProtocolObject<dyn NSPasteboardWriting>> = written
            .iter()
            .map(|item| objc2::runtime::ProtocolObject::from_ref(&**item))
            .collect();
        let array = objc2_foundation::NSArray::from_slice(&refs);
        alone(|| self.inner.writeObjects(&array)).then_some(refused)
    }

    pub fn write_data(&self, uti: &str, bytes: &[u8]) -> bool {
        alone(|| self.inner.clearContents());
        let name = NSString::from_str(uti);
        let data = objc2_foundation::NSData::with_bytes(bytes);
        alone(|| self.inner.setData_forType(Some(&data), &name))
    }

    pub fn write_all(&self, entries: &[(&str, &[u8])]) -> usize {
        alone(|| self.inner.clearContents());
        entries
            .iter()
            .filter(|(uti, bytes)| {
                let name = NSString::from_str(uti);
                let data = objc2_foundation::NSData::with_bytes(bytes);
                !alone(|| self.inner.setData_forType(Some(&data), &name))
            })
            .count()
    }

    pub fn write_text(&self, text: &str) -> bool {
        alone(|| self.inner.clearContents());
        let name = NSString::from_str("public.utf8-plain-text");
        let value = NSString::from_str(text);
        alone(|| self.inner.setString_forType(&value, &name))
    }

    pub fn add_string(&self, uti: &str, value: &str) -> bool {
        let name = NSString::from_str(uti);
        let text = NSString::from_str(value);
        alone(|| self.inner.setString_forType(&text, &name))
    }

    pub fn write_types(&self, entries: &[(&str, &str)]) -> bool {
        alone(|| self.inner.clearContents());
        entries.iter().all(|(uti, value)| {
            let name = NSString::from_str(uti);
            let text = NSString::from_str(value);
            alone(|| self.inner.setString_forType(&text, &name))
        })
    }
}

pub fn change_count_from_any_thread() -> i64 {
    Pasteboard::general_from_any_thread().change_count()
}

pub fn resolved_file_url(url: &str) -> Option<String> {
    let parsed = NSURL::URLWithString(&NSString::from_str(url))?;
    if !parsed.isFileURL() {
        return None;
    }
    let path = parsed.filePathURL()?.absoluteString()?;
    Some(path.to_string())
}

#[cfg(test)]
#[path = "pasteboard_test.rs"]
mod tests;
