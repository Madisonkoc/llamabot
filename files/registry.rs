//! Windows registry read helpers for Llamabot.

pub const APP_KEY: &str = "Software\\Llamabot\\Llamabot";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llamabot";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llamabot") },
        RegValue { name: "Version",     value: String::from("v2.3.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llamabot") },
        RegValue { name: "Publisher",       value: String::from("Llamabot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llamabot\\uninstall.exe\"") },
    ]
}
