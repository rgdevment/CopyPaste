use crate::say::Language;
use cp_core::paste::Failure;

pub fn why_not(failure: Failure, language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    match failure {
        Failure::NotForeground | Failure::ForegroundTimeout => crate::say::pick_in(
            language,
            "la ventana no volvió al frente; sigue copiado",
            "the window never came back to the front; still copied",
            "目标窗口未回到前台，内容仍在剪贴板中",
            "目標視窗未回到前台，內容仍在剪貼簿中",
        ),
        Failure::NoKeyboardFocus => crate::say::pick_in(
            language,
            "ahí no había dónde escribir; sigue copiado",
            "there was nowhere to type there; still copied",
            "目标窗口没有输入焦点，内容仍在剪贴板中",
            "目標視窗沒有輸入焦點，內容仍在剪貼簿中",
        ),
        Failure::TargetGone => crate::say::pick_in(
            language,
            "esa ventana ya no está; sigue copiado",
            "that window is gone; still copied",
            "目标窗口已关闭，内容仍在剪贴板中",
            "目標視窗已關閉，內容仍在剪貼簿中",
        ),
        Failure::SendDenied => crate::say::pick_in(
            language,
            denied_es(),
            denied_en(),
            denied_zh(),
            denied_zh_hant(),
        ),
        Failure::InputProtected => crate::say::pick_in(
            language,
            "el sistema protege lo que se escribe; sigue copiado",
            "the system is protecting what is typed; still copied",
            "系统正在保护输入，内容仍在剪贴板中",
            "系統正在保護輸入，內容仍在剪貼簿中",
        ),
        Failure::TargetElevated => crate::say::pick_in(
            language,
            "esa ventana corre como administrador; sigue copiado",
            "that window runs as administrator; still copied",
            "目标窗口以管理员身份运行，内容仍在剪贴板中",
            "目標視窗以管理員身份執行，內容仍在剪貼簿中",
        ),
    }
}

pub fn cannot_open() -> &'static str {
    crate::say::pick(
        "no se pudo abrir: puede que ya no esté ahí",
        "could not open it: it may not be there any more",
        "无法打开，内容可能已不存在",
        "無法打開，內容可能已不存在",
    )
}

pub fn cannot_open_link() -> &'static str {
    crate::say::pick(
        "no se pudo abrir el enlace",
        "that link could not be opened",
        "无法打开链接",
        "無法打開連結",
    )
}

pub fn cannot_name() -> &'static str {
    crate::say::pick(
        "no se pudo guardar el nombre",
        "that name could not be kept",
        "无法保存名称",
        "無法儲存名稱",
    )
}

#[cfg(target_os = "macos")]
const fn denied_es() -> &'static str {
    "falta el permiso de accesibilidad; sigue copiado"
}

#[cfg(target_os = "macos")]
const fn denied_en() -> &'static str {
    "the accessibility permission is missing; still copied"
}

#[cfg(not(target_os = "macos"))]
const fn denied_es() -> &'static str {
    "el sistema no dejó enviar la pulsación; sigue copiado"
}

#[cfg(not(target_os = "macos"))]
const fn denied_en() -> &'static str {
    "the system refused the keystroke; still copied"
}

#[cfg(target_os = "macos")]
const fn denied_zh() -> &'static str {
    "缺少辅助功能权限，内容仍在剪贴板中"
}

#[cfg(not(target_os = "macos"))]
const fn denied_zh() -> &'static str {
    "系统拒绝发送按键，内容仍在剪贴板中"
}

#[cfg(target_os = "macos")]
const fn denied_zh_hant() -> &'static str {
    "缺少輔助使用權限，內容仍在剪貼簿中"
}

#[cfg(not(target_os = "macos"))]
const fn denied_zh_hant() -> &'static str {
    "系統拒絕發送按鍵，內容仍在剪貼簿中"
}

#[cfg(test)]
#[path = "excuse_test.rs"]
mod tests;
