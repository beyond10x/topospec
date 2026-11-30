//! HTTP GET for adapters: a live transport over HTTPS that can record what it reads, and a
//! replay of such a recording that makes no network request.
//!
//! A recording is a directory holding `responses.json` and one file per response body, named by
//! the order of the requests:
//!
//! ```text
//! {
//!   "recorded_at": "2026-11-30T12:00:00Z",
//!   "responses": [
//!     {"url": "https://api.github.com/…", "status": 200, "headers": {"link": "…"}, "body": "01.json"}
//!   ]
//! }
//! ```
//!
//! A recording keeps only the headers an adapter reads ([`KEPT_HEADERS`]) and, of each body, what
//! the adapter's trim keeps (`Live::recording`); nothing of the request is kept, so no credential
//! can reach it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use topospec_core::observe::is_timestamp;

/// The response headers an adapter reads, and so the only ones a recording keeps.
pub const KEPT_HEADERS: &[&str] = &[
    "link",
    "location",
    "retry-after",
    "x-ratelimit-limit",
    "x-ratelimit-remaining",
    "x-ratelimit-reset",
];

/// The most bytes of one response body read; a longer body is an error.
pub const MAX_BODY_BYTES: u64 = 16 * 1024 * 1024;

/// The most responses one recording holds.
pub const MAX_RECORDED: usize = 10_000;

/// The longest a live request may take to connect, the TLS handshake included.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest one live request may take from its start to the last byte of its body.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// One HTTP response: its status, the headers an adapter reads (names in lowercase) and its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Response {
    /// The value of the header `name` (lowercase), if the response has it.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

/// Sends a GET request and returns the response, whatever its status; `Err` only when no
/// response was read.
pub trait Transport {
    fn get(&mut self, url: &str, accept: &str) -> Result<Response, String>;
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    recorded_at: String,
    responses: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    url: String,
    status: u16,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    body: Option<String>,
}

const INDEX: &str = "responses.json";

/// A recording read back: each URL answers with its recorded response; any other URL is an error.
pub struct Replay {
    recorded_at: String,
    responses: BTreeMap<String, Response>,
}

impl Replay {
    /// Reads the recording in `dir`.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let index_path = dir.join(INDEX);
        let text = std::fs::read_to_string(&index_path)
            .map_err(|error| format!("cannot read {}: {error}", index_path.display()))?;
        let index = read_index(&text)
            .map_err(|(path, message)| format!("{}: {path}: {message}", index_path.display()))?;
        if index.responses.len() > MAX_RECORDED {
            return Err(format!(
                "{}: $.responses: over {MAX_RECORDED} responses",
                index_path.display()
            ));
        }
        let mut responses = BTreeMap::new();
        for (position, entry) in index.responses.into_iter().enumerate() {
            let body = match &entry.body {
                None => Vec::new(),
                Some(name) => {
                    if !is_plain_name(name) {
                        return Err(format!(
                            "{}: $.responses[{position}].body: {name:?} is not a plain file name",
                            index_path.display()
                        ));
                    }
                    let path = dir.join(name);
                    let meta = std::fs::metadata(&path)
                        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
                    if meta.len() > MAX_BODY_BYTES {
                        return Err(format!("{}: over {MAX_BODY_BYTES} bytes", path.display()));
                    }
                    std::fs::read(&path)
                        .map_err(|error| format!("cannot read {}: {error}", path.display()))?
                }
            };
            let headers = entry
                .headers
                .into_iter()
                .map(|(name, value)| (name.to_ascii_lowercase(), value))
                .collect();
            let response = Response {
                status: entry.status,
                headers,
                body,
            };
            if responses.insert(entry.url.clone(), response).is_some() {
                return Err(format!(
                    "{}: $.responses[{position}].url: {} is recorded twice",
                    index_path.display(),
                    entry.url
                ));
            }
        }
        Ok(Self {
            recorded_at: index.recorded_at,
            responses,
        })
    }

    /// When the recording was made.
    pub fn recorded_at(&self) -> &str {
        &self.recorded_at
    }
}

/// The index of a recording, or the JSON path of what is wrong in it and why: an unknown or
/// missing key, a value of the wrong type, a `recorded_at` that is not a UTC time.
fn read_index(text: &str) -> Result<Index, (String, String)> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Top {
        recorded_at: Option<serde_json::Value>,
        responses: Vec<serde_json::Value>,
    }
    let top: Top =
        serde_json::from_str(text).map_err(|error| ("$".to_string(), error.to_string()))?;
    let recorded_at = match top.recorded_at {
        Some(serde_json::Value::String(time)) if is_timestamp(&time) => time,
        Some(other) => {
            return Err((
                "$.recorded_at".to_string(),
                format!("{other} is not a UTC time YYYY-MM-DDTHH:MM:SSZ"),
            ));
        }
        None => return Err(("$.recorded_at".to_string(), "is missing".to_string())),
    };
    let mut responses = Vec::with_capacity(top.responses.len());
    for (position, entry) in top.responses.into_iter().enumerate() {
        responses.push(
            serde_json::from_value(entry)
                .map_err(|error| (format!("$.responses[{position}]"), error.to_string()))?,
        );
    }
    Ok(Index {
        recorded_at,
        responses,
    })
}

