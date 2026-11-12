//! Windows registry read helpers for Voicefi Ai Pro.

pub const APP_KEY: &str = "Software\\Voicefi\\Voicefi Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Voicefi Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Voicefi Ai Pro") },
        RegValue { name: "Version",     value: String::from("v4.1.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Voicefi Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Voicefi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Voicefi Ai Pro\\uninstall.exe\"") },
    ]
}
