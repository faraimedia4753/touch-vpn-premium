//! Windows registry read helpers for Touch Vpn Premium.

pub const APP_KEY: &str = "Software\\Touch\\Touch Vpn Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Touch Vpn Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Touch Vpn Premium") },
        RegValue { name: "Version",     value: String::from("v4.7.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Touch Vpn Premium") },
        RegValue { name: "Publisher",       value: String::from("Touch") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Touch Vpn Premium\\uninstall.exe\"") },
    ]
}
