//! Windows registry read helpers for Hashicorp Vault.

pub const APP_KEY: &str = "Software\\Hashicorp\\Hashicorp Vault";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hashicorp Vault";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hashicorp Vault") },
        RegValue { name: "Version",     value: String::from("v2.8.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hashicorp Vault") },
        RegValue { name: "Publisher",       value: String::from("Hashicorp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hashicorp Vault\\uninstall.exe\"") },
    ]
}
