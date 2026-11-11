//! Windows registry read helpers for Special K Mod.

pub const APP_KEY: &str = "Software\\Special\\Special K Mod";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Special K Mod";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Special K Mod") },
        RegValue { name: "Version",     value: String::from("v4.9.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Special K Mod") },
        RegValue { name: "Publisher",       value: String::from("Special") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Special K Mod\\uninstall.exe\"") },
    ]
}
