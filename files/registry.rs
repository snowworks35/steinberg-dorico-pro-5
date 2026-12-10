//! Windows registry read helpers for Steinberg Dorico Pro 5.

pub const APP_KEY: &str = "Software\\Steinberg\\Steinberg Dorico Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steinberg Dorico Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steinberg Dorico Pro 5") },
        RegValue { name: "Version",     value: String::from("v3.5.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steinberg Dorico Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Steinberg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steinberg Dorico Pro 5\\uninstall.exe\"") },
    ]
}
