//! The Cargo adapter (design § 10.2): for each repository the GitHub adapter observed, the
//! dependencies its Cargo manifests declare, read at the commit that observation pinned, and
//! whether each Cargo package binding exists at the commit its locator pins.
//!
//! The adapter reads `Cargo.toml` files as text and parses them; it never runs `cargo`, a build
//! script or anything else of a repository (design § 16). Requests, all GET, sent without a
//! credential:
//!
//! 1. Per repository, its tree at the pinned commit, `/repos/<owner>/<name>/git/trees/<commit>?recursive=1`
//!    on the REST API, for the paths of its manifests and to expand the workspace's member globs.
//! 2. Per manifest read, its text at the commit, `https://raw.githubusercontent.com/<owner>/<name>/<commit>/<path>`:
//!    the root `Cargo.toml`, every workspace member's and every manifest a path dependency of a
//!    manifest read names, as Cargo builds them.
//! 3. Per package binding, the manifest its locator names, at the commit its locator names.
//!
//! Each git or path dependency that maps to exactly one system other than the one whose manifest
//! declares it is an observation: `build_depends_on` for `[dependencies]` and
//! `[build-dependencies]`, `test_depends_on` for `[dev-dependencies]`, with the manifest's path,
//! the key path in it, the source (a root `[patch]` entry's, where one replaces it), the feature
//! and target conditions it is declared under and the blob hash of the manifest. The rest is the
//! coverage section ([`Coverage`]): what maps to no system (`unresolved`), what maps to several
//! (`ambiguous`, design § 6.6), and what was not examined (registry dependencies, counted per
//! manifest, and every dependency behind a condition). The document is `docs/cargo-evidence.md`.
//!
//! A rate-limit response, a response with another unexpected status, a body that is not JSON or
//! TOML where one is read, a tree the API cut short, and a request the transport does not
//! complete end the run with an [`Error`]; no partial result is returned.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use toml::{Table, Value};
use topospec_core::load::MAX_INPUT_BYTES;
use topospec_core::model::{BindingKind, EdgeType, EndpointKind, EndpointRef, Topology};
use topospec_core::observe::{
    Assertion, Attribution, DependencyAssertion, DependencySource, Observation, ObservationSet,
    is_commit,
};

use crate::clock;
use crate::http::{Response, Transport};

/// The adapter's name, as `topospec discover --adapter` takes it.
pub const ADAPTER: &str = "cargo";

/// The collector named in each observation: this adapter and the version of its crate.
pub const COLLECTOR: &str = concat!("topospec-cargo@", env!("CARGO_PKG_VERSION"));

/// The confidence of each observation: one dependency read from one manifest (§ 10.3).
pub const CONFIDENCE: &str = "exact-manifest";

/// The schema of the document [`Evidence::to_json`] writes.
pub const SCHEMA: &str = "topospec-cargo-evidence/0.1";

/// The base URL of the GitHub REST API, for trees.
pub const API: &str = "https://api.github.com";

/// The base URL GitHub serves a file of a repository at a commit from.
pub const RAW: &str = "https://raw.githubusercontent.com";

/// The most manifests one repository's tree may hold; a larger tree ends the run.
pub const MAX_MANIFESTS: usize = 2_000;

/// The top-level keys of a manifest the adapter reads, and so the only ones a recording keeps.
pub const READ_KEYS: &[&str] = &[
    "build-dependencies",
    "build_dependencies",
    "dependencies",
    "dev-dependencies",
    "dev_dependencies",
    "features",
    "package",
    "patch",
    "target",
    "workspace",
];

/// The dependency tables of a manifest, or of one `[target.<cfg>]` table, and the edge each
/// declares.
const DEPENDENCY_TABLES: &[(&str, EdgeType)] = &[
    ("dependencies", EdgeType::BuildDependsOn),
    ("build-dependencies", EdgeType::BuildDependsOn),
    ("build_dependencies", EdgeType::BuildDependsOn),
    ("dev-dependencies", EdgeType::TestDependsOn),
    ("dev_dependencies", EdgeType::TestDependsOn),
];

const ACCEPT_JSON: &str = "application/vnd.github+json";
const ACCEPT_TEXT: &str = "text/plain";
const MANIFEST: &str = "Cargo.toml";
const TRIM_NOTE: &str =
    "# The keys of this Cargo.toml the Cargo adapter reads; the rest is dropped.\n";

/// Why a run produced no evidence. Each message starts with the adapter's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The host refused for its rate limit; `reset` is when it allows requests again, if it said.
    RateLimited { url: String, reset: Option<String> },
    /// No response was read.
    Transport { url: String, message: String },
    /// A response this adapter does not expect at `url`.
    Response { url: String, message: String },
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
        }
    }
}

/// What a run found: the observations, and the coverage of the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub observations: ObservationSet,
    pub coverage: Coverage,
}

/// What the observations cover and what they leave out (design § 10.4 step 4).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// Per repository binding and per repository subpath binding of each system, sorted by
    /// system and binding; a system with neither has one entry without a binding.
    pub systems: Vec<SystemCoverage>,
    /// Per Cargo package binding, sorted by binding ID.
    pub bindings: Vec<BindingCoverage>,
    /// Per declared `build_depends_on` or `test_depends_on` relationship between two systems,
    /// sorted by relationship ID.
    pub relationships: Vec<RelationshipCoverage>,
    /// Git and path dependencies that map to no system.
    pub unresolved: Vec<Listed>,
    /// Git and path dependencies that map to several systems, or are declared in a manifest
    /// that does (§ 6.6).
    pub ambiguous: Vec<Listed>,
    /// Every git or path dependency behind a feature or target condition.
    pub unexamined: Vec<Listed>,
    /// Per manifest that declares registry dependencies, how many in each section; a registry
    /// name is not mapped to a system, so each is unexamined too.
    pub registry: Vec<RegistryCount>,
}

/// How many registry dependencies one manifest declares, per section; an entry of a
/// `[target.<cfg>]` table counts in its section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryCount {
    /// The systems the manifest is attributed to.
    pub systems: Vec<String>,
    /// `<owner>/<name>` of the repository the manifest is in.
    pub repository: String,
    pub path: String,
    pub dependencies: usize,
    pub dev_dependencies: usize,
    pub build_dependencies: usize,
}

/// Whether the manifests of a system's repository were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SystemStatus {
    Observed,
    NotObserved,
}

/// Whether a package binding's manifest names its package at its pinned commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BindingStatus {
    Found,
    BindingNotFound,
}

/// Whether an observation bears out a declared relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RelationshipStatus {
    Observed,
    NotObserved,
}

