//! Windows registry read helpers for Spss Statistics 29.

pub const APP_KEY: &str = "Software\\Spss\\Spss Statistics 29";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spss Statistics 29";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spss Statistics 29") },
        RegValue { name: "Version",     value: String::from("v2.8.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spss Statistics 29") },
        RegValue { name: "Publisher",       value: String::from("Spss") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spss Statistics 29\\uninstall.exe\"") },
    ]
}
