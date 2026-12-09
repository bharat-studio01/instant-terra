//! Windows registry read helpers for Instant Terra.

pub const APP_KEY: &str = "Software\\Instant\\Instant Terra";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Instant Terra";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Instant Terra") },
        RegValue { name: "Version",     value: String::from("v3.1.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Instant Terra") },
        RegValue { name: "Publisher",       value: String::from("Instant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Instant Terra\\uninstall.exe\"") },
    ]
}