/// The coverage of one repository binding of a system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemCoverage {
    pub system: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<String>,
    pub status: SystemStatus,
    /// Why the system is not observed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// `<owner>/<name>` of the repository read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// The commit read: the one the GitHub observation of the binding pinned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// The manifests read, sorted.
    pub manifests: Vec<String>,
    /// The manifests of the tree that were not read, with the reason, sorted by path.
    pub unread: Vec<Unread>,
    /// The key path of each `[patch]` entry of the root manifest, sorted; absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<String>,
    /// How many observations, dependencies within the system itself, and entries of each list
    /// of [`Coverage`] the repository's manifests gave this system.
    pub observations: usize,
    pub internal: usize,
    pub unresolved: usize,
    pub ambiguous: usize,
    pub unexamined: usize,
}

/// A manifest of a repository's tree that was not read, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unread {
    pub path: String,
    pub reason: String,
}

/// One package binding, read at the commit its locator pins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingCoverage {
    pub binding: String,
    pub system: String,
    pub status: BindingStatus,
    pub locator: String,
    /// The commit the locator pins, when it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Why the binding is not found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One declared relationship and the observations that bear it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationshipCoverage {
    pub relationship: String,
    #[serde(rename = "type")]
    pub edge_type: String,
    pub source: String,
    pub target: String,
    pub status: RelationshipStatus,
    /// The IDs of the observations of the same type from `source` to `target`, sorted.
    pub observations: Vec<String>,
}

/// One dependency declared in a manifest that is not, or not only, an observation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listed {
    /// The systems the manifest is attributed to; more than one makes the entry ambiguous.
    pub systems: Vec<String>,
    /// `<owner>/<name>` of the repository the manifest is in.
    pub repository: String,
    pub path: String,
    pub locator: String,
    #[serde(rename = "type")]
    pub edge_type: String,
    pub dependency: String,
    pub source: DependencySource,
    pub conditions: Vec<String>,
    /// The key path of the `[patch]` entry that replaces its source, if one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
    /// For an ambiguous entry, the systems the dependency maps to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
    /// For an unexamined entry that is also observed, the observation's ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<String>,
    pub reason: String,
}

#[derive(Serialize)]
struct Out<'a> {
    schema: &'static str,
    observations: &'a [Observation],
    coverage: &'a Coverage,
}

impl Evidence {
    /// The JSON form: two-space indented, keys in the order of the record, a final newline.
    pub fn to_json(&self) -> String {
        let out = Out {
            schema: SCHEMA,
            observations: self.observations.observations(),
            coverage: &self.coverage,
        };
        let mut text = serde_json::to_string_pretty(&out).expect("evidence serializes");
        text.push('\n');
        text
    }

    /// Reads the JSON form; refuses another schema, an unknown key and an observation the core
    /// refuses. A text over 16 MiB is refused before it is parsed.
    pub fn from_json(text: &str) -> Result<Self, String> {
        if text.len() > MAX_INPUT_BYTES {
            return Err(format!("$: over {MAX_INPUT_BYTES} bytes"));
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            schema: String,
            observations: serde_json::Value,
            coverage: Coverage,
        }
        let wire: Wire = serde_json::from_str(text).map_err(|error| format!("$: {error}"))?;
        if wire.schema != SCHEMA {
            return Err(format!("$.schema: {:?} is not {SCHEMA}", wire.schema));
        }
        let set = serde_json::json!({
            "schema": topospec_core::observe::SCHEMA,
            "observations": wire.observations,
        });
        let observations =
            ObservationSet::from_json(&set.to_string()).map_err(|refusal| refusal.to_string())?;
        Ok(Self {
            observations,
            coverage: wire.coverage,
        })
    }
}

/// A response body as a recording keeps it: of a tree, its manifests' paths and blob hashes; of a
/// manifest, the
/// [`READ_KEYS`] and, under `package` and `workspace` and in each `[target.<cfg>]` table, what the
/// adapter reads there, after a comment line that says so; any other body as it is.
pub fn trim_for_recording(body: &[u8]) -> Vec<u8> {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) {
        return match value.get("tree").and_then(|t| t.as_array()) {
            Some(entries) => {
                let kept: Vec<serde_json::Value> = entries
                    .iter()
                    .filter(|e| e["type"] == "blob")
                    .filter(|e| e["path"].as_str().is_some_and(is_manifest))
                    .map(|e| {
                        let mut kept = serde_json::json!({"path": e["path"], "type": "blob"});
                        if let Some(sha) = e["sha"].as_str() {
                            kept["sha"] = sha.into();
                        }
                        kept
                    })
                    .collect();
                let trimmed = serde_json::json!({
                    "tree": kept,
                    "truncated": value.get("truncated").cloned().unwrap_or(false.into()),
                });
                let mut text = serde_json::to_vec_pretty(&trimmed).expect("JSON serializes");
                text.push(b'\n');
                text
            }
            None => body.to_vec(),
        };
    }
    let Some(table) = std::str::from_utf8(body)
        .ok()
        .and_then(|text| toml::from_str::<Table>(text).ok())
    else {
        return body.to_vec();
    };
    match toml::to_string(&trim_manifest(&table)) {
        Ok(text) => format!("{TRIM_NOTE}{text}").into_bytes(),
        Err(_) => body.to_vec(),
    }
}

/// The parts of a manifest the adapter reads.
fn trim_manifest(table: &Table) -> Table {
    let mut kept = Table::new();
    for (key, value) in table {
        let value = match (key.as_str(), value) {
            ("package", Value::Table(package)) => Value::Table(only(package, &["name"])),
            ("workspace", Value::Table(workspace)) => {
                Value::Table(only(workspace, &["dependencies", "exclude", "members"]))
            }
            ("target", Value::Table(targets)) => {
                let tables: Vec<&str> = DEPENDENCY_TABLES.iter().map(|(name, _)| *name).collect();
                let kept_targets: Table = targets
                    .iter()
                    .filter_map(|(cfg, target)| {
                        let target = only(target.as_table()?, &tables);
                        (!target.is_empty()).then(|| (cfg.clone(), Value::Table(target)))
                    })
                    .collect();
                Value::Table(kept_targets)
            }
            (key, value) if READ_KEYS.contains(&key) => value.clone(),
            _ => continue,
        };
        kept.insert(key.clone(), value);
    }
    kept
}

