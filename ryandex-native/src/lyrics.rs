use reqwest::blocking::Client;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time: Duration,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct LyricsData {
    pub lines: Vec<LyricLine>,
    pub synced: bool,
    pub source: String,
}

/// Parses standard LRC timestamps (`[mm:ss.xx]`, `[mm:ss.xxx]`, `[mm:ss]`).
pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw_line in raw.lines() {
        let mut rest = raw_line.trim();
        let mut timestamps = Vec::new();

        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(close_idx) = after_open.find(']') else {
                break;
            };
            let tag = &after_open[..close_idx];
            if let Some(dur) = parse_timestamp(tag) {
                timestamps.push(dur);
                rest = &after_open[close_idx + 1..];
            } else {
                // Metadata tag like [ar:...], [ti:...]
                timestamps.clear();
                break;
            }
        }

        let text = rest.trim();
        if text.is_empty() || timestamps.is_empty() {
            continue;
        }
        for time in timestamps {
            lines.push(LyricLine {
                time,
                text: text.to_string(),
            });
        }
    }

    lines.sort_by_key(|l| l.time);
    lines
}

fn parse_timestamp(tag: &str) -> Option<Duration> {
    let (min_str, sec_part) = tag.split_once(':')?;
    let mins: u64 = min_str.trim().parse().ok()?;
    let (sec_str, frac_ms) = if let Some((s, frac)) = sec_part.split_once('.') {
        let frac_trimmed = frac.trim();
        let ms: u64 = match frac_trimmed.len() {
            1 => frac_trimmed.parse::<u64>().ok()? * 100,
            2 => frac_trimmed.parse::<u64>().ok()? * 10,
            3 => frac_trimmed.parse::<u64>().ok()?,
            _ => frac_trimmed.get(..3)?.parse::<u64>().ok()?,
        };
        (s.trim(), ms)
    } else {
        (sec_part.trim(), 0)
    };
    let secs: u64 = sec_str.parse().ok()?;
    Some(Duration::from_millis(mins * 60_000 + secs * 1000 + frac_ms))
}

pub fn plain_to_lines(raw: &str) -> Vec<LyricLine> {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| LyricLine {
            time: Duration::ZERO,
            text: l.to_string(),
        })
        .collect()
}

/// Fetches live synced lyrics from LRCLIB (exact match -> search fallback).
/// Works even when Yandex Music doesn't supply lyrics for a track.
pub fn fetch_lrclib(artist: &str, title: &str, duration_ms: u64) -> Option<LyricsData> {
    let client = Client::builder()
        .user_agent("RYandexNative/0.2 (https://github.com)")
        .timeout(Duration::from_secs(10))
        .build()
        .ok()?;

    let dur_sec = (duration_ms / 1000).max(1);
    let primary_artist = artist.split(',').next().unwrap_or(artist).trim();

    // 1. Exact lookup
    let get_url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}&duration={dur_sec}",
        urlencoding(primary_artist),
        urlencoding(title)
    );
    if let Ok(resp) = client.get(&get_url).send() {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<Value>() {
                if let Some(parsed) = extract_lrclib_entry(&val, "LRCLIB") {
                    return Some(parsed);
                }
            }
        }
    }

    // 2. Fuzzy search fallback
    let search_url = format!(
        "https://lrclib.net/api/search?q={}",
        urlencoding(&format!("{primary_artist} {title}"))
    );
    if let Ok(resp) = client.get(&search_url).send() {
        if resp.status().is_success() {
            if let Ok(Value::Array(items)) = resp.json::<Value>() {
                // Prefer synced lyrics with closest duration
                let mut best_synced: Option<(u64, LyricsData)> = None;
                let mut best_plain: Option<LyricsData> = None;

                for item in &items {
                    if let Some(data) = extract_lrclib_entry(item, "LRCLIB • поиск") {
                        let item_dur = item
                            .get("duration")
                            .and_then(Value::as_f64)
                            .unwrap_or(dur_sec as f64) as u64;
                        let diff = item_dur.abs_diff(dur_sec);
                        if data.synced {
                            if best_synced.as_ref().map(|(d, _)| diff < *d).unwrap_or(true) {
                                best_synced = Some((diff, data));
                            }
                        } else if best_plain.is_none() {
                            best_plain = Some(data);
                        }
                    }
                }
                if let Some((_, data)) = best_synced {
                    return Some(data);
                }
                if let Some(data) = best_plain {
                    return Some(data);
                }
            }
        }
    }

    None
}

fn extract_lrclib_entry(val: &Value, source: &str) -> Option<LyricsData> {
    if let Some(synced) = val.get("syncedLyrics").and_then(Value::as_str) {
        let lines = parse_lrc(synced);
        if !lines.is_empty() {
            return Some(LyricsData {
                lines,
                synced: true,
                source: format!("{source} • синхр."),
            });
        }
    }
    if let Some(plain) = val.get("plainLyrics").and_then(Value::as_str) {
        let lines = plain_to_lines(plain);
        if !lines.is_empty() {
            return Some(LyricsData {
                lines,
                synced: false,
                source: format!("{source} • текст"),
            });
        }
    }
    None
}

fn urlencoding(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Returns the index of the currently active synced lyric line for `elapsed`.
pub fn active_line_index(lines: &[LyricLine], elapsed: Duration) -> Option<usize> {
    if lines.is_empty() {
        return None;
    }
    let mut active = None;
    for (i, line) in lines.iter().enumerate() {
        if line.time <= elapsed {
            active = Some(i);
        } else {
            break;
        }
    }
    active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_multi_timestamp_lrc() {
        let sample = "[ti:Test]\n[00:10.50]First line\n[00:20.00][01:00.250]Chorus\n";
        let lines = parse_lrc(sample);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].time, Duration::from_millis(10_500));
        assert_eq!(lines[0].text, "First line");
        assert_eq!(lines[1].time, Duration::from_millis(20_000));
        assert_eq!(lines[2].time, Duration::from_millis(60_250));
    }

    #[test]
    fn finds_active_line_for_elapsed_time() {
        let lines = parse_lrc("[00:05.00]A\n[00:12.00]B\n[00:20.00]C");
        assert_eq!(active_line_index(&lines, Duration::from_secs(2)), None);
        assert_eq!(active_line_index(&lines, Duration::from_secs(5)), Some(0));
        assert_eq!(active_line_index(&lines, Duration::from_secs(15)), Some(1));
        assert_eq!(active_line_index(&lines, Duration::from_secs(40)), Some(2));
    }
}
