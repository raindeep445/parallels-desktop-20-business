//! Windows registry read helpers for Parallels Desktop 20 Business.

pub const APP_KEY: &str = "Software\\Parallels\\Parallels Desktop 20 Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Parallels Desktop 20 Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Parallels Desktop 20 Business") },
        RegValue { name: "Version",     value: String::from("v4.4.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Parallels Desktop 20 Business") },
        RegValue { name: "Publisher",       value: String::from("Parallels") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Parallels Desktop 20 Business\\uninstall.exe\"") },
    ]
}
