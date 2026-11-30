//! The GitHub adapter (design § 10.2): for each repository binding of a topology, an observation
//! of the repository's visibility, archive state, default branch and that branch's head commit.
//!
//! Requests, all GET to the REST API, sent without a credential:
//!
//! 1. For each owner the bindings name, its repository listing,
//!    `/users/<owner>/repos?per_page=100`, following the `Link` header's `rel="next"` to the end
//!    (at most [`MAX_PAGES`] pages). An owner the API does not know (404 on the first page, as
//!    after the owner's rename) lists nothing, and each of its bindings is looked up.
//! 2. For a binding whose repository the listing does not hold, `/repos/<owner>/<name>`,
//!    following a redirect on the API host (at most [`MAX_REDIRECTS`]): a renamed or transferred
//!    repository answers its old name that way.
//! 3. For each binding, the head commit of the default branch,
//!    `/repos/<owner>/<name>/commits/<branch>` with `Accept: application/vnd.github.sha`.
//!
//! A URL is requested once per run, however many bindings need it, so a recording of the run
//! holds each URL once. Each observation is `exact-api` ([`CONFIDENCE`]); it is attributed
//! `exact` when its repository, as the API names it, is bound to one system, and `ambiguous`
//! when it is bound to several (design § 6.6).
//!
//! A rate-limit response (403 with no requests remaining or a `Retry-After`, or 429), a response
//! with another unexpected status, an unreadable body and a link or redirect off the API host
//! end the run with an [`Error`]; no partial result is returned. So does a request the transport
//! does not complete, such as one over the live transport's timeouts (`crate::http::Live`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;
use topospec_core::model::{BindingKind, EndpointKind, EndpointRef, Topology};
use topospec_core::observe::{
    Assertion, Attribution, Observation, ObservationSet, RepositoryAssertion, Visibility, is_commit,
};

use crate::clock;
use crate::http::{Response, Transport};

/// The adapter's name, as `topospec discover --adapter` takes it.
pub const ADAPTER: &str = "github";

/// The collector named in each observation: this adapter and the version of its crate.
pub const COLLECTOR: &str = concat!("topospec-github@", env!("CARGO_PKG_VERSION"));

/// The confidence of each observation: the API's own record of the repository, read exactly
/// (§ 10.3 names `exact-manifest` for a manifest read the same way). An ambiguous attribution
/// does not lower it: the facts are exact, only their system is not (§ 22 R22).
pub const CONFIDENCE: &str = "exact-api";

/// The base URL of the GitHub REST API.
pub const API: &str = "https://api.github.com";

/// The most pages of one owner's repository listing read.
pub const MAX_PAGES: usize = 100;

/// The most redirects followed for one repository.
pub const MAX_REDIRECTS: usize = 3;

const ACCEPT_JSON: &str = "application/vnd.github+json";
const ACCEPT_SHA: &str = "application/vnd.github.sha";

/// What a run found: the observations, and the repository bindings it did not observe because
/// their locator is not a GitHub repository URL, each with the reason.
#[derive(Debug)]
pub struct Discovery {
    pub observations: ObservationSet,
    pub skipped: Vec<String>,
}

/// Why a run produced no observations. Each message starts with the adapter's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The API refused for its rate limit; `reset` is when it allows requests again, if it said.
    RateLimited { url: String, reset: Option<String> },
    /// No response was read.
    Transport { url: String, message: String },
    /// A response this adapter does not expect at `url`.
    Response { url: String, message: String },
    /// A repository binding names a repository the API does not show.
    NotFound { binding: String, url: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::RateLimited {
                url,
                reset: Some(reset),
            } => write!(
                f,
                "{ADAPTER}: rate limit reached at {url}; it resets at {reset}"
            ),
            Error::RateLimited { url, reset: None } => {
                write!(f, "{ADAPTER}: rate limit reached at {url}")
            }
            Error::Transport { url, message } => {
                write!(f, "{ADAPTER}: no response from {url}: {message}")
            }
            Error::Response { url, message } => {
                write!(f, "{ADAPTER}: unexpected response from {url}: {message}")
            }
            Error::NotFound { binding, url } => write!(
                f,
                "{ADAPTER}: {binding}: no repository at {url} \
                 (missing, or not visible without a credential)"
            ),
        }
    }
}

