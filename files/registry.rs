//! Windows registry read helpers for Denise Audio Perfect Plate X.

pub const APP_KEY: &str = "Software\\Denise\\Denise Audio Perfect Plate X";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Denise Audio Perfect Plate X";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Denise Audio Perfect Plate X") },
        RegValue { name: "Version",     value: String::from("v2.1.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Denise Audio Perfect Plate X") },
        RegValue { name: "Publisher",       value: String::from("Denise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Denise Audio Perfect Plate X\\uninstall.exe\"") },
    ]
}
