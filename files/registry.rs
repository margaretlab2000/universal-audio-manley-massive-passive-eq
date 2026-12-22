//! Windows registry read helpers for Universal Audio Manley Massive Passive Eq.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Manley Massive Passive Eq";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Manley Massive Passive Eq";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Manley Massive Passive Eq") },
        RegValue { name: "Version",     value: String::from("v1.3.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Manley Massive Passive Eq") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Manley Massive Passive Eq\\uninstall.exe\"") },
    ]
}
