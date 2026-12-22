//! Windows registry read helpers for Exponential Audio Excalibur.

pub const APP_KEY: &str = "Software\\Exponential\\Exponential Audio Excalibur";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exponential Audio Excalibur";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exponential Audio Excalibur") },
        RegValue { name: "Version",     value: String::from("v2.3.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exponential Audio Excalibur") },
        RegValue { name: "Publisher",       value: String::from("Exponential") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exponential Audio Excalibur\\uninstall.exe\"") },
    ]
}
