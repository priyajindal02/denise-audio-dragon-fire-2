//! Windows registry read helpers for Denise Audio Dragon Fire 2.

pub const APP_KEY: &str = "Software\\Denise\\Denise Audio Dragon Fire 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Denise Audio Dragon Fire 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Denise Audio Dragon Fire 2") },
        RegValue { name: "Version",     value: String::from("v4.1.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Denise Audio Dragon Fire 2") },
        RegValue { name: "Publisher",       value: String::from("Denise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Denise Audio Dragon Fire 2\\uninstall.exe\"") },
    ]
}