/// A repository binding this adapter observes.
struct Target<'a> {
    system: &'a str,
    binding: &'a str,
    locator: &'a str,
    owner: String,
    name: String,
}

/// The fields of a repository this adapter reads; [`Repo`] has exactly these.
pub const READ_FIELDS: &[&str] = &[
    "full_name",
    "html_url",
    "visibility",
    "archived",
    "default_branch",
];

/// A response body as a recording keeps it: a repository, or a listing of them, reduced to the
/// [`READ_FIELDS`]; any other body as it is.
pub fn trim_for_recording(body: &[u8]) -> Vec<u8> {
    use serde_json::Value;
    fn trim(repo: &Value) -> Option<Value> {
        let fields = repo.as_object().filter(|o| o.contains_key("full_name"))?;
        let kept = fields
            .iter()
            .filter(|(key, _)| READ_FIELDS.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        Some(Value::Object(kept))
    }
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return body.to_vec();
    };
    let trimmed = match &value {
        Value::Array(repos) => repos
            .iter()
            .map(trim)
            .collect::<Option<Vec<_>>>()
            .map(Value::Array),
        repo => trim(repo),
    };
    match trimmed {
        Some(trimmed) => {
            let mut text = serde_json::to_vec_pretty(&trimmed).expect("a JSON value serializes");
            text.push(b'\n');
            text
        }
        None => body.to_vec(),
    }
}

/// The fields of a repository the API returns that an observation needs.
#[derive(Clone, Deserialize)]
struct Repo {
    full_name: String,
    html_url: String,
    visibility: String,
    archived: bool,
    default_branch: String,
}

/// Observes every repository binding of `topology` through `transport`, at `observed_at`, on
/// the GitHub REST API at [`API`].
pub fn discover(
    topology: &Topology,
    transport: &mut dyn Transport,
    observed_at: &str,
) -> Result<Discovery, Error> {
    discover_at(API, topology, transport, observed_at)
}

/// [`discover`] against a stand-in for the REST API at `api` (a proxy, or a test server): an
/// `https://` base URL with no final `/`. Locators still name `https://github.com/`; links and
/// redirects must stay on `api`.
pub fn discover_at(
    api: &str,
    topology: &Topology,
    transport: &mut dyn Transport,
    observed_at: &str,
) -> Result<Discovery, Error> {
    let mut targets = Vec::new();
    let mut skipped = Vec::new();
    for system in &topology.systems {
        for binding in &system.bindings {
            if binding.kind != BindingKind::Repository {
                continue;
            }
            match parse_locator(&binding.locator) {
                Some((owner, name)) => targets.push(Target {
                    system: &system.id,
                    binding: &binding.id,
                    locator: &binding.locator,
                    owner,
                    name,
                }),
                None => skipped.push(format!(
                    "{}: {} is not a GitHub repository URL",
                    binding.id, binding.locator
                )),
            }
        }
    }

    let transport = &mut Once::new(transport);
    let owners: BTreeSet<String> = targets
        .iter()
        .map(|t| t.owner.to_ascii_lowercase())
        .collect();
    let mut listed: BTreeMap<String, Repo> = BTreeMap::new();
    for owner in &owners {
        for repo in list(transport, api, owner)? {
            listed.insert(repo.full_name.to_ascii_lowercase(), repo);
        }
    }

    let mut repos = Vec::with_capacity(targets.len());
    for target in &targets {
        let key = format!("{}/{}", target.owner, target.name).to_ascii_lowercase();
        repos.push(match listed.get(&key) {
            Some(repo) => repo.clone(),
            None => lookup(transport, api, target)?,
        });
    }
    let mut systems: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (target, repo) in targets.iter().zip(&repos) {
        systems
            .entry(repo.full_name.to_ascii_lowercase())
            .or_default()
            .insert(target.system);
    }

    let mut observations = Vec::new();
    for (target, repo) in targets.iter().zip(repos) {
        let attribution = if systems[&repo.full_name.to_ascii_lowercase()].len() > 1 {
            Attribution::Ambiguous
        } else {
            Attribution::Exact
        };
        let head = head(transport, api, &repo)?;
        let visibility =
            Visibility::from_wire(&repo.visibility).ok_or_else(|| Error::Response {
                url: format!("{api}/repos/{}", repo.full_name),
                message: format!(
                    "visibility {:?} is not public, private or internal",
                    repo.visibility
                ),
            })?;
        observations.push(Observation {
            id: format!("{ADAPTER}:{}", target.binding),
            subject: EndpointRef {
                kind: EndpointKind::System,
                id: target.system.to_string(),
            },
            assertion: Assertion::Repository(RepositoryAssertion {
                binding: target.binding.to_string(),
                locator: target.locator.to_string(),
                repository: repo.full_name.clone(),
                visibility,
                archived: repo.archived,
                default_branch: repo.default_branch.clone(),
            }),
            source: repo.html_url.clone(),
            revision: head,
            collector: COLLECTOR.to_string(),
            observed_at: observed_at.to_string(),
            confidence: CONFIDENCE.to_string(),
            attribution,
            artifact_digest: None,
        });
    }
    let observations = ObservationSet::new(observations).map_err(|refusal| Error::Response {
        url: api.to_string(),
        message: refusal.to_string(),
    })?;
    Ok(Discovery {
        observations,
        skipped,
    })
}