fn only(table: &Table, keys: &[&str]) -> Table {
    table
        .iter()
        .filter(|(key, _)| keys.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// Whether `path` names a manifest: `Cargo.toml` at the root or in a directory.
fn is_manifest(path: &str) -> bool {
    path == MANIFEST || path.ends_with("/Cargo.toml")
}

/// A repository the GitHub adapter observed, and the repository bindings that name it.
struct Repository {
    /// `<owner>/<name>` as the host names it now.
    full_name: String,
    source: String,
    revision: String,
    /// `(system, binding)` of each repository binding observed at this repository.
    bindings: Vec<(String, String)>,
    /// `(system, binding, directory)` of each repository subpath binding into this repository.
    subpaths: Vec<(String, String, String)>,
}

/// A package binding as its locator names it.
struct PackageBinding<'a> {
    system: &'a str,
    binding: &'a str,
    locator: &'a str,
    /// `(owner, name, commit, path)` of a GitHub blob URL of a manifest.
    parsed: Option<(String, String, String, String)>,
}

/// Who a repository and a package belong to.
#[derive(Default)]
struct Index {
    /// Systems by the lowercase `<owner>/<name>` of a repository bound to them.
    by_repository: BTreeMap<String, BTreeSet<String>>,
    /// Systems by `(repository, package name)` of a package binding.
    by_package: BTreeMap<(String, String), BTreeSet<String>>,
    /// Systems by `(repository, manifest directory)` of a package binding.
    by_directory: BTreeMap<(String, String), BTreeSet<String>>,
    /// `(directory, system)` of each repository subpath binding, by the lowercase `<owner>/<name>`
    /// of its repository.
    by_subpath: BTreeMap<String, Vec<(String, String)>>,
}

impl Index {
    /// The systems of the longest subpath binding of `repository` that holds `dir`, if any.
    fn claim(&self, repository: &str, dir: &str) -> Option<BTreeSet<String>> {
        let claims = self.by_subpath.get(repository)?;
        let longest = claims
            .iter()
            .filter(|(subpath, _)| under(dir, subpath))
            .map(|(subpath, _)| subpath.len())
            .max()?;
        Some(
            claims
                .iter()
                .filter(|(subpath, _)| subpath.len() == longest && under(dir, subpath))
                .map(|(_, system)| system.clone())
                .collect(),
        )
    }

    /// The systems a dependency on `repository` maps to without a package binding: those of its
    /// repository bindings, else those of its subpath bindings.
    fn of_repository(&self, repository: &str) -> Option<BTreeSet<String>> {
        self.by_repository.get(repository).cloned().or_else(|| {
            self.by_subpath
                .get(repository)
                .map(|claims| claims.iter().map(|(_, system)| system.clone()).collect())
        })
    }
}

/// The dependency read from one entry of a dependency table.
#[derive(Clone)]
struct Declared {
    dependency: String,
    source: DependencySource,
    origin: Origin,
    optional: bool,
}

/// One entry of a `[patch.<source>]` table of the workspace root manifest.
struct Patch {
    /// Its key path, `patch.crates-io.serde`.
    locator: String,
    /// The dependencies it replaces: those of this source and of its package name.
    replaces: Patched,
    /// The package and the source it gives them.
    with: Declared,
}

/// The source a `[patch.<source>]` table replaces.
#[derive(Clone, PartialEq, Eq)]
enum Patched {
    /// A registry: `None` for crates.io, else the registry's name.
    Registry(Option<String>),
    /// A git repository, as [`canonical_git`] writes its URL.
    Git(String),
}

#[derive(Clone)]
enum Origin {
    Git(String),
    /// A path, relative to the repository root, or `None` when it leaves the repository.
    Path(Option<String>),
    Registry,
    /// `workspace = true` with no such entry in the workspace.
    MissingWorkspaceEntry,
}

/// The state of one run.
struct Run<'a> {
    transport: &'a mut dyn Transport,
    cache: BTreeMap<String, Response>,
    index: Index,
    observed_at: String,
    observations: Vec<Observation>,
    ids: BTreeSet<String>,
    coverage: Coverage,
}

/// Reads the manifests of every repository the GitHub observations `repositories` pinned and
/// every package binding of `topology`, through `transport`, at `observed_at`.
pub fn discover(
    topology: &Topology,
    repositories: &ObservationSet,
    transport: &mut dyn Transport,
    observed_at: &str,
) -> Result<Evidence, Error> {
    let mut pinned: BTreeMap<&str, (&str, &str, &str)> = BTreeMap::new();
    for observation in repositories.observations() {
        if let Assertion::Repository(repository) = &observation.assertion {
            pinned.insert(
                repository.binding.as_str(),
                (
                    repository.repository.as_str(),
                    observation.source.as_str(),
                    observation.revision.as_str(),
                ),
            );
        }
    }

    let mut index = Index::default();
    let mut grouped: BTreeMap<(String, String), Repository> = BTreeMap::new();
    let mut systems = Vec::new();
    let mut packages = Vec::new();
    // The lowercase `<owner>/<name>` the API gave each repository, by its locator's.
    let mut renamed: BTreeMap<String, String> = BTreeMap::new();
    // `(repository, system, binding, directory)` of each subpath binding.
    let mut subpaths: Vec<(String, String, String, String)> = Vec::new();
    for system in &topology.systems {
        let mut has_repository = false;
        for binding in &system.bindings {
            match binding.kind {
                BindingKind::Repository => {
                    has_repository = true;
                    let declared = repository_key(&binding.locator);
                    if let Some(key) = &declared {
                        index
                            .by_repository
                            .entry(key.clone())
                            .or_default()
                            .insert(system.id.clone());
                    }
                    let Some((full_name, source, revision)) = pinned.get(binding.id.as_str())
                    else {
                        systems.push(not_observed(
                            &system.id,
                            Some(&binding.id),
                            format!("no GitHub observation of {}", binding.id),
                        ));
                        continue;
                    };
                    let key = full_name.to_ascii_lowercase();
                    if let Some(declared) = declared {
                        renamed.insert(declared, key.clone());
                    }
                    index
                        .by_repository
                        .entry(key.clone())
                        .or_default()
                        .insert(system.id.clone());
                    grouped
                        .entry((key, revision.to_string()))
                        .or_insert_with(|| Repository {
                            full_name: full_name.to_string(),
                            source: source.to_string(),
                            revision: revision.to_string(),
                            bindings: Vec::new(),
                            subpaths: Vec::new(),
                        })
                        .bindings
                        .push((system.id.clone(), binding.id.clone()));
                }
                BindingKind::RepositorySubpath => {
                    has_repository = true;
                    match parse_subpath(&binding.locator) {
                        Some((key, dir)) => subpaths.push((
                            key,
                            system.id.clone(),
                            binding.id.clone(),
                            dir,
                        )),
                        None => systems.push(not_observed(
                            &system.id,
                            Some(&binding.id),
                            "the locator is not https://github.com/<owner>/<name>/tree/<ref>/<path>"
                                .to_string(),
                        )),
                    }
                }
                BindingKind::Package => {
                    let parsed = parse_blob(&binding.locator);
                    if let (Some((owner, name, _, path)), Some(package)) =
                        (&parsed, package_name(&binding.id))
                    {
                        let key = format!("{owner}/{name}").to_ascii_lowercase();
                        index
                            .by_package
                            .entry((key.clone(), package.to_string()))
                            .or_default()
                            .insert(system.id.clone());
                        index
                            .by_directory
                            .entry((key, directory(path).to_string()))
                            .or_default()
                            .insert(system.id.clone());
                    }
                    packages.push(PackageBinding {
                        system: &system.id,
                        binding: &binding.id,
                        locator: &binding.locator,
                        parsed,
                    });
                }
                _ => {}
            }
        }
        if !has_repository {
            systems.push(not_observed(
                &system.id,
                None,
                "no repository binding".to_string(),
            ));
        }
    }
    for (declared, system, binding, dir) in subpaths {
        let key = renamed.get(&declared).cloned().unwrap_or(declared.clone());
        for repository in [&declared, &key] {
            let claims = index.by_subpath.entry(repository.clone()).or_default();
            if !claims.contains(&(dir.clone(), system.clone())) {
                claims.push((dir.clone(), system.clone()));
            }
        }
        let mut attached = false;
        for ((repository, _), group) in grouped.iter_mut() {
            if *repository == key {
                group
                    .subpaths
                    .push((system.clone(), binding.clone(), dir.clone()));
                attached = true;
            }
        }
        if !attached {
            systems.push(not_observed(
                &system,
                Some(&binding),
                format!("no GitHub observation of a repository binding of {declared}"),
            ));
        }
    }

    let mut run = Run {
        transport,
        cache: BTreeMap::new(),
        index,
        observed_at: observed_at.to_string(),
        observations: Vec::new(),
        ids: BTreeSet::new(),
        coverage: Coverage::default(),
    };
    for repository in grouped.values() {
        systems.extend(run.repository(repository)?);
    }
    systems.sort_by(|a, b| (&a.system, &a.binding).cmp(&(&b.system, &b.binding)));
    run.coverage.systems = systems;

    let mut bindings = Vec::new();
    for package in &packages {
        bindings.push(run.package_binding(package)?);
    }
    bindings.sort_by(|a, b| a.binding.cmp(&b.binding));
    run.coverage.bindings = bindings;

    let observations =
        ObservationSet::new(std::mem::take(&mut run.observations)).map_err(|refusal| {
            Error::Response {
                url: API.to_string(),
                message: refusal.to_string(),
            }
        })?;
    let mut relationships: Vec<RelationshipCoverage> = topology
        .relationships
        .iter()
        .filter(|r| {
            matches!(
                r.edge_type,
                EdgeType::BuildDependsOn | EdgeType::TestDependsOn
            )
        })
        .filter(|r| r.source.kind == EndpointKind::System && r.target.kind == EndpointKind::System)
        .map(|r| {
            let supporting: Vec<String> = observations
                .observations()
                .iter()
                .filter(|o| o.subject.id == r.source.id)
                .filter(|o| match (&o.assertion, r.edge_type) {
                    (Assertion::BuildDependsOn(d), EdgeType::BuildDependsOn)
                    | (Assertion::TestDependsOn(d), EdgeType::TestDependsOn) => {
                        d.target == r.target.id
                    }
                    _ => false,
                })
                .map(|o| o.id.clone())
                .collect();
            RelationshipCoverage {
                relationship: r.id.clone(),
                edge_type: r.edge_type.as_str().to_string(),
                source: r.source.id.clone(),
                target: r.target.id.clone(),
                status: if supporting.is_empty() {
                    RelationshipStatus::NotObserved
                } else {
                    RelationshipStatus::Observed
                },
                observations: supporting,
            }
        })
        .collect();
    relationships.sort_by(|a, b| a.relationship.cmp(&b.relationship));
    run.coverage.relationships = relationships;

    Ok(Evidence {
        observations,
        coverage: run.coverage,
    })
}

