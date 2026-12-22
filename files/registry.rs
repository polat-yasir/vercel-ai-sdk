//! Windows registry read helpers for Vercel Ai Sdk.

pub const APP_KEY: &str = "Software\\Vercel\\Vercel Ai Sdk";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vercel Ai Sdk";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vercel Ai Sdk") },
        RegValue { name: "Version",     value: String::from("v1.5.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vercel Ai Sdk") },
        RegValue { name: "Publisher",       value: String::from("Vercel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vercel Ai Sdk\\uninstall.exe\"") },
    ]
}
