#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    Unstarted,
    HistoryReplaced,
    HistoryUnopened,
    Undrawn,
    Unwatched,
    Unemptied,
    ClipboardDenied,
    Stopped,
    Unsteady,
    Unanswering,
    Unreachable,
}

pub const ALL: [Trouble; 11] = [
    Trouble::Unstarted,
    Trouble::HistoryReplaced,
    Trouble::HistoryUnopened,
    Trouble::Undrawn,
    Trouble::Unwatched,
    Trouble::Unemptied,
    Trouble::ClipboardDenied,
    Trouble::Stopped,
    Trouble::Unsteady,
    Trouble::Unanswering,
    Trouble::Unreachable,
];

impl Trouble {
    pub fn still_keeping(self) -> bool {
        matches!(self, Self::HistoryReplaced | Self::Unemptied)
    }

    pub fn key(self) -> &'static str {
        match self {
            Trouble::Unstarted => "unstarted",
            Trouble::HistoryReplaced => "history-replaced",
            Trouble::HistoryUnopened => "history-unopened",
            Trouble::Undrawn => "undrawn",
            Trouble::Unwatched => "unwatched",
            Trouble::Unemptied => "unemptied",
            Trouble::ClipboardDenied => "clipboard-denied",
            Trouble::Stopped => "stopped",
            Trouble::Unsteady => "unsteady",
            Trouble::Unanswering => "unanswering",
            Trouble::Unreachable => "unreachable",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        ALL.into_iter().find(|one| one.key() == key.trim())
    }

    pub fn worded_in(self, language: crate::language::Language) -> &'static str {
        match language {
            crate::language::Language::Spanish => self.worded(true),
            crate::language::Language::English => self.worded(false),
            crate::language::Language::TraditionalChinese => match self {
                Self::Unstarted => "面板無法啟動",
                Self::HistoryReplaced => "歷史紀錄已損壞，已建立新的歷史紀錄",
                Self::HistoryUnopened => "無法打開歷史紀錄",
                Self::Undrawn => "無法繪製面板",
                Self::Unwatched => "剪貼簿監聽未執行",
                Self::Unemptied => "無法清空歷史紀錄",
                Self::ClipboardDenied => "系統不允許 CoPanda 讀取剪貼簿",
                Self::Stopped => "面板已停止監聽剪貼簿",
                Self::Unsteady => "面板無法保持執行，請重啟 CoPanda",
                Self::Unanswering => "面板沒有回應",
                Self::Unreachable => "無法存取歷史紀錄所在的資料夾，恢復可用後會自動繼續",
            },
            crate::language::Language::Chinese => match self {
                Self::Unstarted => "面板无法启动",
                Self::HistoryReplaced => "历史记录已损坏，已创建新的历史记录",
                Self::HistoryUnopened => "无法打开历史记录",
                Self::Undrawn => "无法绘制面板",
                Self::Unwatched => "剪贴板监听未运行",
                Self::Unemptied => "无法清空历史记录",
                Self::ClipboardDenied => "系统不允许 CoPanda 读取剪贴板",
                Self::Stopped => "面板已停止监听剪贴板",
                Self::Unsteady => "面板无法保持运行，请重启 CoPanda",
                Self::Unanswering => "面板没有响应",
                Self::Unreachable => "无法访问历史记录所在的文件夹，恢复可用后会自动继续",
            },
        }
    }

    pub fn worded(self, spanish: bool) -> &'static str {
        let [es, en] = match self {
            Trouble::Unstarted => ["el panel no pudo arrancar", "the panel could not start"],
            Trouble::HistoryReplaced => [
                "el historial estaba dañado y se empezó uno nuevo",
                "the history was damaged and a new one was started",
            ],
            Trouble::HistoryUnopened => [
                "no se pudo abrir el historial",
                "the history could not be opened",
            ],
            Trouble::Undrawn => [
                "no se pudo dibujar el panel",
                "the panel could not be drawn",
            ],
            Trouble::Unwatched => [
                "nada está vigilando el portapapeles",
                "nothing is watching the clipboard",
            ],
            Trouble::Unemptied => [
                "no se pudo vaciar el historial",
                "the history could not be emptied",
            ],
            Trouble::ClipboardDenied => [
                "el sistema no deja que CoPanda lea el portapapeles",
                "the system does not let CoPanda read the clipboard",
            ],
            Trouble::Stopped => [
                "el panel dejó de vigilar el portapapeles",
                "the panel stopped watching the clipboard",
            ],
            Trouble::Unsteady => [
                "el panel no se mantiene abierto; reinicia CoPanda",
                "the panel will not stay up; restart CoPanda",
            ],
            Trouble::Unanswering => ["el panel no responde", "the panel is not answering"],
            Trouble::Unreachable => [
                "la carpeta del historial no está disponible",
                "the folder the history lives in cannot be reached",
            ],
        };
        if spanish { es } else { en }
    }
}

#[cfg(test)]
#[path = "trouble_test.rs"]
mod tests;