fn not_observed(system: &str, binding: Option<&str>, reason: String) -> SystemCoverage {
    SystemCoverage {
        system: system.to_string(),
        binding: binding.map(str::to_string),
        status: SystemStatus::NotObserved,
        reason: Some(reason),
        repository: None,
        revision: None,
        manifests: Vec::new(),
        unread: Vec::new(),
        patches: Vec::new(),
        observations: 0,
        internal: 0,
        unresolved: 0,
        ambiguous: 0,
        unexamined: 0,
    }
}

#[derive(Deserialize)]
struct Tree {
    tree: Vec<TreeEntry>,
    truncated: bool,
}

#[derive(Deserialize)]
struct TreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
    /// The Git object name of the blob, which the API always gives.
    #[serde(default)]
    sha: Option<String>,
}

/// What one manifest's dependencies came to, per system.
#[derive(Default)]
struct Tally {
    observations: BTreeMap<String, usize>,
    internal: BTreeMap<String, usize>,
    unresolved: BTreeMap<String, usize>,
    ambiguous: BTreeMap<String, usize>,
    unexamined: BTreeMap<String, usize>,
}

fn count(map: &mut BTreeMap<String, usize>, systems: &BTreeSet<String>) {
    for system in systems {
        *map.entry(system.clone()).or_default() += 1;
    }
}

