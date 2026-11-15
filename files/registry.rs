//! Windows registry read helpers for Hitmanpro Alert.

pub const APP_KEY: &str = "Software\\Hitmanpro\\Hitmanpro Alert";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hitmanpro Alert";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hitmanpro Alert") },
        RegValue { name: "Version",     value: String::from("v1.7.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hitmanpro Alert") },
        RegValue { name: "Publisher",       value: String::from("Hitmanpro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hitmanpro Alert\\uninstall.exe\"") },
    ]
}
