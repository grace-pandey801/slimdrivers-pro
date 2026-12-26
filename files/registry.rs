//! Windows registry read helpers for Slimdrivers Pro.

pub const APP_KEY: &str = "Software\\Slimdrivers\\Slimdrivers Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Slimdrivers Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Slimdrivers Pro") },
        RegValue { name: "Version",     value: String::from("v2.4.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Slimdrivers Pro") },
        RegValue { name: "Publisher",       value: String::from("Slimdrivers") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Slimdrivers Pro\\uninstall.exe\"") },
    ]
}