/// A file name with no directory part: not empty, not `.` or `..`, no `/` or `\`.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

impl Transport for Replay {
    fn get(&mut self, url: &str, _accept: &str) -> Result<Response, String> {
        self.responses
            .get(url)
            .cloned()
            .ok_or_else(|| format!("no recorded response for {url}"))
    }
}

/// What a recording keeps of a response body: the adapter's reduction of it to what it reads.
pub type Trim = fn(&[u8]) -> Vec<u8>;

/// GET over HTTPS with no credential; with a recording directory, keeps each response to write
/// it there. Redirects are not followed here: the adapter follows them, so a replay sees them.
///
/// Each request is bounded: connecting, the TLS handshake included, by [`CONNECT_TIMEOUT`], and
/// the whole request, from its start to the last byte of its body, by [`REQUEST_TIMEOUT`]
/// (or the timeout given to [`Live::with_timeout`]). A request over its bound is an error.
pub struct Live {
    agent: ureq::Agent,
    record: Option<(PathBuf, Trim)>,
    recorded: Vec<(String, Response)>,
}

impl Live {
    /// A live transport with the default bounds that records nothing.
    pub fn new() -> Self {
        Self::with_timeout(REQUEST_TIMEOUT)
    }

    /// A live transport whose requests each end within `request`; connecting is bounded by
    /// [`CONNECT_TIMEOUT`] or `request`, whichever is shorter. Records nothing.
    pub fn with_timeout(request: Duration) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .https_only(true)
            .timeout_connect(Some(CONNECT_TIMEOUT.min(request)))
            .timeout_global(Some(request))
            .user_agent(concat!("topospec/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Self {
            agent,
            record: None,
            recorded: Vec::new(),
        }
    }

    /// This transport, keeping each response for [`Live::write_recording`] into `dir`, its body
    /// passed through `trim` (an adapter drops there what it does not read).
    pub fn recording(self, dir: PathBuf, trim: Trim) -> Self {
        Self {
            record: Some((dir, trim)),
            ..self
        }
    }

    /// Writes the responses read so far as a recording made at `recorded_at`, into the
    /// directory given to [`Live::recording`]; does nothing for a transport that records nothing.
    pub fn write_recording(&self, recorded_at: &str) -> Result<(), String> {
        let Some((dir, trim)) = &self.record else {
            return Ok(());
        };
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
        let mut responses = Vec::new();
        for (index, (url, response)) in self.recorded.iter().enumerate() {
            let body = if response.body.is_empty() {
                None
            } else {
                let kept = trim(&response.body);
                let json = matches!(kept.first(), Some(b'{' | b'['));
                let name = format!("{:02}.{}", index + 1, if json { "json" } else { "txt" });
                let path = dir.join(&name);
                std::fs::write(&path, kept)
                    .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
                Some(name)
            };
            responses.push(Entry {
                url: url.clone(),
                status: response.status,
                headers: response.headers.clone(),
                body,
            });
        }
        let index = Index {
            recorded_at: recorded_at.to_string(),
            responses,
        };
        let mut text = serde_json::to_string_pretty(&index).expect("an index serializes");
        text.push('\n');
        let path = dir.join(INDEX);
        std::fs::write(&path, text)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }
}

impl Default for Live {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for Live {
    fn get(&mut self, url: &str, accept: &str) -> Result<Response, String> {
        let mut response = self
            .agent
            .get(url)
            .header("Accept", accept)
            .header("X-GitHub-Api-Version", "2022-11-28")
            .call()
            .map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .filter(|(name, _)| KEPT_HEADERS.contains(&name.as_str()))
            .filter_map(|(name, value)| {
                Some((name.as_str().to_string(), value.to_str().ok()?.to_string()))
            })
            .collect();
        let body = response
            .body_mut()
            .with_config()
            .limit(MAX_BODY_BYTES)
            .read_to_vec()
            .map_err(|error| error.to_string())?;
        let response = Response {
            status,
            headers,
            body,
        };
        if self.record.is_some() {
            self.recorded.push((url.to_string(), response.clone()));
        }
        Ok(response)
    }
}
