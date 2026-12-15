#[cfg(any(target_os = "macos", test))]
use cp_core::shots::Access;

#[derive(serde::Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Screenshots {
    pub offered: bool,
    pub access: &'static str,
    pub folder: Option<String>,
}

#[tauri::command(async)]
pub fn screenshots() -> Screenshots {
    there::look()
}

#[cfg(any(target_os = "macos", test))]
pub fn looked(folder: Option<&std::path::Path>) -> Screenshots {
    let Some(folder) = folder else {
        return Screenshots {
            offered: true,
            access: Access::Missing.said(),
            folder: None,
        };
    };
    Screenshots {
        offered: true,
        access: Access::of(&std::fs::read_dir(folder)).said(),
        folder: Some(folder.display().to_string()),
    }
}

#[cfg(target_os = "macos")]
mod there {
    use super::Screenshots;

    pub fn look() -> Screenshots {
        super::looked(cp_mac_sys::screenshots::folder().as_deref())
    }
}

#[cfg(not(target_os = "macos"))]
mod there {
    use super::Screenshots;

    pub fn look() -> Screenshots {
        Screenshots {
            offered: false,
            access: "unoffered",
            folder: None,
        }
    }
}

#[cfg(test)]
#[path = "shots_test.rs"]
mod tests;
