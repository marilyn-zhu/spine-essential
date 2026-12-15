//! Windows registry read helpers for Spine Essential.

pub const APP_KEY: &str = "Software\\Spine\\Spine Essential";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spine Essential";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spine Essential") },
        RegValue { name: "Version",     value: String::from("v2.5.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spine Essential") },
        RegValue { name: "Publisher",       value: String::from("Spine") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spine Essential\\uninstall.exe\"") },
    ]
}