impl Run<'_> {
    /// Sends one request, or answers it from an earlier response to the same URL; a rate-limit
    /// response is an error, any other response is returned.
    fn get(&mut self, url: &str, accept: &str) -> Result<Response, Error> {
        if let Some(response) = self.cache.get(url) {
            return Ok(response.clone());
        }
        let response = self
            .transport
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
        self.cache.insert(url.to_string(), response.clone());
        Ok(response)
    }

    /// The manifest at `url`, which must answer 200 with TOML.
    fn manifest(&mut self, url: &str) -> Result<Table, Error> {
        let response = self.get(url, ACCEPT_TEXT)?;
        if response.status != 200 {
            return Err(status_error(url, response.status));
        }
        parse_manifest(&response.body).map_err(|message| Error::Response {
            url: url.to_string(),
            message,
        })
    }

    /// Reads one repository at its pinned commit; returns the coverage entry of each binding
    /// that names it.
    fn repository(&mut self, repository: &Repository) -> Result<Vec<SystemCoverage>, Error> {
        let key = repository.full_name.to_ascii_lowercase();
        let owners: BTreeSet<String> = repository
            .bindings
            .iter()
            .map(|(system, _)| system.clone())
            .collect();
        let url = format!(
            "{API}/repos/{}/git/trees/{}?recursive=1",
            repository.full_name, repository.revision
        );
        let response = self.get(&url, ACCEPT_JSON)?;
        if response.status != 200 {
            return Err(status_error(&url, response.status));
        }
        let tree: Tree =
            serde_json::from_slice(&response.body).map_err(|error| Error::Response {
                url: url.clone(),
                message: error.to_string(),
            })?;
        if tree.truncated {
            return Err(Error::Response {
                url,
                message: "the tree is truncated, so its manifests are not all listed".to_string(),
            });
        }
        // Each manifest of the tree and its blob hash.
        let in_tree: BTreeMap<String, Option<String>> = tree
            .tree
            .iter()
            .filter(|e| e.kind == "blob" && is_manifest(&e.path) && is_repo_path(&e.path))
            .map(|e| (e.path.clone(), e.sha.clone()))
            .collect();
        if in_tree.len() > MAX_MANIFESTS {
            return Err(Error::Response {
                url,
                message: format!("the tree holds over {MAX_MANIFESTS} manifests"),
            });
        }
        if !in_tree.contains_key(MANIFEST) {
            return Ok(coverage_entries(
                repository,
                SystemStatus::NotObserved,
                Some("no Cargo.toml at the repository root".to_string()),
                &Read::default(),
                &Tally::default(),
            ));
        }

        let raw = |path: &str| {
            format!(
                "{RAW}/{}/{}/{}",
                repository.full_name,
                repository.revision,
                encode_path(path)
            )
        };
        let root = self.manifest(&raw(MANIFEST))?;
        let workspace = root.get("workspace").and_then(Value::as_table);
        let strings = |key: &str| -> Vec<String> {
            workspace
                .and_then(|w| w.get(key))
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(normalize_member)
                        .collect()
                })
                .unwrap_or_default()
        };
        // Cargo: a directory under an `exclude` entry is not a member unless a member named in
        // the list, not a pattern, holds it.
        let listed: Vec<String> = strings("members")
            .into_iter()
            .filter(|m| !is_pattern(m))
            .collect();
        let excluded = strings("exclude");
        let is_excluded = |dir: &str| {
            excluded.iter().any(|e| under(dir, e)) && !listed.iter().any(|m| under(dir, m))
        };
        let dirs: BTreeSet<&str> = in_tree.keys().map(|p| directory(p)).collect();
        let mut pending: BTreeSet<String> = BTreeSet::from([MANIFEST.to_string()]);
        let mut read = Read::default();
        for member in strings("members") {
            if is_pattern(&member) {
                pending.extend(
                    dirs.iter()
                        .filter(|dir| glob_match(&member, dir) && !is_excluded(dir))
                        .map(|dir| manifest_path(dir)),
                );
            } else if dirs.contains(member.as_str()) {
                pending.insert(manifest_path(&member));
            } else {
                read.unread.push(Unread {
                    path: manifest_path(&member),
                    reason: "a workspace member with no Cargo.toml at the commit".to_string(),
                });
            }
        }

        let workspace_dependencies = workspace
            .and_then(|w| w.get("dependencies"))
            .and_then(Value::as_table)
            .cloned()
            .unwrap_or_default();
        let patches = patches(&root);
        read.patches = patches.iter().map(|p| p.locator.clone()).collect();
        read.patches.sort();

        // The members, then every manifest a path dependency of a manifest read names: Cargo
        // builds each with its own dependencies, a member or not.
        let mut tables: BTreeMap<String, Table> = BTreeMap::new();
        while let Some(path) = pending.pop_first() {
            let table = if path == MANIFEST {
                root.clone()
            } else {
                self.manifest(&raw(&path))?
            };
            if table.contains_key("package") {
                for (_, _, _, name, spec) in entries(&table) {
                    let (declared, _) = resolve(
                        &name,
                        &spec,
                        directory(&path),
                        &workspace_dependencies,
                        &patches,
                    );
                    if let Origin::Path(Some(dir)) = declared.origin {
                        let found = manifest_path(&dir);
                        if in_tree.contains_key(&found)
                            && found != path
                            && !tables.contains_key(&found)
                        {
                            pending.insert(found);
                        }
                    }
                }
            }
            tables.insert(path, table);
        }
        read.manifests = tables.keys().cloned().collect();
        for path in in_tree.keys() {
            if !tables.contains_key(path) {
                let reason = if is_excluded(directory(path)) {
                    "excluded from the workspace"
                } else {
                    "not a workspace member"
                };
                read.unread.push(Unread {
                    path: path.clone(),
                    reason: reason.to_string(),
                });
            }
        }
        read.unread.sort_by(|a, b| a.path.cmp(&b.path));

        let mut tally = Tally::default();
        for (path, table) in &tables {
            let Some(package) = table
                .get("package")
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            let dir = directory(path);
            let subjects = self
                .index
                .by_directory
                .get(&(key.clone(), dir.to_string()))
                .cloned()
                .or_else(|| self.index.claim(&key, dir))
                .unwrap_or_else(|| owners.clone());
            let manifest = Manifest {
                repository,
                key: &key,
                path,
                package,
                table,
                subjects: &subjects,
                workspace: &workspace_dependencies,
                patches: &patches,
                in_tree: &in_tree,
                digest: in_tree
                    .get(path)
                    .cloned()
                    .flatten()
                    .map(|sha| format!("git-blob:{sha}")),
            };
            self.dependencies(&manifest, &mut tally);
        }

        Ok(coverage_entries(
            repository,
            SystemStatus::Observed,
            None,
            &read,
            &tally,
        ))
    }

    /// Classifies every dependency `manifest` declares; counts its registry dependencies per
    /// section.
    fn dependencies(&mut self, manifest: &Manifest<'_>, tally: &mut Tally) {
        let mut registry = RegistryCount {
            systems: manifest.subjects.iter().cloned().collect(),
            repository: manifest.repository.full_name.clone(),
            path: manifest.path.to_string(),
            dependencies: 0,
            dev_dependencies: 0,
            build_dependencies: 0,
        };
        for (table, edge, conditions, key, spec) in entries(manifest.table) {
            let (declared, patch) = resolve(
                &key,
                &spec,
                directory(manifest.path),
                manifest.workspace,
                manifest.patches,
            );
            if let Origin::Registry = declared.origin {
                count(&mut tally.unexamined, manifest.subjects);
                match table.rsplit('.').next().unwrap_or_default() {
                    "dev-dependencies" | "dev_dependencies" => registry.dev_dependencies += 1,
                    "build-dependencies" | "build_dependencies" => registry.build_dependencies += 1,
                    _ => registry.dependencies += 1,
                }
                continue;
            }
            let entry = Entry {
                table: &table,
                edge,
                conditions: &conditions,
                key: &key,
                declared,
                patch,
            };
            self.dependency(manifest, tally, entry);
        }
        if registry.dependencies + registry.dev_dependencies + registry.build_dependencies > 0 {
            self.coverage.registry.push(registry);
        }
    }

    /// Classifies one git or path dependency: an observation, internal, unresolved, ambiguous,
    /// and, if it is behind a condition, unexamined too.
    fn dependency(&mut self, manifest: &Manifest<'_>, tally: &mut Tally, entry: Entry<'_>) {
        let Entry {
            table,
            edge,
            conditions,
            key,
            declared,
            patch,
        } = entry;
        let mut conditions = conditions.to_vec();
        if declared.optional {
            conditions.extend(features_enabling(manifest.table, key));
        }
        let locator = format!("{table}.{}", toml_key(key));
        let listed = |reason: String, targets: Vec<String>, observation: Option<String>| Listed {
            systems: manifest.subjects.iter().cloned().collect(),
            repository: manifest.repository.full_name.clone(),
            path: manifest.path.to_string(),
            locator: locator.clone(),
            edge_type: edge.as_str().to_string(),
            dependency: declared.dependency.clone(),
            source: declared.source.clone(),
            conditions: conditions.clone(),
            patch: patch.clone(),
            targets,
            observation,
            reason,
        };

        let none = BTreeSet::new();
        let (targets, unresolved_reason) = match &declared.origin {
            Origin::Registry => return,
            Origin::MissingWorkspaceEntry => (
                none,
                "workspace = true, and the workspace declares no such dependency".to_string(),
            ),
            Origin::Git(url) => match repository_key(url) {
                Some(repo) => {
                    let targets = self
                        .index
                        .by_package
                        .get(&(repo.clone(), declared.dependency.clone()))
                        .cloned()
                        .or_else(|| self.index.of_repository(&repo))
                        .unwrap_or_default();
                    (targets, format!("no system is bound to {url}"))
                }
                None => (none, format!("no system is bound to {url}")),
            },
            Origin::Path(None) => (none, "the path leaves the repository".to_string()),
            Origin::Path(Some(dir)) => {
                if manifest.in_tree.contains_key(&manifest_path(dir)) {
                    let targets = self
                        .index
                        .by_directory
                        .get(&(manifest.key.to_string(), dir.clone()))
                        .cloned()
                        .or_else(|| self.index.claim(manifest.key, dir))
                        .or_else(|| self.index.by_repository.get(manifest.key).cloned())
                        .unwrap_or_default();
                    (
                        targets,
                        format!("no system is bound to the repository of {dir}"),
                    )
                } else {
                    let shown = if dir.is_empty() { "." } else { dir };
                    (none, format!("no Cargo.toml at {shown} at the commit"))
                }
            }
        };

        let mut observation = None;
        if targets.is_empty() {
            count(&mut tally.unresolved, manifest.subjects);
            self.coverage
                .unresolved
                .push(listed(unresolved_reason, Vec::new(), None));
        } else if targets.len() > 1 || manifest.subjects.len() > 1 {
            count(&mut tally.ambiguous, manifest.subjects);
            let reason = if manifest.subjects.len() > 1 {
                "the manifest's repository is bound to several systems"
            } else {
                "the dependency maps to several systems"
            };
            self.coverage.ambiguous.push(listed(
                reason.to_string(),
                targets.iter().cloned().collect(),
                None,
            ));
        } else {
            let subject = manifest.subjects.iter().next().expect("one subject");
            let target = targets.iter().next().expect("one target");
            if subject == target {
                count(&mut tally.internal, manifest.subjects);
            } else {
                count(&mut tally.observations, manifest.subjects);
                let id = self.unique_id(&format!(
                    "{ADAPTER}:{subject}/{}/{}",
                    id_part(manifest.path),
                    id_part(&locator)
                ));
                let assertion = DependencyAssertion {
                    target: target.clone(),
                    path: manifest.path.to_string(),
                    locator: locator.clone(),
                    package: manifest.package.to_string(),
                    dependency: declared.dependency.clone(),
                    source: declared.source.clone(),
                    conditions: conditions.clone(),
                    patch: patch.clone(),
                };
                self.observations.push(Observation {
                    id: id.clone(),
                    subject: EndpointRef {
                        kind: EndpointKind::System,
                        id: subject.clone(),
                    },
                    assertion: match edge {
                        EdgeType::TestDependsOn => Assertion::TestDependsOn(assertion),
                        _ => Assertion::BuildDependsOn(assertion),
                    },
                    source: manifest.repository.source.clone(),
                    revision: manifest.repository.revision.clone(),
                    collector: COLLECTOR.to_string(),
                    observed_at: self.observed_at.clone(),
                    confidence: CONFIDENCE.to_string(),
                    attribution: Attribution::Exact,
                    artifact_digest: manifest.digest.clone(),
                });
                observation = Some(id);
            }
        }
        if !conditions.is_empty() {
            count(&mut tally.unexamined, manifest.subjects);
            self.coverage
                .unexamined
                .push(listed("condition".to_string(), Vec::new(), observation));
        }
    }

    /// `base`, or `base-2`, `base-3`, … if an earlier observation holds it.
    fn unique_id(&mut self, base: &str) -> String {
        let mut id = base.to_string();
        let mut n = 2;
        while self.ids.contains(&id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        self.ids.insert(id.clone());
        id
    }

    /// Reads a package binding's manifest at the commit its locator pins.
    fn package_binding(&mut self, package: &PackageBinding<'_>) -> Result<BindingCoverage, Error> {
        let entry = |status: BindingStatus, revision: Option<&str>, reason: Option<String>| {
            BindingCoverage {
                binding: package.binding.to_string(),
                system: package.system.to_string(),
                status,
                locator: package.locator.to_string(),
                revision: revision.map(str::to_string),
                reason,
            }
        };
        let Some((owner, name, commit, path)) = &package.parsed else {
            return Ok(entry(
                BindingStatus::BindingNotFound,
                None,
                Some(
                    "the locator is not https://github.com/<owner>/<name>/blob/<commit>/<path>/Cargo.toml"
                        .to_string(),
                ),
            ));
        };
        let not_found = |reason: String| {
            Ok(entry(
                BindingStatus::BindingNotFound,
                Some(commit),
                Some(reason),
            ))
        };
        let Some(expected) = package_name(package.binding) else {
            return not_found("the binding ID does not end in /package/<name>".to_string());
        };
        let url = format!("{RAW}/{owner}/{name}/{commit}/{}", encode_path(path));
        let response = self.get(&url, ACCEPT_TEXT)?;
        match response.status {
            200 => {}
            404 => return not_found(format!("no {path} at the commit")),
            status => return Err(status_error(&url, status)),
        }
        let table = match parse_manifest(&response.body) {
            Ok(table) => table,
            Err(message) => return not_found(format!("the manifest is not TOML: {message}")),
        };
        match table
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
        {
            Some(found) if found == expected => Ok(entry(BindingStatus::Found, Some(commit), None)),
            Some(found) => not_found(format!("the manifest names the package {found}")),
            None => not_found("the manifest has no package name".to_string()),
        }
    }
}

