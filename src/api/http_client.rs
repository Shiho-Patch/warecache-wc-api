use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, Ordering};
use reqwest;
use chrono::{DateTime, Utc};

const MAX_RETRIES: u32 = 3;
const DEFAULT_RETRY_DELAY: Duration = Duration::from_secs(1);

static TRACE_CHECKED: AtomicBool = AtomicBool::new(false);
static TRACE_ENABLED: AtomicBool = AtomicBool::new(false);

fn is_trace_enabled() -> bool {
    if !TRACE_CHECKED.load(Ordering::Relaxed) {
        let enabled = std::env::var("WC_API_TRACE").map(|v| v == "1").unwrap_or(false);
        TRACE_ENABLED.store(enabled, Ordering::Relaxed);
        TRACE_CHECKED.store(true, Ordering::Relaxed);
    }
    TRACE_ENABLED.load(Ordering::Relaxed)
}

pub fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Duration {
    headers.get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .map(|s| {
            // Try parsing as seconds first
            if let Ok(secs) = s.parse::<u64>() {
                Duration::from_secs(secs)
            } else {
                // Try HTTP-date format (RFC 2822)
                if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
                    let now = Utc::now();
                    let target = dt.with_timezone(&Utc);
                    let diff = target.signed_duration_since(now);
                    if diff.num_seconds() > 0 {
                        Duration::from_secs(diff.num_seconds() as u64)
                    } else {
                        DEFAULT_RETRY_DELAY
                    }
                } else {
                    DEFAULT_RETRY_DELAY
                }
            }
        })
        .unwrap_or(DEFAULT_RETRY_DELAY)
}

pub fn with_retry<F>(f: F) -> Result<reqwest::blocking::Response, String>
where
    F: Fn() -> Result<reqwest::blocking::Response, reqwest::Error>,
{
    let trace = is_trace_enabled();
    for _attempt in 0..MAX_RETRIES {
        let start = if trace { Some(Instant::now()) } else { None };
        match f() {
            Ok(response) => {
                if trace {
                    let elapsed = start.unwrap().elapsed();
                    let method = response.url().path().to_string();
                    let status = response.status().as_u16();
                    eprintln!("[wc-api trace] {} {:>3} {:>6}ms", method, status, elapsed.as_millis());
                }
                if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
                    let delay = parse_retry_after(response.headers());
                    std::thread::sleep(delay);
                    continue;
                }
                return Ok(response);
            }
            Err(e) => {
                if trace {
                    let elapsed = start.unwrap().elapsed();
                    eprintln!("[wc-api trace] CONNECT_ERR {:>6}ms {}", elapsed.as_millis(), e);
                }
                return Err(format!("Error with connecting to server: {}", e));
            }
        }
    }
    Err(String::from("Rate limited: max retries exhausted"))
}


#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderMap;

    #[test]
    fn test_parse_retry_after_seconds() {
        let mut headers = HeaderMap::new();
        headers.insert(reqwest::header::RETRY_AFTER, "2".parse().unwrap());
        let duration = parse_retry_after(&headers);
        assert_eq!(duration, Duration::from_secs(2));
    }

    #[test]
    fn test_parse_retry_after_missing() {
        let headers = HeaderMap::new();
        let duration = parse_retry_after(&headers);
        assert_eq!(duration, Duration::from_secs(1));
    }

    #[test]
    fn test_parse_retry_after_invalid() {
        let mut headers = HeaderMap::new();
        headers.insert(reqwest::header::RETRY_AFTER, "garbage".parse().unwrap());
        let duration = parse_retry_after(&headers);
        assert_eq!(duration, Duration::from_secs(1));
    }

    #[test]
    fn test_with_retry_immediate_success() {
        let mut server = mockito::Server::new();
        let mock = server.mock("GET", "/ok")
            .with_status(200)
            .with_body("ok")
            .expect_at_least(1)
            .create();

        let url = format!("{}/ok", server.url());
        let result = with_retry(|| {
            reqwest::blocking::Client::new()
                .get(&url)
                .send()
        });

        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), reqwest::StatusCode::OK);
        mock.assert();
    }

    #[test]
    fn test_with_retry_429_then_success() {
        let mut server = mockito::Server::new();

        // First call returns 429 with short Retry-After
        let mock_429 = server.mock("GET", "/retry")
            .with_status(429)
            .with_header("Retry-After", "0")
            .expect(1)
            .create();

        // Second call returns 200
        let mock_200 = server.mock("GET", "/retry")
            .with_status(200)
            .with_body("ok")
            .expect(1)
            .create();

        let url = format!("{}/retry", server.url());
        let result = with_retry(|| {
            reqwest::blocking::Client::new()
                .get(&url)
                .send()
        });

        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), reqwest::StatusCode::OK);
        mock_429.assert();
        mock_200.assert();
    }

    #[test]
    fn test_with_retry_exhausted() {
        let mut server = mockito::Server::new();

        let mock = server.mock("GET", "/always429")
            .with_status(429)
            .with_header("Retry-After", "0")
            .expect(3)
            .create();

        let url = format!("{}/always429", server.url());
        let result = with_retry(|| {
            reqwest::blocking::Client::new()
                .get(&url)
                .send()
        });

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Rate limited"));
        mock.assert();
    }
}
