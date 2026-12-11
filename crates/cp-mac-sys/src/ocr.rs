use cp_core::ocr_lines::{self, Area, Line, Script};
use objc2::AllocAnyThread;
use objc2::rc::Retained;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSLocale, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};

pub const PATIENCE: std::time::Duration = std::time::Duration::from_secs(8);
static READING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const LEVEL: VNRequestTextRecognitionLevel = VNRequestTextRecognitionLevel::Accurate;
const CHINESE: [&str; 2] = ["zh-Hans", "zh-Hant"];
const BESIDE_CJK: &str = "en-US";
const NOT_CJK: &[Script] = &[
    Script::Latin,
    Script::Cyrillic,
    Script::Greek,
    Script::Arabic,
    Script::Hebrew,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Chinese,
    Japanese,
    Korean,
    Other,
}

impl Family {
    fn of(tag: &str) -> Self {
        match primary(tag).as_str() {
            "zh" | "yue" => Self::Chinese,
            "ja" => Self::Japanese,
            "ko" => Self::Korean,
            _ => Self::Other,
        }
    }

    fn own(self) -> &'static [Script] {
        match self {
            Self::Chinese => &[Script::Han],
            Self::Japanese => &[Script::Han, Script::Kana],
            Self::Korean => &[Script::Hangul, Script::Han],
            Self::Other => NOT_CJK,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pass {
    pub languages: Vec<String>,
    pub own: &'static [Script],
}

fn primary(tag: &str) -> String {
    tag.split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn han_script(tag: &str) -> &'static str {
    let lower = tag.to_ascii_lowercase().replace('_', "-");
    let parts: Vec<&str> = lower.split('-').collect();
    if parts.contains(&"hant") || parts.iter().any(|p| matches!(*p, "tw" | "hk" | "mo")) {
        "hant"
    } else {
        "hans"
    }
}

pub(crate) fn matched(tag: &str, supported: &[String]) -> Option<String> {
    if let Some(same) = supported.iter().find(|s| s.eq_ignore_ascii_case(tag)) {
        return Some(same.clone());
    }
    let language = primary(tag);
    if language.is_empty() {
        return None;
    }
    let mut alike = supported.iter().filter(|s| primary(s) == language);
    if Family::of(tag) == Family::Chinese {
        let script = han_script(tag);
        return alike.find(|s| han_script(s) == script).cloned();
    }
    alike.next().cloned()
}

pub(crate) fn passes(preferred: &[String], supported: &[String]) -> Vec<Pass> {
    if supported.is_empty() {
        return vec![Pass {
            languages: Vec::new(),
            own: NOT_CJK,
        }];
    }
    let mut grouped: Vec<(Family, Vec<String>)> = Vec::new();
    for tag in preferred {
        if let Some(language) = matched(tag, supported) {
            grouping(&mut grouped, Family::of(&language), language);
        }
    }
    if !grouped.iter().any(|(f, _)| *f == Family::Chinese) {
        for chinese in CHINESE {
            if let Some(language) = matched(chinese, supported) {
                grouping(&mut grouped, Family::Chinese, language);
            }
        }
    }
    let beside = matched(BESIDE_CJK, supported);
    let mut found: Vec<Pass> = grouped
        .into_iter()
        .map(|(family, mut languages)| {
            if family != Family::Other
                && let Some(english) = &beside
                && !languages.contains(english)
            {
                languages.push(english.clone());
            }
            Pass {
                languages,
                own: family.own(),
            }
        })
        .collect();
    if found.is_empty() {
        found.push(Pass {
            languages: Vec::new(),
            own: NOT_CJK,
        });
    }
    found
}

fn grouping(grouped: &mut Vec<(Family, Vec<String>)>, family: Family, language: String) {
    match grouped.iter_mut().find(|(f, _)| *f == family) {
        Some((_, languages)) if !languages.contains(&language) => languages.push(language),
        Some(_) => {}
        None => grouped.push((family, vec![language])),
    }
}

fn strings(array: &NSArray<NSString>) -> Vec<String> {
    array.iter().map(|s| s.to_string()).collect()
}

fn request_for(languages: &[String]) -> Retained<VNRecognizeTextRequest> {
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(LEVEL);
    request.setUsesLanguageCorrection(false);
    if !languages.is_empty() {
        let names: Vec<Retained<NSString>> =
            languages.iter().map(|l| NSString::from_str(l)).collect();
        request.setRecognitionLanguages(&NSArray::from_retained_slice(&names));
    }
    request
}

fn supported_languages() -> Vec<String> {
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(LEVEL);
    match unsafe { request.supportedRecognitionLanguagesAndReturnError() } {
        Ok(languages) => strings(&languages),
        Err(_) => Vec::new(),
    }
}

fn lines_of(request: &VNRecognizeTextRequest) -> Vec<Line> {
    let Some(results) = request.results() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for observation in results.iter() {
        let candidates = observation.topCandidates(1);
        let Some(best) = candidates.iter().next() else {
            continue;
        };
        let text = best.string().to_string();
        if text.trim().is_empty() {
            continue;
        }
        let rect = unsafe { observation.boundingBox() };
        let (x, y) = (rect.origin.x as f32, rect.origin.y as f32);
        let (w, h) = (rect.size.width as f32, rect.size.height as f32);
        lines.push(Line {
            text,
            area: Area {
                left: x,
                top: 1.0 - (y + h),
                right: x + w,
                bottom: 1.0 - y,
            },
        });
    }
    lines
}

fn read(bytes: &[u8]) -> Option<Vec<Line>> {
    let data = NSData::with_bytes(bytes);
    let options = NSDictionary::new();
    let handler = VNImageRequestHandler::initWithData_options(
        VNImageRequestHandler::alloc(),
        &data,
        &options,
    );

    let preferred = strings(&NSLocale::preferredLanguages());
    let plan = passes(&preferred, &supported_languages());
    if let Some(lines) = performed(&handler, &plan) {
        return Some(lines);
    }
    if plan.len() < 2 {
        return None;
    }
    performed(&handler, &plan[..1])
}

fn performed(handler: &VNImageRequestHandler, plan: &[Pass]) -> Option<Vec<Line>> {
    let requests: Vec<Retained<VNRecognizeTextRequest>> = plan
        .iter()
        .map(|pass| request_for(&pass.languages))
        .collect();
    let asked: Vec<&VNRequest> = requests.iter().map(|r| r.as_ref()).collect();
    if handler
        .performRequests_error(&NSArray::from_slice(&asked))
        .is_err()
    {
        return None;
    }

    let mut read = plan.iter().zip(&requests);
    let (_, first) = read.next()?;
    let mut lines = lines_of(first);
    for (pass, request) in read {
        lines = ocr_lines::merged(lines, lines_of(request), pass.own);
    }
    Some(lines)
}

fn read_within(bytes: &[u8]) -> Option<Vec<Line>> {
    let owned = bytes.to_vec();
    cp_core::reading::alone_within(&READING, PATIENCE, move || read(&owned))
}

pub fn text_in_image(bytes: &[u8]) -> Option<Vec<String>> {
    Some(
        read_within(bytes)?
            .into_iter()
            .map(|line| line.text)
            .collect(),
    )
}

pub fn searchable_text(bytes: &[u8]) -> Option<String> {
    ocr_lines::text_of(&read_within(bytes)?)
}

#[cfg(test)]
#[path = "ocr_test.rs"]
mod tests;
