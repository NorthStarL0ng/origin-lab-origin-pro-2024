//! Windows registry read helpers for Origin Lab Origin Pro 2024.

pub const APP_KEY: &str = "Software\\Origin\\Origin Lab Origin Pro 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Origin Lab Origin Pro 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Origin Lab Origin Pro 2024") },
        RegValue { name: "Version",     value: String::from("v4.0.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Origin Lab Origin Pro 2024") },
        RegValue { name: "Publisher",       value: String::from("Origin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Origin Lab Origin Pro 2024\\uninstall.exe\"") },
    ]
}