/// `(owner, name)` of a GitHub repository URL, `https://github.com/<owner>/<name>` with an
/// optional `.git` or `/` at its end; `None` for anything else.
fn parse_locator(locator: &str) -> Option<(String, String)> {
    let path = locator.strip_prefix("https://github.com/")?;
    let path = path.strip_suffix('/').unwrap_or(path);
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    (is_owner(owner) && is_name(name)).then(|| (owner.to_string(), name.to_string()))
}

/// A GitHub account name: letters, digits and `-`.
fn is_owner(owner: &str) -> bool {
    !owner.is_empty()
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A GitHub repository name: letters, digits, `.`, `_` and `-`, not `.` or `..`.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// A transport that asks its inner one once per URL and answers a repeat from what it read.
struct Once<'a> {
    inner: &'a mut dyn Transport,
    read: BTreeMap<String, Response>,
}

impl<'a> Once<'a> {
    fn new(inner: &'a mut dyn Transport) -> Self {
        Self {
            inner,
            read: BTreeMap::new(),
        }
    }
}

impl Transport for Once<'_> {
    fn get(&mut self, url: &str, accept: &str) -> Result<Response, String> {
        if let Some(response) = self.read.get(url) {
            return Ok(response.clone());
        }
        let response = self.inner.get(url, accept)?;
        self.read.insert(url.to_string(), response.clone());
        Ok(response)
    }
}

/// Sends one request; a rate-limit response is an error, any other response is returned.
fn send(transport: &mut dyn Transport, url: &str, accept: &str) -> Result<Response, Error> {
    let response = transport
        .get(url, accept)
        .map_err(|message| Error::Transport {
            url: url.to_string(),
            message,
        })?;
    let exhausted = response.header("x-ratelimit-remaining") == Some("0");
    let retry_after = response.header("retry-after").is_some();
    if response.status == 429 || (response.status == 403 && (exhausted || retry_after)) {
        let reset = response
            .header("x-ratelimit-reset")
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(clock::rfc3339);
        return Err(Error::RateLimited {
            url: url.to_string(),
            reset,
        });
    }
    Ok(response)
}

/// Sends one request that must answer 200.
fn send_ok(transport: &mut dyn Transport, url: &str, accept: &str) -> Result<Response, Error> {
    let response = send(transport, url, accept)?;
    if response.status != 200 {
        return Err(status_error(url, response.status));
    }
    Ok(response)
}

fn status_error(url: &str, status: u16) -> Error {
    Error::Response {
        url: url.to_string(),
        message: format!("status {status}"),
    }
}

fn parse_json<T: for<'de> Deserialize<'de>>(url: &str, body: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(body).map_err(|error| Error::Response {
        url: url.to_string(),
        message: error.to_string(),
    })
}

/// `target` resolved against the API: an absolute URL on the API host; anything else is refused.
fn on_api(api: &str, from: &str, target: &str) -> Result<String, Error> {
    if target.starts_with(&format!("{api}/")) {
        Ok(target.to_string())
    } else {
        Err(Error::Response {
            url: from.to_string(),
            message: format!("{target} is not on {api}"),
        })
    }
}

