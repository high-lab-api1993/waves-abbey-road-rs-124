//! Windows registry read helpers for Waves Abbey Road Rs 124.

pub const APP_KEY: &str = "Software\\Waves\\Waves Abbey Road Rs 124";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Abbey Road Rs 124";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Abbey Road Rs 124") },
        RegValue { name: "Version",     value: String::from("v4.6.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Abbey Road Rs 124") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Abbey Road Rs 124\\uninstall.exe\"") },
    ]
}
