//! Windows registry read helpers for Spitfire Audio Albion Solstice.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Audio Albion Solstice";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Audio Albion Solstice";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Audio Albion Solstice") },
        RegValue { name: "Version",     value: String::from("v4.2.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Audio Albion Solstice") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Audio Albion Solstice\\uninstall.exe\"") },
    ]
}
