use reqwest::blocking::Client;
use serde_json::Value;
use std::time::Duration;

pub const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/k4rtzzy/RYandexMusic/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/k4rtzzy/RYandexMusic/releases/latest";

#[derive(Debug, Clone)]
pub enum UpdateCheckResult {
    UpToDate(String),
    UpdateAvailable { tag: String, url: String },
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

    if tag.is_empty() {
        return UpdateCheckResult::Error("Пустой tag_name".to_string());
    }

    let remote = tag.trim_start_matches('v');
    let local = current_version.trim_start_matches('v');
    if is_newer_semver(remote, local) {
        UpdateCheckResult::UpdateAvailable { tag, url }
    } else {
        UpdateCheckResult::UpToDate(tag)
    }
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
