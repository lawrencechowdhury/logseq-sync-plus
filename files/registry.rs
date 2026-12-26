//! Windows registry read helpers for Logseq Sync Plus.

pub const APP_KEY: &str = "Software\\Logseq\\Logseq Sync Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Logseq Sync Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Logseq Sync Plus") },
        RegValue { name: "Version",     value: String::from("v4.3.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Logseq Sync Plus") },
        RegValue { name: "Publisher",       value: String::from("Logseq") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Logseq Sync Plus\\uninstall.exe\"") },
    ]
}