/// One manifest being read, and what its dependencies are judged against.
struct Manifest<'a> {
    repository: &'a Repository,
    key: &'a str,
    path: &'a str,
    package: &'a str,
    table: &'a Table,
    subjects: &'a BTreeSet<String>,
    workspace: &'a Table,
    patches: &'a [Patch],
    /// Each manifest of the repository's tree and its blob hash.
    in_tree: &'a BTreeMap<String, Option<String>>,
    /// `git-blob:<sha>` of this manifest, as the tree lists it.
    digest: Option<String>,
}

/// One entry of a dependency table, resolved.
struct Entry<'a> {
    /// The key path of its table: `dependencies`, `target.'cfg(unix)'.dev-dependencies`.
    table: &'a str,
    edge: EdgeType,
    conditions: &'a [String],
    key: &'a str,
    declared: Declared,
    /// The key path of the `[patch]` entry that replaced its source.
    patch: Option<String>,
}

/// What was read of one repository: the manifests, the ones left unread, the patches.
#[derive(Default)]
struct Read {
    manifests: Vec<String>,
    unread: Vec<Unread>,
    patches: Vec<String>,
}

/// `(table key path, edge, conditions, key, spec)` of every entry of every dependency table of
/// `manifest`, its `[target.<cfg>]` tables' included, in the order the adapter reads them.
fn entries(manifest: &Table) -> Vec<(String, EdgeType, Vec<String>, String, Value)> {
    let mut found = Vec::new();
    let mut add = |table: &Table, prefix: &str, conditions: &[String]| {
        for (name, edge) in DEPENDENCY_TABLES {
            if let Some(items) = table.get(*name).and_then(Value::as_table) {
                for (key, spec) in items {
                    found.push((
                        format!("{prefix}{name}"),
                        *edge,
                        conditions.to_vec(),
                        key.clone(),
                        spec.clone(),
                    ));
                }
            }
        }
    };
    add(manifest, "", &[]);
    if let Some(targets) = manifest.get("target").and_then(Value::as_table) {
        for (cfg, target) in targets {
            if let Some(target) = target.as_table() {
                add(
                    target,
                    &format!("target.{}.", toml_key(cfg)),
                    &[format!("target {cfg}")],
                );
            }
        }
    }
    found
}