/// The `rel="next"` URL of a `Link` header, if any.
fn next_link(api: &str, url: &str, response: &Response) -> Result<Option<String>, Error> {
    let Some(link) = response.header("link") else {
        return Ok(None);
    };
    for part in link.split(',') {
        let mut pieces = part.split(';');
        let target = pieces.next().unwrap_or("").trim();
        let is_next = pieces.any(|param| {
            let param = param.trim();
            param == "rel=\"next\"" || param == "rel=next"
        });
        if !is_next {
            continue;
        }
        let Some(target) = target
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
        else {
            return Err(Error::Response {
                url: url.to_string(),
                message: format!("malformed link {part:?}"),
            });
        };
        return on_api(api, url, target).map(Some);
    }
    Ok(None)
}

/// Every repository of `owner` the API lists, page by page; none when the API does not know the
/// owner (404 on the first page), so that each binding is looked up on its own.
fn list(transport: &mut dyn Transport, api: &str, owner: &str) -> Result<Vec<Repo>, Error> {
    let mut url = format!("{api}/users/{owner}/repos?per_page=100");
    let mut repos = Vec::new();
    for page in 0..MAX_PAGES {
        let response = send(transport, &url, ACCEPT_JSON)?;
        if response.status == 404 && page == 0 {
            return Ok(Vec::new());
        }
        if response.status != 200 {
            return Err(status_error(&url, response.status));
        }
        let page: Vec<Repo> = parse_json(&url, &response.body)?;
        repos.extend(page);
        match next_link(api, &url, &response)? {
            Some(next) => url = next,
            None => return Ok(repos),
        }
    }
    Err(Error::Response {
        url,
        message: format!("the listing has more than {MAX_PAGES} pages"),
    })
}

/// The repository `target` names, read on its own, following redirects on the API host.
fn lookup(transport: &mut dyn Transport, api: &str, target: &Target<'_>) -> Result<Repo, Error> {
    let first = format!("{api}/repos/{}/{}", target.owner, target.name);
    let mut url = first.clone();
    for _ in 0..=MAX_REDIRECTS {
        let response = send(transport, &url, ACCEPT_JSON)?;
        match response.status {
            200 => return parse_json(&url, &response.body),
            301 | 302 | 307 | 308 => {
                let Some(location) = response.header("location") else {
                    return Err(Error::Response {
                        url,
                        message: format!("status {} without a location", response.status),
                    });
                };
                url = on_api(api, &url, location)?;
            }
            404 => {
                return Err(Error::NotFound {
                    binding: target.binding.to_string(),
                    url: first,
                });
            }
            status => return Err(status_error(&url, status)),
        }
    }
    Err(Error::Response {
        url,
        message: format!("more than {MAX_REDIRECTS} redirects"),
    })
}

/// The head commit of `repo`'s default branch.
fn head(transport: &mut dyn Transport, api: &str, repo: &Repo) -> Result<String, Error> {
    let named = repo
        .full_name
        .split_once('/')
        .is_some_and(|(owner, name)| is_owner(owner) && is_name(name));
    if !named {
        return Err(Error::Response {
            url: api.to_string(),
            message: format!("{:?} is not <owner>/<name>", repo.full_name),
        });
    }
    let branch = &repo.default_branch;
    if branch.is_empty()
        || branch
            .split('/')
            .any(|part| part.is_empty() || part == "..")
    {
        return Err(Error::Response {
            url: format!("{api}/repos/{}", repo.full_name),
            message: format!("{branch:?} is not a branch name"),
        });
    }
    let url = format!(
        "{api}/repos/{}/commits/{}",
        repo.full_name,
        encode_ref(&repo.default_branch)
    );
    let response = send_ok(transport, &url, ACCEPT_SHA)?;
    let text = String::from_utf8_lossy(&response.body).trim().to_string();
    if !is_commit(&text) {
        return Err(Error::Response {
            url,
            message: format!("{text:?} is not a 40-hex commit"),
        });
    }
    Ok(text)
}

/// A branch name for a URL path: bytes other than letters, digits, `.`, `_`, `~`, `-` and `/`
/// percent-encoded.
fn encode_ref(branch: &str) -> String {
    let mut out = String::new();
    for byte in branch.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'~' | b'-' | b'/') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
