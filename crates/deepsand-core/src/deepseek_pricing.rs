//! DeepSeek's time-of-day API pricing windows.
//!
//! DeepSeek bills its official API at peak ("surge") rates during two weekday windows in UTC
//! and at half that price otherwise:
//!
//! * 01:00–04:00 UTC, Monday through Friday
//! * 06:00–10:00 UTC, Monday through Friday
//!
//! Weekends and Chinese public holidays are off-peak. The holiday calendar is not tracked
//! here; the window rule is the part that can be decided locally and honestly. The same rule
//! is mirrored in the window for the header badge so the displayed status and the tooltip
//! agree.
//!
//! Only a project whose resolved model API base URL is DeepSeek's own API host is affected:
//! a DeepSeek model served through another provider is billed by that provider.

use serde::Serialize;
use time::OffsetDateTime;

/// The only host whose time-of-day rate card this module describes.
pub const DEEPSEEK_API_HOST: &str = "api.deepseek.com";

/// One recurring peak window, in minutes after UTC midnight, Monday through Friday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepSeekPeakWindow {
    pub start_minute_utc: u16,
    pub end_minute_utc: u16,
}

/// The two peak windows, in UTC minutes. Ends are exclusive: 04:00 UTC is already off-peak.
pub const DEEPSEEK_PEAK_WINDOWS_UTC: [DeepSeekPeakWindow; 2] = [
    DeepSeekPeakWindow {
        start_minute_utc: 1 * 60,
        end_minute_utc: 4 * 60,
    },
    DeepSeekPeakWindow {
        start_minute_utc: 6 * 60,
        end_minute_utc: 10 * 60,
    },
];

/// The recurring peak windows, for a caller that serialises them to the window.
pub fn peak_windows_utc() -> Vec<DeepSeekPeakWindow> {
    DEEPSEEK_PEAK_WINDOWS_UTC.to_vec()
}

/// Whether this resolved API base URL is DeepSeek's own API.
///
/// A path such as `/v1` or `/anthropic` is part of the official API and does not change the
/// host. A different host that merely has DeepSeek in its name is not the official rate card.
pub fn uses_deepseek_api(base_url: &str) -> bool {
    crate::allowlist::host_from_url(base_url)
        .is_some_and(|host| host.eq_ignore_ascii_case(DEEPSEEK_API_HOST))
}

/// Whether DeepSeek's peak pricing applies at this instant.
///
/// The rule is evaluated in UTC because that is how DeepSeek defines it: Monday–Friday only,
/// inside either UTC window. Chinese public holidays are excluded by DeepSeek's rate card but
/// are not represented here.
pub fn deepseek_surge_at(now_ms: i64) -> bool {
    let Ok(instant) = OffsetDateTime::from_unix_timestamp(now_ms.div_euclid(1000)) else {
        return false;
    };
    if instant.weekday().number_days_from_monday() >= 5 {
        return false;
    }
    let minute = u16::from(instant.hour()) * 60 + u16::from(instant.minute());
    DEEPSEEK_PEAK_WINDOWS_UTC
        .iter()
        .any(|window| minute >= window.start_minute_utc && minute < window.end_minute_utc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(iso: &str) -> bool {
        deepseek_surge_at(crate::ms_from_iso(iso).expect("valid timestamp"))
    }

    #[test]
    fn only_deepseeks_own_api_host_uses_this_rate_card() {
        assert!(uses_deepseek_api("https://api.deepseek.com"));
        assert!(uses_deepseek_api("https://api.deepseek.com/"));
        assert!(uses_deepseek_api("https://api.deepseek.com/v1"));
        assert!(uses_deepseek_api("https://api.deepseek.com/anthropic"));
        assert!(uses_deepseek_api("https://API.DEEPSEEK.COM:443/v1"));
        assert!(!uses_deepseek_api("https://api.deepseek.com.evil.example"));
        assert!(!uses_deepseek_api("https://deepseek.com"));
        assert!(!uses_deepseek_api("https://openrouter.ai/api/v1"));
        assert!(!uses_deepseek_api("https://api.openai.com/v1"));
        assert!(!uses_deepseek_api(""));
    }

    #[test]
    fn peak_windows_are_the_published_utc_ranges() {
        assert_eq!(
            peak_windows_utc(),
            vec![
                DeepSeekPeakWindow {
                    start_minute_utc: 60,
                    end_minute_utc: 240
                },
                DeepSeekPeakWindow {
                    start_minute_utc: 360,
                    end_minute_utc: 600
                },
            ]
        );
    }

    #[test]
    fn weekday_peak_windows_include_their_start_and_exclude_their_end() {
        // Monday 2026-12-21, UTC.
        assert!(!at("2026-12-21T00:59:59Z"));
        assert!(at("2026-12-21T01:00:00Z"));
        assert!(at("2026-12-21T03:59:59Z"));
        assert!(!at("2026-12-21T04:00:00Z"));
        assert!(!at("2026-12-21T05:59:59Z"));
        assert!(at("2026-12-21T06:00:00Z"));
        assert!(at("2026-12-21T09:59:59Z"));
        assert!(!at("2026-12-21T10:00:00Z"));
        assert!(!at("2026-12-21T12:00:00Z"));
    }

    #[test]
    fn friday_is_peak_but_the_weekend_is_off_peak() {
        assert!(at("2026-12-25T02:00:00Z"), "Friday");
        assert!(at("2026-12-25T09:30:00Z"), "Friday");
        assert!(!at("2026-12-26T07:00:00Z"), "Saturday");
        assert!(!at("2026-12-27T07:00:00Z"), "Sunday");
    }
}
