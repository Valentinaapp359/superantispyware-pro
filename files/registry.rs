//! Windows registry read helpers for Superantispyware Pro.

pub const APP_KEY: &str = "Software\\Superantispyware\\Superantispyware Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Superantispyware Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Superantispyware Pro") },
        RegValue { name: "Version",     value: String::from("v2.1.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Superantispyware Pro") },
        RegValue { name: "Publisher",       value: String::from("Superantispyware") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Superantispyware Pro\\uninstall.exe\"") },
    ]
}