/// The dependency `key = spec` declares in a manifest in directory `dir`, with the source of the
/// `[patch]` entry that replaces it, and that entry's key path.
fn resolve(
    key: &str,
    spec: &Value,
    dir: &str,
    workspace: &Table,
    patches: &[Patch],
) -> (Declared, Option<String>) {
    let declared = declared(key, spec, dir, workspace);
    let replaced = match &declared.origin {
        Origin::Registry => Patched::Registry(declared.source.registry.clone()),
        Origin::Git(url) => Patched::Git(canonical_git(url)),
        _ => return (declared, None),
    };
    match patches
        .iter()
        .find(|p| p.replaces == replaced && p.with.dependency == declared.dependency)
    {
        Some(patch) => (
            Declared {
                optional: declared.optional,
                ..patch.with.clone()
            },
            Some(patch.locator.clone()),
        ),
        None => (declared, None),
    }
}

/// The entries of the `[patch.<source>]` tables of the workspace root manifest `root`: a
/// `crates-io` table replaces crates.io dependencies, a URL a git repository's, any other name
/// that registry's. Paths in them are relative to the root.
fn patches(root: &Table) -> Vec<Patch> {
    let mut found = Vec::new();
    let Some(sources) = root.get("patch").and_then(Value::as_table) else {
        return found;
    };
    for (source, items) in sources {
        let Some(items) = items.as_table() else {
            continue;
        };
        let replaces = if source == "crates-io" {
            Patched::Registry(None)
        } else if source.contains("://") || source.starts_with("git@") {
            Patched::Git(canonical_git(source))
        } else {
            Patched::Registry(Some(source.clone()))
        };
        for (key, spec) in items {
            found.push(Patch {
                locator: format!("patch.{}.{}", toml_key(source), toml_key(key)),
                replaces: replaces.clone(),
                with: declared(key, spec, "", &Table::new()),
            });
        }
    }
    found
}

/// A git URL as a patch is matched against it: a GitHub repository as `github.com/<owner>/<name>`
/// in lowercase; any other URL without a `/` or `.git` at its end.
fn canonical_git(url: &str) -> String {
    match repository_key(url) {
        Some(key) => format!("github.com/{key}"),
        None => {
            let url = url.strip_suffix('/').unwrap_or(url);
            url.strip_suffix(".git").unwrap_or(url).to_string()
        }
    }
}

/// The coverage entry of each repository binding and each subpath binding of `repository`; a
/// subpath binding's lists only the manifests under its subpath.
fn coverage_entries(
    repository: &Repository,
    status: SystemStatus,
    reason: Option<String>,
    read: &Read,
    tally: &Tally,
) -> Vec<SystemCoverage> {
    let entry = |system: &str, binding: &str, subpath: Option<&str>| {
        let get = |map: &BTreeMap<String, usize>| map.get(system).copied().unwrap_or(0);
        let held = |path: &str| subpath.is_none_or(|dir| under(directory(path), dir));
        SystemCoverage {
            system: system.to_string(),
            binding: Some(binding.to_string()),
            status,
            reason: reason.clone(),
            repository: Some(repository.full_name.clone()),
            revision: Some(repository.revision.clone()),
            manifests: read.manifests.iter().filter(|p| held(p)).cloned().collect(),
            unread: read
                .unread
                .iter()
                .filter(|u| held(&u.path))
                .cloned()
                .collect(),
            patches: read.patches.clone(),
            observations: get(&tally.observations),
            internal: get(&tally.internal),
            unresolved: get(&tally.unresolved),
            ambiguous: get(&tally.ambiguous),
            unexamined: get(&tally.unexamined),
        }
    };
    let mut entries: Vec<SystemCoverage> = repository
        .bindings
        .iter()
        .map(|(system, binding)| entry(system, binding, None))
        .collect();
    entries.extend(
        repository
            .subpaths
            .iter()
            .map(|(system, binding, dir)| entry(system, binding, Some(dir))),
    );
    entries
}

/// `(repository, directory)` of a subpath locator, `https://github.com/<owner>/<name>/tree/<ref>/<path>`:
/// the lowercase `<owner>/<name>` and the path, without a `/` at its end.
fn parse_subpath(locator: &str) -> Option<(String, String)> {
    let rest = locator.strip_prefix("https://github.com/")?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let mut parts = rest.splitn(5, '/');
    let owner = parts.next()?;
    let name = parts.next()?;
    let tree = parts.next()?;
    let reference = parts.next()?;
    let path = parts.next()?;
    let key = repository_key(&format!("https://github.com/{owner}/{name}"))?;
    (tree == "tree" && !reference.is_empty() && is_repo_path(path)).then(|| (key, path.to_string()))
}

/// Whether the directory `dir` is `base` or under it; every directory is under the root, `""`.
fn under(dir: &str, base: &str) -> bool {
    base.is_empty() || dir == base || dir.starts_with(&format!("{base}/"))
}

/// Whether a workspace member is a pattern rather than a directory.
fn is_pattern(member: &str) -> bool {
    member.contains(['*', '?', '['])
}

