use reqwest::blocking::Client;
use serde_json::Value;
use std::fs;
use std::process::Command;
use std::time::Duration;

pub const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/k4rtzzy/RYandexMusic/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/k4rtzzy/RYandexMusic/releases/latest";
pub const WINDOWS_ASSET_NAME: &str = "RYandexMusic-Setup.exe";

#[derive(Debug, Clone)]
pub enum UpdateCheckResult {
    UpToDate(String),
    UpdateAvailable {
        tag: String,
        url: String,
        asset_url: Option<String>,
    },
    Error(String),
}

pub fn check_latest_release(current_version: &str) -> UpdateCheckResult {
    let Ok(client) = Client::builder()
        .user_agent("RYandexMusic")
        .timeout(Duration::from_secs(10))
        .build()
    else {
        return UpdateCheckResult::Error("Ошибка HTTP-клиента".to_string());
    };

    let resp = match client.get(LATEST_RELEASE_API).send() {
        Ok(r) => r,
        Err(_) => return UpdateCheckResult::Error("Нет связи с GitHub".to_string()),
    };
    if !resp.status().is_success() {
        return UpdateCheckResult::Error(format!("HTTP {}", resp.status()));
    }
    let Ok(body) = resp.json::<Value>() else {
        return UpdateCheckResult::Error("Ошибка чтения ответа GitHub".to_string());
    };
    let tag = body
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let url = body
        .get("html_url")
        .and_then(Value::as_str)
        .unwrap_or(RELEASES_PAGE_URL)
        .to_string();
    let asset_url = body
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter().find_map(|a| {
                let name = a.get("name").and_then(Value::as_str)?;
                if name.eq_ignore_ascii_case(WINDOWS_ASSET_NAME) {
                    a.get("browser_download_url")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                } else {
                    None
                }
            })
        });

    if tag.is_empty() {
        return UpdateCheckResult::Error("Пустой tag_name".to_string());
    }

    let remote = tag.trim_start_matches('v');
    let local = current_version.trim_start_matches('v');
    if is_newer_semver(remote, local) {
        UpdateCheckResult::UpdateAvailable {
            tag,
            url,
            asset_url,
        }
    } else {
        UpdateCheckResult::UpToDate(tag)
    }
}

/// Downloads `RYandexMusic-Setup.exe` to %TEMP% and launches it with `--update`.
#[cfg(target_os = "windows")]
pub fn download_and_install_update(asset_url: &str) -> Result<(), String> {
    let client = Client::builder()
        .user_agent("RYandexMusic")
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| format!("Ошибка HTTP-клиента: {e}"))?;

    let resp = client
        .get(asset_url)
        .send()
        .map_err(|e| format!("Ошибка загрузки обновления: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {} при загрузке обновления", resp.status()));
    }
    let bytes = resp
        .bytes()
        .map_err(|e| format!("Ошибка чтения файла обновления: {e}"))?;
    if bytes.len() < 100_000 {
        return Err("Скачанный файл обновления повреждён".to_string());
    }

    let tmp_path = std::env::temp_dir().join("RYandexMusic-Setup-update.exe");
    fs::write(&tmp_path, &bytes)
        .map_err(|e| format!("Не удалось сохранить установщик: {e}"))?;

    Command::new(&tmp_path)
        .arg("--update")
        .spawn()
        .map_err(|e| format!("Не удалось запустить установщик: {e}"))?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn download_and_install_update(_asset_url: &str) -> Result<(), String> {
    Err("Автоустановка поддерживается только на Windows".to_string())
}

pub fn is_newer_semver(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut it = s.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
        (
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
        )
    };
    parse(remote) > parse(local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert!(is_newer_semver("0.6.0", "0.5.0"));
        assert!(is_newer_semver("1.0.0", "0.9.9"));
        assert!(!is_newer_semver("0.5.0", "0.5.0"));
        assert!(!is_newer_semver("0.4.9", "0.5.0"));
    }
}