/// The dependency the entry `key = spec` declares, in a manifest in directory `dir`.
fn declared(key: &str, spec: &Value, dir: &str, workspace: &Table) -> Declared {
    let mut optional = false;
    let mut renamed = None;
    let (spec, base) = match spec {
        Value::Table(entry) if entry.get("workspace").and_then(Value::as_bool) == Some(true) => {
            optional = entry.get("optional").and_then(Value::as_bool) == Some(true);
            match workspace.get(key) {
                Some(inherited) => (inherited, ""),
                None => {
                    return Declared {
                        dependency: key.to_string(),
                        source: DependencySource::default(),
                        origin: Origin::MissingWorkspaceEntry,
                        optional,
                    };
                }
            }
        }
        other => (other, dir),
    };
    let Value::Table(entry) = spec else {
        return Declared {
            dependency: key.to_string(),
            source: DependencySource::default(),
            origin: Origin::Registry,
            optional,
        };
    };
    optional |= entry.get("optional").and_then(Value::as_bool) == Some(true);
    if let Some(package) = entry.get("package").and_then(Value::as_str) {
        renamed = Some(package.to_string());
    }
    let text = |name: &str| entry.get(name).and_then(Value::as_str).map(str::to_string);
    let mut source = DependencySource {
        registry: text("registry"),
        ..DependencySource::default()
    };
    let origin = if let Some(git) = text("git") {
        source = DependencySource {
            git: Some(git.clone()),
            rev: text("rev"),
            tag: text("tag"),
            branch: text("branch"),
            ..DependencySource::default()
        };
        Origin::Git(git)
    } else if let Some(path) = text("path") {
        let resolved = join(base, &path);
        source = DependencySource {
            path: Some(path),
            ..DependencySource::default()
        };
        Origin::Path(resolved)
    } else {
        Origin::Registry
    };
    Declared {
        dependency: renamed.unwrap_or_else(|| key.to_string()),
        source,
        origin,
        optional,
    }
}

/// The conditions `feature <name>` of each feature of `manifest` that enables the optional
/// dependency `key`; the implicit feature `key` when none names it.
fn features_enabling(manifest: &Table, key: &str) -> Vec<String> {
    let explicit = format!("dep:{key}");
    let prefix = format!("{key}/");
    let mut found = Vec::new();
    if let Some(features) = manifest.get("features").and_then(Value::as_table) {
        for (feature, enables) in features {
            let enables = enables.as_array().map(Vec::as_slice).unwrap_or_default();
            if enables
                .iter()
                .filter_map(Value::as_str)
                .any(|item| item == explicit || item == key || item.starts_with(&prefix))
            {
                found.push(format!("feature {feature}"));
            }
        }
    }
    if found.is_empty() {
        found.push(format!("feature {key}"));
    }
    found
}

fn parse_manifest(body: &[u8]) -> Result<Table, String> {
    let text = std::str::from_utf8(body).map_err(|error| error.to_string())?;
    toml::from_str::<Table>(text).map_err(|error| error.message().to_string())
}

fn status_error(url: &str, status: u16) -> Error {
    Error::Response {
        url: url.to_string(),
        message: format!("status {status}"),
    }
}

/// The lowercase `<owner>/<name>` of a GitHub repository URL as a locator or a `git` source
/// writes it: `https://`, `http://`, `ssh://git@` or `git://` on `github.com`, or `git@github.com:`,
/// with an optional `.git` or `/` at its end.
fn repository_key(url: &str) -> Option<String> {
    let rest = ["https://", "http://", "ssh://git@", "git://"]
        .iter()
        .find_map(|scheme| url.strip_prefix(scheme))
        .and_then(|rest| rest.strip_prefix("github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let (owner, name) = rest.split_once('/')?;
    let plain = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    (plain(owner) && plain(name) && name != "." && name != "..")
        .then(|| format!("{owner}/{name}").to_ascii_lowercase())
}

/// `(owner, name, commit, path)` of `https://github.com/<owner>/<name>/blob/<commit>/<path>` where
/// the path ends in `Cargo.toml`.
fn parse_blob(locator: &str) -> Option<(String, String, String, String)> {
    let rest = locator.strip_prefix("https://github.com/")?;
    let mut parts = rest.splitn(5, '/');
    let owner = parts.next()?;
    let name = parts.next()?;
    let blob = parts.next()?;
    let commit = parts.next()?;
    let path = parts.next()?;
    let ok = repository_key(&format!("https://github.com/{owner}/{name}")).is_some()
        && blob == "blob"
        && is_commit(commit)
        && is_manifest(path)
        && is_repo_path(path);
    ok.then(|| {
        (
            owner.to_string(),
            name.to_string(),
            commit.to_string(),
            path.to_string(),
        )
    })
}

/// The package name of a package binding ID, `<system>/package/<name>` (§ 22 R12 (5)).
fn package_name(binding: &str) -> Option<&str> {
    binding
        .rsplit_once("/package/")
        .map(|(_, name)| name)
        .filter(|name| !name.is_empty())
}

/// A path within a repository: parts that are not empty, `.` or `..`.
fn is_repo_path(path: &str) -> bool {
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The directory of a manifest path: `""` for the root's.
fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// The manifest path of a directory.
fn manifest_path(dir: &str) -> String {
    if dir.is_empty() {
        MANIFEST.to_string()
    } else {
        format!("{dir}/{MANIFEST}")
    }
}

/// A workspace member or exclusion as a directory: no `./` before it, no `/` after it; `.` is
/// the root, `""`.
fn normalize_member(member: &str) -> String {
    let parts: Vec<&str> = member
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    parts.join("/")
}

/// `path` relative to the directory `base`, both within the repository; `None` when it leaves
/// the repository or is absolute.
fn join(base: &str, path: &str) -> Option<String> {
    if path.starts_with('/') || path.contains('\\') {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Whether the directory `dir` matches the workspace member glob `pattern`, part by part; a part
/// matches with `*` for any run of characters and `?` for one.
fn glob_match(pattern: &str, dir: &str) -> bool {
    let patterns: Vec<&str> = pattern.split('/').collect();
    let parts: Vec<&str> = dir.split('/').collect();
    !dir.is_empty()
        && patterns.len() == parts.len()
        && patterns
            .iter()
            .zip(&parts)
            .all(|(p, s)| part_match(p.as_bytes(), s.as_bytes()))
}

fn part_match(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) => (0..=text.len()).any(|skip| part_match(rest, &text[skip..])),
        Some((b'?', rest)) => !text.is_empty() && part_match(rest, &text[1..]),
        Some((c, rest)) => text.first() == Some(c) && part_match(rest, &text[1..]),
    }
}

/// A key as a TOML key path writes it: bare when it can be, else quoted.
fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    if bare {
        key.to_string()
    } else if !key.contains(['\'', '\n', '\r']) {
        format!("'{key}'")
    } else {
        serde_json::to_string(key).expect("a string serializes")
    }
}

/// `text` with each run of characters outside the ID alphabet replaced by one `-`.
fn id_part(text: &str) -> String {
    let mut out = String::new();
    let mut replaced = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-') {
            out.push(c);
            replaced = false;
        } else if !replaced {
            out.push('-');
            replaced = true;
        }
    }
    out
}

/// A repository path for a URL: bytes other than letters, digits, `.`, `_`, `~`, `-` and `/`
/// percent-encoded.
fn encode_path(path: &str) -> String {
    let mut out = String::new();
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'~' | b'-' | b'/') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
