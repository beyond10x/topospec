//! Reading declaration files into the model.
//!
//! The authored form is YAML (`docs/format.md`). The text is parsed into a tree that keeps every
//! mapping entry, so a key given twice is found (`TS-DUPLICATE-KEY`) rather than silently
//! dropped; the tree is then read field by field (`TS-SCHEMA`) into a [`Topology`] in canonical
//! order. An ecosystem file read from disk ([`load_file`]) may name system files and policy
//! files: relative paths of plain names under its own directory, each read with the same bound and
//! merged into one topology (`TS-FILE` for a path that leaves the directory or a file that cannot
//! be read). File reading happens here and nowhere else in the core; it is local, never over a
//! network.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use crate::change::{Change, Operation, Relocation, Transition};
use crate::model::{
    Alias, Approval, ApprovalRule, ApprovalSubject, ApprovalSubjectKind, Approver, ApproverRole,
    Assessment, AssessmentKind, Binding, BindingKind, Capability, Code, Contract, ContractKind,
    DeclaredState, DeclaredTransition, Diagnostic, Ecosystem, EdgeType, EndpointKind, EndpointRef,
    Exception, ExceptionScope, ExceptionScopeKind, Layer, Relationship, RelationshipStatus, SCHEMA,
    Stability, System, SystemKind, SystemLifecycle, Topology, canonical_order,
};
use crate::policy::{
    GraphProperty, Mode, Policy, Predicate, Selector, Severity, TargetLayers, never_reports,
};
use crate::resolve::{Resolved, is_id, resolve};

/// The largest input read, in bytes (16 MiB, design § 22 R11). The bound holds for each file.
pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

/// The deepest nesting of flow collections (`[...]`, `{...}`) a file may hold (design § 22 R28
/// (6)). Both parsers take time that grows with the square of that nesting; the deepest YAML
/// file of the repository nests 3 as [`flow_depth`] counts it, and the bound is over eight times
/// that and at least 32. A file nested deeper is TS-INPUT-SIZE and is not parsed.
pub const MAX_FLOW_DEPTH: usize = 32;

/// The deepest nesting of flow collections in `text`, as the scan before parsing counts it
/// ([`MAX_FLOW_DEPTH`]).
pub fn flow_depth(text: &str) -> usize {
    scan_flow(text, usize::MAX).unwrap_or(usize::MAX)
}

/// Whether `b` ends a token: a space, a tab, a line break or the end of the text.
fn blank(b: Option<&u8>) -> bool {
    b.is_none_or(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
}

/// One pass over `text`, linear in its length, that counts the nesting of flow collections: each
/// `[` and `{` opens one and each `]` and `}` closes one, except in a comment and in the lines of
/// a block scalar (`|`, `>`), which are skipped, and in a quoted scalar, where a bracket that
/// closes only closes one opened in the same quoted scalar. A bracket within a plain scalar is
/// counted too. Every rule counts at least as deep as the parsers nest, never less, so text that
/// is not what it looks like (a quote that is part of a plain scalar) can only make the count
/// deeper. Returns the deepest nesting, or the line where it first goes over `limit`.
fn scan_flow(text: &str, limit: usize) -> Result<usize, usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut deepest = 0usize;
    let mut line = 1usize;
    let mut line_start = 0usize;
    let mut i = 0usize;
    // Whether the next character that is not a space may start a node (a quoted or block
    // scalar), and the column of the last character on this line that started one.
    let mut node_start = true;
    let mut node_column: Option<usize> = None;
    // While the lines of a block scalar are skipped: the indentation they are deeper than.
    let mut block_scalar: Option<usize> = None;
    let indent = |from: usize| bytes[from..].iter().take_while(|&&b| b == b' ').count();
    let line_end = |from: usize| {
        bytes[from..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |p| from + p)
    };
    let mut open = |depth: &mut usize, line: usize| -> Result<(), usize> {
        *depth += 1;
        deepest = deepest.max(*depth);
        if *depth > limit { Err(line) } else { Ok(()) }
    };
    while i < bytes.len() {
        if i == line_start {
            node_start = true;
            node_column = None;
            if let Some(parent) = block_scalar {
                let width = indent(i);
                let end = line_end(i);
                let empty = bytes[i + width..end]
                    .iter()
                    .all(|&b| matches!(b, b'\r' | b'\t'));
                if empty || width > parent {
                    i = end + 1;
                    line += 1;
                    line_start = i;
                    continue;
                }
                block_scalar = None;
            }
        }
        let b = bytes[i];
        let column = i - line_start;
        match b {
            b'\n' => {
                line += 1;
                line_start = i + 1;
            }
            b' ' | b'\t' | b'\r' => {}
            b'#' if i == line_start || matches!(bytes[i - 1], b' ' | b'\t') => {
                i = line_end(i);
                continue;
            }
            b'"' | b'\'' if node_start => {
                // A quoted scalar, to its closing quote: a bracket opens as anywhere else and
                // closes only what it opened.
                let floor = depth;
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' if b == b'"' && matches!(bytes.get(i + 1), Some(b'"' | b'\\')) => {
                            i += 1;
                        }
                        b'\'' if b == b'\'' && bytes.get(i + 1) == Some(&b'\'') => i += 1,
                        c if c == b => break,
                        b'\n' => {
                            line += 1;
                            line_start = i + 1;
                        }
                        b'[' | b'{' => open(&mut depth, line)?,
                        b']' | b'}' if depth > floor => depth -= 1,
                        _ => {}
                    }
                    i += 1;
                }
                node_start = false;
            }
            b'[' | b'{' => {
                open(&mut depth, line)?;
                node_start = true;
                node_column = Some(column);
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                node_start = false;
            }
            b',' => node_start = true,
            b'-' | b'?' | b':' if blank(bytes.get(i + 1)) => {
                if node_start {
                    node_column = Some(column);
                }
                node_start = true;
            }
            b':' if depth > 0 => node_start = true,
            b'&' | b'!' if node_start => {
                // An anchor or a tag: the node starts after it.
                node_column = Some(column);
                while i < bytes.len()
                    && !matches!(
                        bytes[i],
                        b' ' | b'\t' | b'\r' | b'\n' | b'[' | b']' | b'{' | b'}' | b','
                    )
                {
                    i += 1;
                }
                continue;
            }
            b'|' | b'>' if node_start && depth == 0 => {
                // A block scalar when only indicators and a comment follow on its line: its
                // lines are those indented deeper than the node that holds it.
                let end = line_end(i);
                let rest = &bytes[i + 1..end];
                let indicators = rest
                    .iter()
                    .take_while(|&&c| matches!(c, b'0'..=b'9' | b'+' | b'-'))
                    .count();
                let after = &rest[indicators..];
                let spaces = after
                    .iter()
                    .take_while(|&&c| matches!(c, b' ' | b'\t' | b'\r'))
                    .count();
                let tail = &after[spaces..];
                if tail.is_empty() || (spaces > 0 && tail[0] == b'#') {
                    block_scalar = Some(node_column.unwrap_or(column));
                    i = end;
                    continue;
                }
                node_start = false;
            }
            _ => {
                if node_start {
                    node_column = Some(column);
                }
                node_start = false;
            }
        }
        i += 1;
    }
    Ok(deepest)
}

/// The most system files one ecosystem file names (design § 22 R12), and the most policy files.
pub const MAX_SYSTEM_FILES: usize = 1024;

/// What a file an ecosystem file names declares: systems (`system_files`) or policies
/// (`policy_files`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileKind {
    System,
    Policy,
}

impl FileKind {
    /// The field of the ecosystem file that names such files.
    fn key(self) -> &'static str {
        match self {
            FileKind::System => "system_files",
            FileKind::Policy => "policy_files",
        }
    }

    /// The kind in a message: `a system file`, `a policy file`.
    fn noun(self) -> &'static str {
        match self {
            FileKind::System => "system",
            FileKind::Policy => "policy",
        }
    }
}

/// The most bytes read from all files together, the ecosystem file included (64 MiB, design
/// § 22 R12).
pub const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;

/// The one finding for an input over [`MAX_INPUT_BYTES`].
fn too_large() -> Vec<Diagnostic> {
    vec![Diagnostic::new(
        Code::InputSize,
        "$",
        format!("the input is over {MAX_INPUT_BYTES} bytes (16 MiB)"),
    )]
}

/// Reads one declaration file from its bytes: over [`MAX_INPUT_BYTES`] is TS-INPUT-SIZE, bytes
/// that are not UTF-8 are TS-YAML, and the rest is [`load_str`].
pub fn load_bytes(bytes: &[u8]) -> Result<Topology, Vec<Diagnostic>> {
    let node = parse_bytes(bytes)?;
    finish(&node, None).map(|(topology, _)| topology)
}

/// Reads one declaration file's text into a topology in canonical order, or the diagnostics that
/// refuse it, sorted. A UTF-8 byte order mark at the start is dropped. Text has no directory, so
/// a `system_files` field is refused (TS-FILE); [`load_file`] reads those.
pub fn load_str(text: &str) -> Result<Topology, Vec<Diagnostic>> {
    let node = parse_str(text)?;
    finish(&node, None).map(|(topology, _)| topology)
}

/// Reads an ecosystem file from disk and every system file it names into one topology in
/// canonical order, or the diagnostics that refuse them, sorted. A finding in a system file has
/// the path `$.system_files[<name>]` in place of `$`.
pub fn load_file(path: &Path) -> Result<Topology, Vec<Diagnostic>> {
    load_file_with_origins(path).map(|(topology, _)| topology)
}

/// [`load_file`], then [`resolve`]: a resolver finding about anything a system file declares (a
/// system, its bindings, capabilities and contracts) has the path `$.system_files[<name>]` in
/// place of `$`, as a loader finding there has.
pub fn load_and_resolve_file(path: &Path) -> Result<Resolved, Vec<Diagnostic>> {
    let (topology, origins) = load_file_with_origins(path)?;
    let mut resolved = resolve(&topology).map_err(|diagnostics| origins.locate(diagnostics))?;
    resolved.system_files = origins.systems;
    Ok(resolved)
}

/// The file each system and each policy came from, by ID, as its path in findings
/// (`$.system_files[<name>]`, `$.policy_files[<name>]`). Where one ID is declared in several
/// files, the first file by name.
#[derive(Debug, Default)]
struct Origins {
    systems: BTreeMap<String, String>,
    policies: BTreeMap<String, String>,
}

impl Origins {
    /// `diagnostics` with each path under `$.systems[<id>]` of a system from a system file, and
    /// each path under `$.policies[<id>]` of a policy from a policy file, rewritten to start at
    /// that file, sorted again.
    fn locate(&self, diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
        let located = diagnostics.into_iter().map(|d| {
            for (prefix, origins) in [
                ("$.systems[", &self.systems),
                ("$.policies[", &self.policies),
            ] {
                let Some(rest) = d.path.strip_prefix(prefix) else {
                    continue;
                };
                let origin = origins
                    .iter()
                    .filter(|(id, _)| {
                        rest.strip_prefix(id.as_str())
                            .is_some_and(|after| after.starts_with(']'))
                    })
                    .max_by_key(|(id, _)| id.len());
                return match origin {
                    Some((_, at)) => {
                        Diagnostic::new(d.code, format!("{at}{}", &d.path[1..]), d.message)
                    }
                    None => d,
                };
            }
            d
        });
        canonical_order(located.collect())
    }
}

fn load_file_with_origins(path: &Path) -> Result<(Topology, Origins), Vec<Diagnostic>> {
    let bytes =
        read_bounded(path, MAX_INPUT_BYTES).map_err(|error| vec![cannot_read("$", &error)])?;
    let node = parse_bytes(&bytes)?;
    let base = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    finish(&node, Some((base, bytes.len())))
}

/// Reads the root document `node`, then the system and policy files it names from the directory
/// `base` with the bytes already read (none without a directory), and merges them.
fn finish(
    node: &Node,
    base: Option<(&Path, usize)>,
) -> Result<(Topology, Origins), Vec<Diagnostic>> {
    let mut reader = Reader {
        from_disk: base.is_some(),
        ..Reader::default()
    };
    let root = reader.topology(node);
    let mut diagnostics = reader.diagnostics;
    let mut systems = Vec::new();
    let mut policies = Vec::new();
    let mut origins = Origins::default();
    if let (Some((base, read)), Some(root)) = (base, &root) {
        let files = SystemFiles {
            base,
            read,
            systems: &mut systems,
            policies: &mut policies,
            origins: &mut origins,
            diagnostics: &mut diagnostics,
        };
        files.read(&root.files, &root.policy_files);
    }
    match root.and_then(|root| root.topology) {
        Some(mut topology) if diagnostics.is_empty() => {
            topology.systems.extend(systems);
            topology.policies.extend(policies);
            canonicalize(&mut topology);
            Ok((topology, origins))
        }
        _ => Err(canonical_order(diagnostics)),
    }
}

/// The file's bytes, at most one byte past `limit`, so a file over it is never read whole.
fn read_bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn cannot_read(path: &str, error: &io::Error) -> Diagnostic {
    Diagnostic::new(Code::File, path, format!("cannot read the file: {error}"))
}

/// Why `name`, a file of `kind`, is not a relative path of plain names, if it is not.
fn path_defect(name: &str, kind: FileKind) -> Option<String> {
    let noun = kind.noun();
    if name.starts_with('/') {
        return Some(format!(
            "a {noun} file is a relative path, not an absolute one"
        ));
    }
    name.split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
        .then(|| {
            format!(
                "a {noun} file is a relative path of plain names under the ecosystem file's directory; `..` and `.` are refused"
            )
        })
}

/// The system and policy files of one ecosystem file in its directory `base`, `read` bytes
/// already read.
struct SystemFiles<'a> {
    base: &'a Path,
    read: usize,
    systems: &'a mut Vec<System>,
    policies: &'a mut Vec<Policy>,
    origins: &'a mut Origins,
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl SystemFiles<'_> {
    /// Reads each system file named in `systems` and each policy file named in `policies` (its
    /// path in findings, its name): at most [`MAX_SYSTEM_FILES`] of each, each name once across
    /// both, under `base` after symbolic links are followed, each within [`MAX_INPUT_BYTES`] and
    /// all within [`MAX_TOTAL_BYTES`]. Every file is read before any is parsed, so input over the
    /// bounds is never parsed.
    fn read(mut self, systems: &[(String, String)], policies: &[(String, String)]) {
        let lists = [(FileKind::System, systems), (FileKind::Policy, policies)];
        let mut over = false;
        for (kind, files) in lists {
            if files.len() > MAX_SYSTEM_FILES {
                self.diagnostics.push(Diagnostic::new(
                    Code::InputSize,
                    format!("$.{}", kind.key()),
                    format!(
                        "{} {} files are named; at most {MAX_SYSTEM_FILES} are read",
                        files.len(),
                        kind.noun()
                    ),
                ));
                over = true;
            }
        }
        if over {
            return;
        }
        let mut named: BTreeMap<&str, (&str, usize, FileKind)> = BTreeMap::new();
        for (kind, files) in lists {
            for (at, name) in files {
                named.entry(name).or_insert((at, 0, kind)).1 += 1;
            }
        }
        let real_base = match self.base.canonicalize() {
            Ok(real) => real,
            Err(error) => {
                self.diagnostics.push(cannot_read("$", &error));
                return;
            }
        };
        let mut contents: Vec<(&str, Vec<u8>, FileKind)> = Vec::new();
        for (name, (at, count, kind)) in named {
            if count > 1 {
                self.diagnostics.push(Diagnostic::new(
                    Code::File,
                    at,
                    format!("the file is named {count} times"),
                ));
            }
            match self.bytes(&real_base, name, at, kind) {
                Some(Ok(bytes)) => contents.push((at, bytes, kind)),
                Some(Err(())) => return,
                None => {}
            }
        }
        for (at, bytes, kind) in contents {
            let node = match parse_bytes(&bytes) {
                Ok(node) => node,
                Err(found) => {
                    self.diagnostics.extend(rebase(found, at));
                    continue;
                }
            };
            let mut reader = Reader::default();
            match kind {
                FileKind::System => {
                    let part = reader.system_file(&node);
                    for system in part.into_iter().flatten() {
                        self.origins
                            .systems
                            .entry(system.id.clone())
                            .or_insert_with(|| at.to_string());
                        self.systems.push(system);
                    }
                }
                FileKind::Policy => {
                    let part = reader.policy_file(&node);
                    for policy in part.into_iter().flatten() {
                        self.origins
                            .policies
                            .entry(policy.id.clone())
                            .or_insert_with(|| at.to_string());
                        self.policies.push(policy);
                    }
                }
            }
            self.diagnostics.extend(rebase(reader.diagnostics, at));
        }
    }

    /// The bytes of the file `name` of `kind` (at `at` in findings): `None` with a finding where it
    /// is not read, `Some(Err(()))` with a finding where the files read so far are over
    /// [`MAX_TOTAL_BYTES`], and no further file is read.
    fn bytes(
        &mut self,
        real_base: &Path,
        name: &str,
        at: &str,
        kind: FileKind,
    ) -> Option<Result<Vec<u8>, ()>> {
        if let Some(defect) = path_defect(name, kind) {
            self.diagnostics
                .push(Diagnostic::new(Code::File, at, defect));
            return None;
        }
        let real = match self.base.join(name).canonicalize() {
            Ok(real) => real,
            Err(error) => {
                self.diagnostics.push(cannot_read(at, &error));
                return None;
            }
        };
        if !real.starts_with(real_base) {
            self.diagnostics.push(Diagnostic::new(
                Code::File,
                at,
                "the file leaves the ecosystem file's directory through a symbolic link",
            ));
            return None;
        }
        if !real.is_file() {
            self.diagnostics.push(Diagnostic::new(
                Code::File,
                at,
                "the file is not a regular file",
            ));
            return None;
        }
        let left = MAX_TOTAL_BYTES.saturating_sub(self.read);
        let bytes = match read_bounded(&real, MAX_INPUT_BYTES.min(left)) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.diagnostics.push(cannot_read(at, &error));
                return None;
            }
        };
        if bytes.len() > MAX_INPUT_BYTES {
            self.diagnostics.extend(rebase(too_large(), at));
            return None;
        }
        self.read += bytes.len();
        if self.read > MAX_TOTAL_BYTES {
            self.diagnostics.push(Diagnostic::new(
                Code::InputSize,
                at,
                format!("the files read are over {MAX_TOTAL_BYTES} bytes (64 MiB) together"),
            ));
            return Some(Err(()));
        }
        Some(Ok(bytes))
    }
}

/// `diagnostics` of a system file, their root `$` replaced by `at`, the file's place in the
/// ecosystem file.
fn rebase(diagnostics: Vec<Diagnostic>, at: &str) -> Vec<Diagnostic> {
    diagnostics
        .into_iter()
        .map(|d| {
            let rest = d.path.strip_prefix('$').unwrap_or(&d.path);
            Diagnostic::new(d.code, format!("{at}{rest}"), d.message)
        })
        .collect()
}

/// The YAML tree of one file's bytes: over [`MAX_INPUT_BYTES`] is TS-INPUT-SIZE, bytes that are
/// not UTF-8 are TS-YAML, and the rest is [`parse_str`].
fn parse_bytes(bytes: &[u8]) -> Result<Node, Vec<Diagnostic>> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(too_large());
    }
    let text = std::str::from_utf8(bytes).map_err(|error| {
        vec![Diagnostic::new(
            Code::Yaml,
            "$",
            format!(
                "the input is not UTF-8 (byte {} is not part of a character)",
                error.valid_up_to()
            ),
        )]
    })?;
    parse_str(text)
}

/// The YAML tree of one file's text, without tags and without a key given twice.
fn parse_str(text: &str) -> Result<Node, Vec<Diagnostic>> {
    if text.len() > MAX_INPUT_BYTES {
        return Err(too_large());
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if let Err(line) = scan_flow(text, MAX_FLOW_DEPTH) {
        return Err(vec![Diagnostic::new(
            Code::InputSize,
            "$",
            format!("flow collections nest deeper than {MAX_FLOW_DEPTH} at line {line}"),
        )]);
    }
    // The tag pass reads the text on its own thread while the first parser reads it here: the
    // two passes share nothing, each costs about as much as the other, and the first parser's
    // finding still comes first (design § 16, § 22 R28). When the thread cannot be started, the
    // tag pass runs here after the first parser, and only on text the first parser accepts
    // (R28 (7)).
    let (node, tag) = std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .name("topospec-yaml-tags".to_string())
            .spawn_scoped(scope, || crate::yaml_tag::first_tag(text));
        let node = serde_yaml_ng::from_str::<Node>(text);
        let tag = match thread {
            Ok(thread) => thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            Err(_) if node.is_ok() => crate::yaml_tag::first_tag(text),
            Err(_) => Ok(None),
        };
        (node, tag)
    });
    let node = node.map_err(|error| vec![Diagnostic::new(Code::Yaml, "$", error.to_string())])?;
    match tag {
        Ok(None) => {}
        Ok(Some(tag)) => {
            return Err(vec![Diagnostic::new(
                Code::Yaml,
                "$",
                format!(
                    "a YAML tag ({}) at line {} column {} is not part of the format",
                    tag.tag, tag.line, tag.column
                ),
            )]);
        }
        Err(error) => {
            return Err(vec![Diagnostic::new(
                Code::Yaml,
                "$",
                format!("the tag check cannot read the text: {error}"),
            )]);
        }
    }

    let mut diagnostics = Vec::new();
    duplicate_keys(&node, "$", &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(canonical_order(diagnostics));
    }
    Ok(node)
}

/// A YAML tree that keeps every entry of a mapping, duplicates included.
#[derive(Debug, Clone, PartialEq)]
enum Node {
    Null,
    Bool(bool),
    /// An integer, in decimal.
    Int(String),
    /// A float, rendered so that it never reads as an integer (`1.0`, not `1`).
    Float(String),
    Str(String),
    Seq(Vec<Node>),
    Map(Vec<(Node, Node)>),
}

impl Node {
    /// How a key or a scalar reads in a message.
    fn describe(&self) -> String {
        match self {
            Node::Null => "null".to_string(),
            Node::Bool(b) => b.to_string(),
            Node::Int(n) | Node::Float(n) => n.clone(),
            Node::Str(s) => s.clone(),
            Node::Seq(_) => "a list".to_string(),
            Node::Map(_) => "a mapping".to_string(),
        }
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a YAML value")
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Node, E> {
        Ok(Node::Bool(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Node, E> {
        Ok(Node::Int(v.to_string()))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Node, E> {
        Ok(Node::Int(v.to_string()))
    }

    fn visit_i128<E: de::Error>(self, v: i128) -> Result<Node, E> {
        Ok(Node::Int(v.to_string()))
    }

    fn visit_u128<E: de::Error>(self, v: u128) -> Result<Node, E> {
        Ok(Node::Int(v.to_string()))
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Node, E> {
        Ok(Node::Float(format!("{v:?}")))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Node, E> {
        Ok(Node::Str(v.to_string()))
    }

    fn visit_string<E: de::Error>(self, v: String) -> Result<Node, E> {
        Ok(Node::Str(v))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Node, D::Error> {
        Node::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Node, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Node::Seq(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Node, A::Error> {
        let mut entries = Vec::new();
        while let Some((key, value)) = map.next_entry()? {
            entries.push((key, value));
        }
        Ok(Node::Map(entries))
    }

    fn visit_enum<A: de::EnumAccess<'de>>(self, _data: A) -> Result<Node, A::Error> {
        Err(de::Error::custom("a YAML tag is not part of the format"))
    }
}

/// The label of a list item in a path: its `id`, else its `name`, else its index.
fn item_label(item: &Node, index: usize) -> String {
    if let Node::Map(entries) = item {
        for key in ["id", "name"] {
            let found = entries.iter().find_map(|(k, v)| match (k, v) {
                (Node::Str(k), Node::Str(v)) if k == key && !v.is_empty() => Some(v.clone()),
                _ => None,
            });
            if let Some(label) = found {
                return label;
            }
        }
    }
    index.to_string()
}

/// Reports each key given more than once in a mapping of `node`, at any depth.
fn duplicate_keys(node: &Node, path: &str, diagnostics: &mut Vec<Diagnostic>) {
    match node {
        Node::Map(entries) => {
            for (index, (key, _)) in entries.iter().enumerate() {
                let first = entries.iter().position(|(k, _)| k == key) == Some(index);
                let count = entries.iter().filter(|(k, _)| k == key).count();
                if first && count > 1 {
                    diagnostics.push(Diagnostic::new(
                        Code::DuplicateKey,
                        path,
                        format!("key `{}` is given {count} times", key.describe()),
                    ));
                }
            }
            for (key, value) in entries {
                duplicate_keys(value, &format!("{path}.{}", key.describe()), diagnostics);
            }
        }
        Node::Seq(items) => {
            for (index, item) in items.iter().enumerate() {
                duplicate_keys(
                    item,
                    &format!("{path}[{}]", item_label(item, index)),
                    diagnostics,
                );
            }
        }
        _ => {}
    }
}

/// Reads the tree field by field, collecting every `TS-SCHEMA` finding.
#[derive(Default)]
struct Reader {
    diagnostics: Vec<Diagnostic>,
    /// Whether the document was read from a file on disk, whose directory holds its system files.
    from_disk: bool,
}

/// The root document: its topology, without the systems of its system files, and the system
/// files it names, each as its path in findings and its name.
struct Root {
    topology: Option<Topology>,
    files: Vec<(String, String)>,
    policy_files: Vec<(String, String)>,
}

/// The entries of one mapping and its path.
struct Fields<'a> {
    entries: &'a [(Node, Node)],
    path: String,
}

impl<'a> Fields<'a> {
    fn get(&self, key: &str) -> Option<&'a Node> {
        self.entries
            .iter()
            .find(|(k, _)| matches!(k, Node::Str(k) if k == key))
            .map(|(_, v)| v)
            .filter(|v| **v != Node::Null)
    }

    fn at(&self, key: &str) -> String {
        format!("{}.{key}", self.path)
    }
}

impl Reader {
    fn report(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::new(Code::Schema, path, message));
    }

    /// The fields of `node`, a mapping with no key outside `allowed`.
    fn fields<'a>(&mut self, node: &'a Node, path: &str, allowed: &[&str]) -> Option<Fields<'a>> {
        let Node::Map(entries) = node else {
            self.report(path, "expected a mapping");
            return None;
        };
        for (key, _) in entries {
            match key {
                Node::Str(k) if allowed.contains(&k.as_str()) => {}
                Node::Str(k) => self.report(format!("{path}.{k}"), "unknown field"),
                other => self.report(path, format!("key `{}` is not a string", other.describe())),
            }
        }
        Some(Fields {
            entries,
            path: path.to_string(),
        })
    }

    /// A non-empty string, or `None` with a finding.
    fn string_value(&mut self, node: &Node, path: &str) -> Option<String> {
        match node {
            Node::Str(s) if s.trim().is_empty() => {
                self.report(path, "must not be empty");
                None
            }
            Node::Str(s) => Some(s.clone()),
            _ => {
                self.report(path, "expected a string");
                None
            }
        }
    }

    fn required(&mut self, fields: &Fields<'_>, key: &str) -> Option<String> {
        match fields.get(key) {
            Some(node) => self.string_value(node, &fields.at(key)),
            None => {
                self.report(fields.at(key), "required field is missing");
                None
            }
        }
    }

    /// An optional string: `Ok(None)` when absent, `Err(())` when present and wrong.
    fn optional(&mut self, fields: &Fields<'_>, key: &str) -> Result<Option<String>, ()> {
        match fields.get(key) {
            Some(node) => self.string_value(node, &fields.at(key)).map(Some).ok_or(()),
            None => Ok(None),
        }
    }

    fn one_of<T: Copy>(
        &mut self,
        value: Option<String>,
        path: String,
        all: &[T],
        wire: fn(T) -> &'static str,
    ) -> Option<T> {
        let value = value?;
        let found = all.iter().copied().find(|v| wire(*v) == value);
        if found.is_none() {
            let names: Vec<&str> = all.iter().map(|v| wire(*v)).collect();
            self.report(
                path,
                format!("`{value}` is not one of: {}", names.join(", ")),
            );
        }
        found
    }

    fn required_enum<T: Copy>(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        all: &[T],
        wire: fn(T) -> &'static str,
    ) -> Option<T> {
        let value = self.required(fields, key);
        self.one_of(value, fields.at(key), all, wire)
    }

    /// The items of a list field, each with its path; an absent field is an empty list.
    fn list<'a>(
        &mut self,
        fields: &Fields<'a>,
        key: &str,
        required: bool,
    ) -> Vec<(String, &'a Node)> {
        match fields.get(key) {
            Some(Node::Seq(items)) => items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    (
                        format!("{}[{}]", fields.at(key), item_label(item, index)),
                        item,
                    )
                })
                .collect(),
            Some(_) => {
                self.report(fields.at(key), "expected a list");
                Vec::new()
            }
            None if required => {
                self.report(fields.at(key), "required field is missing");
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    /// The schema of the document `top`. Without the known schema the format is unknown: its
    /// finding replaces every other finding of the document.
    fn schema(&mut self, top: &Fields<'_>) -> Option<String> {
        let mut schema_reader = Reader::default();
        match schema_reader.required(top, "schema") {
            Some(schema) if schema == SCHEMA => Some(schema),
            Some(schema) => {
                self.diagnostics = vec![Diagnostic::new(
                    Code::Schema,
                    top.at("schema"),
                    format!("unsupported schema `{schema}`; this release reads `{SCHEMA}`"),
                )];
                None
            }
            None => {
                self.diagnostics = schema_reader.diagnostics;
                None
            }
        }
    }

    /// The files of `kind` the ecosystem file names: each a non-empty string, with its path in
    /// findings. Text not read from disk names none (TS-FILE).
    fn named_files(&mut self, top: &Fields<'_>, kind: FileKind) -> Vec<(String, String)> {
        let Some(node) = top.get(kind.key()) else {
            return Vec::new();
        };
        let path = top.at(kind.key());
        if !self.from_disk {
            self.diagnostics.push(Diagnostic::new(
                Code::File,
                path,
                format!("{} files are read only from a file on disk", kind.noun()),
            ));
            return Vec::new();
        }
        let Node::Seq(items) = node else {
            self.report(path, "expected a list");
            return Vec::new();
        };
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let name = self.string_value(item, &format!("{path}[{index}]"))?;
                Some((format!("{path}[{name}]"), name))
            })
            .collect()
    }

    /// A system file: its schema and its systems, nothing else.
    fn system_file(&mut self, node: &Node) -> Option<Vec<System>> {
        let top = self.fields(node, "$", &["schema", "systems"])?;
        self.schema(&top)?;
        let systems: Vec<Option<System>> = self
            .list(&top, "systems", true)
            .into_iter()
            .map(|(path, item)| self.system(item, &path))
            .collect();
        systems.into_iter().collect()
    }

    /// A policy file: its schema and its policies, nothing else.
    fn policy_file(&mut self, node: &Node) -> Option<Vec<Policy>> {
        let top = self.fields(node, "$", &["schema", "policies"])?;
        self.schema(&top)?;
        self.policies(&top, true)
    }

    /// The policies of the document `top`, or `None` where one is refused.
    fn policies(&mut self, top: &Fields<'_>, required: bool) -> Option<Vec<Policy>> {
        let policies: Vec<Option<Policy>> = self
            .list(top, "policies", required)
            .into_iter()
            .map(|(path, item)| self.policy(item, &path))
            .collect();
        policies.into_iter().collect()
    }

    fn topology(&mut self, node: &Node) -> Option<Root> {
        let top = self.fields(
            node,
            "$",
            &[
                "schema",
                "ecosystem",
                "system_files",
                "policy_files",
                "systems",
                "aliases",
                "relationships",
                "policies",
                "exceptions",
                "approvals",
            ],
        )?;
        let schema = self.schema(&top)?;

        let ecosystem = match top.get("ecosystem") {
            Some(node) => self.ecosystem(node, "$.ecosystem"),
            None => {
                self.report("$.ecosystem", "required field is missing");
                None
            }
        };
        let files = self.named_files(&top, FileKind::System);
        let policy_files = self.named_files(&top, FileKind::Policy);
        // An ecosystem file that names system files may hold no systems of its own.
        let systems_required = top.get("system_files").is_none();
        let systems: Vec<Option<System>> = self
            .list(&top, "systems", systems_required)
            .into_iter()
            .map(|(path, item)| self.system(item, &path))
            .collect();
        let aliases: Vec<Option<Alias>> = self
            .list(&top, "aliases", false)
            .into_iter()
            .map(|(path, item)| self.alias(item, &path))
            .collect();
        let relationships: Vec<Option<Relationship>> = self
            .list(&top, "relationships", false)
            .into_iter()
            .map(|(path, item)| self.relationship(item, &path))
            .collect();
        let policies = self.policies(&top, false);
        let exceptions: Vec<Option<Exception>> = self
            .list(&top, "exceptions", false)
            .into_iter()
            .map(|(path, item)| self.exception(item, &path))
            .collect();
        let approvals: Vec<Option<Approval>> = self
            .list(&top, "approvals", false)
            .into_iter()
            .map(|(path, item)| self.approval(item, &path, &[ApprovalSubjectKind::Exception]))
            .collect();

        let topology = (|| {
            Some(Topology {
                schema,
                ecosystem: ecosystem?,
                systems: systems.into_iter().collect::<Option<_>>()?,
                aliases: aliases.into_iter().collect::<Option<_>>()?,
                relationships: relationships.into_iter().collect::<Option<_>>()?,
                policies: policies?,
                exceptions: exceptions.into_iter().collect::<Option<_>>()?,
                approvals: approvals.into_iter().collect::<Option<_>>()?,
            })
        })();
        Some(Root {
            topology,
            files,
            policy_files,
        })
    }

    /// A policy document (§ 9.1, `docs/policy.md`).
    fn policy(&mut self, node: &Node, path: &str) -> Option<Policy> {
        let f = self.fields(
            node,
            path,
            &["id", "select", "assert", "severity", "mode", "explanation"],
        )?;
        let id = self.required(&f, "id");
        let select = match f.get("select") {
            Some(node) => self.selector(node, &f.at("select")),
            None => {
                self.report(f.at("select"), "required field is missing");
                None
            }
        };
        let predicate = match f.get("assert") {
            Some(node) => self.predicate(node, &f.at("assert")),
            None => {
                self.report(f.at("assert"), "required field is missing");
                None
            }
        };
        let severity = self.required_enum(&f, "severity", Severity::ALL, Severity::as_str);
        let mode = self.required_enum(&f, "mode", Mode::ALL, Mode::as_str);
        let explanation = self.required(&f, "explanation");
        let (select, predicate) = (select?, predicate?);
        if matches!(predicate, Predicate::Graph(_)) && select.source_layers.is_some() {
            self.report(
                f.at("select"),
                "`graph: acyclic` judges the whole projection and takes no source layers",
            );
            return None;
        }
        if let Some((key, message)) = never_reports(&select, &predicate) {
            self.report(format!("{}.{key}", f.at("assert")), message);
            return None;
        }
        Some(Policy {
            id: id?,
            select,
            predicate,
            severity: severity?,
            mode: mode?,
            explanation: explanation?,
        })
    }

    /// The values of the list `node` at `path`, each one of `all`.
    fn enum_list<T: Copy>(
        &mut self,
        node: &Node,
        path: &str,
        all: &[T],
        wire: fn(T) -> &'static str,
    ) -> Option<Vec<T>> {
        let Node::Seq(items) = node else {
            self.report(path, "expected a list");
            return None;
        };
        let values: Vec<Option<T>> = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let at = format!("{path}[{index}]");
                let value = self.string_value(item, &at);
                self.one_of(value, at, all, wire)
            })
            .collect();
        values.into_iter().collect()
    }

    fn selector(&mut self, node: &Node, path: &str) -> Option<Selector> {
        let f = self.fields(node, path, &["edge_types", "source_layer", "source_layers"])?;
        let edge_types = match f.get("edge_types") {
            Some(node) => {
                let at = f.at("edge_types");
                match self.enum_list(node, &at, EdgeType::ALL, EdgeType::as_str) {
                    Some(types) if types.is_empty() => {
                        self.report(at, "must not be empty");
                        None
                    }
                    other => other,
                }
            }
            None => {
                self.report(f.at("edge_types"), "required field is missing");
                None
            }
        };
        if f.get("source_layer").is_some() && f.get("source_layers").is_some() {
            self.report(
                path,
                "`source_layer` and `source_layers` exclude each other",
            );
            return None;
        }
        let source_layers = if let Some(node) = f.get("source_layers") {
            let at = f.at("source_layers");
            let layers = self.enum_list(node, &at, Layer::ALL, Layer::as_str)?;
            if layers.is_empty() {
                self.report(at, "must not be empty");
                return None;
            }
            Some(layers)
        } else if f.get("source_layer").is_some() {
            let value = self.required(&f, "source_layer");
            Some(vec![self.one_of(
                value,
                f.at("source_layer"),
                Layer::ALL,
                Layer::as_str,
            )?])
        } else {
            None
        };
        Some(Selector {
            edge_types: edge_types?,
            source_layers,
        })
    }

    fn predicate(&mut self, node: &Node, path: &str) -> Option<Predicate> {
        const PREDICATES: [&str; 3] = ["graph", "target_layers", "reachable_layers"];
        let f = self.fields(node, path, &PREDICATES)?;
        let given: Vec<&str> = PREDICATES
            .into_iter()
            .filter(|key| f.get(key).is_some())
            .collect();
        let [key] = given[..] else {
            self.report(
                path,
                "exactly one predicate is required: graph, target_layers or reachable_layers",
            );
            return None;
        };
        let value = f.get(key).expect("the predicate is given");
        let at = f.at(key);
        match key {
            "graph" => {
                let property = self.string_value(value, &at);
                self.one_of(property, at, GraphProperty::ALL, GraphProperty::as_str)
                    .map(Predicate::Graph)
            }
            "target_layers" => match value {
                Node::Seq(_) => self
                    .enum_list(value, &at, Layer::ALL, Layer::as_str)
                    .map(|list| Predicate::TargetLayers(TargetLayers::List(list))),
                Node::Map(entries) if entries.is_empty() => {
                    self.report(at, "must not be empty");
                    None
                }
                Node::Map(_) => {
                    let names: Vec<&str> = Layer::ALL.iter().map(|l| l.as_str()).collect();
                    let rows = self.fields(value, &at, &names)?;
                    let matrix: Vec<Option<(Layer, Vec<Layer>)>> = Layer::ALL
                        .iter()
                        .filter_map(|layer| {
                            let row = rows.get(layer.as_str())?;
                            let allowed = self.enum_list(
                                row,
                                &rows.at(layer.as_str()),
                                Layer::ALL,
                                Layer::as_str,
                            );
                            Some(allowed.map(|allowed| (*layer, allowed)))
                        })
                        .collect();
                    let matrix: Option<BTreeMap<Layer, Vec<Layer>>> = matrix.into_iter().collect();
                    // A mapping of unknown keys only has no row; its keys are reported above.
                    matrix
                        .filter(|rows| !rows.is_empty())
                        .map(|rows| Predicate::TargetLayers(TargetLayers::Matrix(rows)))
                }
                _ => {
                    self.report(
                        at,
                        "expected a list of layers or a mapping from a layer to a list of layers",
                    );
                    None
                }
            },
            _ => self
                .enum_list(value, &at, Layer::ALL, Layer::as_str)
                .map(Predicate::ReachableLayers),
        }
    }

    fn ecosystem(&mut self, node: &Node, path: &str) -> Option<Ecosystem> {
        let f = self.fields(
            node,
            path,
            &[
                "id",
                "name",
                "purpose",
                "system_lifecycle",
                "assessments",
                "approval_rules",
            ],
        )?;
        let id = self.required(&f, "id");
        let name = self.optional(&f, "name");
        let purpose = self.optional(&f, "purpose");
        let system_lifecycle = match f.get("system_lifecycle") {
            Some(node) => self
                .system_lifecycle(node, &f.at("system_lifecycle"))
                .map(Some)
                .ok_or(()),
            None => Ok(None),
        };
        let kinds: Vec<Option<AssessmentKind>> = self
            .list(&f, "assessments", false)
            .into_iter()
            .map(|(path, item)| self.assessment_kind(item, &path))
            .collect();
        let kinds: Option<Vec<AssessmentKind>> = kinds.into_iter().collect();
        if let Some(kinds) = &kinds {
            self.unique(
                kinds.iter().map(|k| k.name.as_str()),
                &f.at("assessments"),
                "assessment",
            );
        }
        let rules: Vec<Option<ApprovalRule>> = self
            .list(&f, "approval_rules", false)
            .into_iter()
            .map(|(path, item)| self.approval_rule(item, &path))
            .collect();
        let rules: Option<Vec<ApprovalRule>> = rules.into_iter().collect();
        let rules = rules.filter(|rules| {
            self.unique(
                rules.iter().map(|r| r.subject.as_str()),
                &f.at("approval_rules"),
                "approval rule for",
            )
        });
        Some(Ecosystem {
            id: id?,
            name: name.ok()?,
            purpose: purpose.ok()?,
            system_lifecycle: system_lifecycle.ok()?,
            assessments: kinds?,
            approval_rules: rules?,
        })
    }

    /// Reports each name `names` holds more than once, at `<path>[<name>]`: "<what> `<name>` is
    /// declared <n> times". Returns whether every name is unique.
    fn unique<'a>(&mut self, names: impl Iterator<Item = &'a str>, path: &str, what: &str) -> bool {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for name in names {
            *counts.entry(name).or_default() += 1;
        }
        let mut unique = true;
        for (name, count) in counts {
            if count > 1 {
                self.report(
                    format!("{path}[{name}]"),
                    format!("{what} `{name}` is declared {count} times"),
                );
                unique = false;
            }
        }
        unique
    }

    /// A list of non-empty strings at `key`; absent is an empty list.
    fn strings(&mut self, fields: &Fields<'_>, key: &str) -> Option<Vec<String>> {
        let items = self.list(fields, key, false);
        if fields.get(key).is_some_and(|n| !matches!(n, Node::Seq(_))) {
            return None;
        }
        let values: Vec<Option<String>> = items
            .iter()
            .enumerate()
            .map(|(index, (_, item))| {
                self.string_value(item, &format!("{}[{index}]", fields.at(key)))
            })
            .collect();
        values.into_iter().collect()
    }

    /// A reading: a non-empty string, or a YAML boolean read as `true` or `false`, so that the
    /// readings `[true, false, later]` need no quotes (design § 22 R30).
    fn reading(&mut self, node: &Node, path: &str) -> Option<String> {
        match node {
            Node::Bool(b) => Some(b.to_string()),
            other => self.string_value(other, path),
        }
    }

    /// The lifecycle an ecosystem declares (`docs/format.md` "Declared lifecycle"): at least one
    /// state, each named once; transitions between declared states, each listed once, none
    /// leaving a terminal state.
    fn system_lifecycle(&mut self, node: &Node, path: &str) -> Option<SystemLifecycle> {
        let f = self.fields(node, path, &["states", "transitions"])?;
        let items = self.list(&f, "states", true);
        if items.is_empty() && matches!(f.get("states"), Some(Node::Seq(_))) {
            self.report(f.at("states"), "must not be empty");
        }
        let states: Vec<Option<DeclaredState>> = items
            .into_iter()
            .map(|(path, item)| self.declared_state(item, &path))
            .collect();
        let transitions: Vec<Option<DeclaredTransition>> = self
            .list(&f, "transitions", false)
            .into_iter()
            .map(|(path, item)| self.declared_transition(item, &path))
            .collect();
        let states: Vec<DeclaredState> = states.into_iter().collect::<Option<_>>()?;
        if states.is_empty() {
            return None;
        }
        let unique = self.unique(
            states.iter().map(|s| s.name.as_str()),
            &f.at("states"),
            "state",
        );
        let transitions: Vec<DeclaredTransition> =
            transitions.into_iter().collect::<Option<_>>()?;
        let mut sound = unique;
        let mut seen: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for (index, t) in transitions.iter().enumerate() {
            let at = format!("{}[{index}]", f.at("transitions"));
            for (key, name) in [("from", &t.from), ("to", &t.to)] {
                if !states.iter().any(|s| &s.name == name) {
                    self.report(
                        format!("{at}.{key}"),
                        format!("`{name}` is not a declared state"),
                    );
                    sound = false;
                }
            }
            if states.iter().any(|s| s.name == t.from && s.terminal) {
                self.report(
                    format!("{at}.from"),
                    format!("`{}` is terminal; no transition leaves it", t.from),
                );
                sound = false;
            }
            *seen.entry((&t.from, &t.to)).or_default() += 1;
        }
        for ((from, to), count) in seen {
            if count > 1 {
                self.report(
                    f.at("transitions"),
                    format!("the transition from `{from}` to `{to}` is declared {count} times"),
                );
                sound = false;
            }
        }
        sound.then_some(SystemLifecycle {
            states,
            transitions,
        })
    }

    fn declared_state(&mut self, node: &Node, path: &str) -> Option<DeclaredState> {
        let f = self.fields(
            node,
            path,
            &["name", "requirements", "organization", "terminal"],
        )?;
        let name = self.required(&f, "name");
        let requirements = self.strings(&f, "requirements");
        let organization = self.optional(&f, "organization");
        let terminal = match f.get("terminal") {
            None => Some(false),
            Some(Node::Bool(b)) => Some(*b),
            Some(_) => {
                self.report(f.at("terminal"), "expected true or false");
                None
            }
        };
        Some(DeclaredState {
            name: name?,
            requirements: requirements?,
            organization: organization.ok()?,
            terminal: terminal?,
        })
    }

    fn declared_transition(&mut self, node: &Node, path: &str) -> Option<DeclaredTransition> {
        let f = self.fields(node, path, &["from", "to", "requirements", "note"])?;
        let from = self.required(&f, "from");
        let to = self.required(&f, "to");
        let requirements = self.strings(&f, "requirements");
        let note = self.optional(&f, "note");
        Some(DeclaredTransition {
            from: from?,
            to: to?,
            requirements: requirements?,
            note: note.ok()?,
        })
    }

    /// An assessment an ecosystem declares: its name and at least one reading, each once.
    fn assessment_kind(&mut self, node: &Node, path: &str) -> Option<AssessmentKind> {
        let f = self.fields(node, path, &["name", "readings"])?;
        let name = self.required(&f, "name");
        let at = f.at("readings");
        let readings = match f.get("readings") {
            Some(Node::Seq(items)) if items.is_empty() => {
                self.report(&at, "must not be empty");
                None
            }
            Some(Node::Seq(items)) => {
                let values: Vec<Option<String>> = items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| self.reading(item, &format!("{at}[{index}]")))
                    .collect();
                let values: Option<Vec<String>> = values.into_iter().collect();
                values
                    .filter(|values| self.unique(values.iter().map(String::as_str), &at, "reading"))
            }
            Some(_) => {
                self.report(&at, "expected a list");
                None
            }
            None => {
                self.report(&at, "required field is missing");
                None
            }
        };
        Some(AssessmentKind {
            name: name?,
            readings: readings?,
        })
    }

    /// An assessment a system records: the name, the reading and the reason, all required.
    fn assessment(&mut self, node: &Node, path: &str) -> Option<Assessment> {
        let f = self.fields(node, path, &["name", "reading", "reason"])?;
        let name = self.required(&f, "name");
        let reading = match f.get("reading") {
            Some(node) => self.reading(node, &f.at("reading")),
            None => {
                self.report(f.at("reading"), "required field is missing");
                None
            }
        };
        let reason = self.required(&f, "reason");
        Some(Assessment {
            name: name?,
            reading: reading?,
            reason: reason?,
        })
    }

    /// An approval rule (design § 22 R31): the subject kind it governs and at least one approver,
    /// each `{role: owner_of_each_affected_system}` or `{owner: <owner>}`.
    fn approval_rule(&mut self, node: &Node, path: &str) -> Option<ApprovalRule> {
        let f = self.fields(node, path, &["subject", "approvers"])?;
        let subject = self.required_enum(
            &f,
            "subject",
            ApprovalSubjectKind::ALL,
            ApprovalSubjectKind::as_str,
        );
        let items = self.list(&f, "approvers", true);
        if items.is_empty() && matches!(f.get("approvers"), Some(Node::Seq(_))) {
            self.report(f.at("approvers"), "must not be empty");
        }
        let approvers: Vec<Option<Approver>> = items
            .into_iter()
            .map(|(path, item)| self.approver(item, &path))
            .collect();
        let approvers: Vec<Approver> = approvers.into_iter().collect::<Option<_>>()?;
        if approvers.is_empty() {
            return None;
        }
        Some(ApprovalRule {
            subject: subject?,
            approvers,
        })
    }

    fn approver(&mut self, node: &Node, path: &str) -> Option<Approver> {
        let f = self.fields(node, path, &["role", "owner"])?;
        match (f.get("role"), f.get("owner")) {
            (Some(_), None) => {
                let role = self.required(&f, "role");
                self.one_of(role, f.at("role"), ApproverRole::ALL, ApproverRole::as_str)
                    .map(|role| Approver::Role { role })
            }
            (None, Some(_)) => self
                .required_id(&f, "owner")
                .map(|owner| Approver::Owner { owner }),
            _ => {
                self.report(path, "exactly one of `role` and `owner` is required");
                None
            }
        }
    }

    /// A time `YYYY-MM-DDTHH:MM:SSZ` at `key`, required.
    fn time(&mut self, fields: &Fields<'_>, key: &str) -> Option<String> {
        let value = self.required(fields, key)?;
        if crate::approval::parse_time(&value).is_none() {
            self.report(
                fields.at(key),
                format!("`{value}` is not a UTC time `YYYY-MM-DDTHH:MM:SSZ`"),
            );
            return None;
        }
        Some(value)
    }

    /// An exception (§ 9.4, design § 22 R31): the policy it deviates from, its scope, the
    /// rationale, the IDs of its approvals, the revision it was created at and its expiry.
    fn exception(&mut self, node: &Node, path: &str) -> Option<Exception> {
        let f = self.fields(
            node,
            path,
            &[
                "id",
                "policy_id",
                "scope",
                "rationale",
                "approval",
                "created_revision",
                "expiry",
            ],
        )?;
        let id = self.required(&f, "id");
        let policy_id = self.required(&f, "policy_id");
        let scope = match f.get("scope") {
            Some(node) => {
                let at = f.at("scope");
                self.fields(node, &at, &["kind", "id"]).and_then(|s| {
                    let kind = self.required_enum(
                        &s,
                        "kind",
                        ExceptionScopeKind::ALL,
                        ExceptionScopeKind::as_str,
                    );
                    let id = self.required(&s, "id");
                    Some(ExceptionScope {
                        kind: kind?,
                        id: id?,
                    })
                })
            }
            None => {
                self.report(f.at("scope"), "required field is missing");
                None
            }
        };
        let rationale = self.required(&f, "rationale");
        let approval = self.strings(&f, "approval");
        let created_revision = self.required(&f, "created_revision");
        let expiry = self.time(&f, "expiry");
        Some(Exception {
            id: id?,
            policy_id: policy_id?,
            scope: scope?,
            rationale: rationale?,
            approval: approval?,
            created_revision: created_revision?,
            expiry: expiry?,
        })
    }

    /// An approval (design § 22 R31) whose subject is of one of the kinds `subjects`: an
    /// exception's in the topology, a change's transitions or other operations in a change file.
    fn approval(
        &mut self,
        node: &Node,
        path: &str,
        subjects: &[ApprovalSubjectKind],
    ) -> Option<Approval> {
        let f = self.fields(
            node,
            path,
            &["id", "approver", "subject", "revision", "approved_at"],
        )?;
        let id = self.required_id(&f, "id");
        let approver = self.required_id(&f, "approver");
        let subject = match f.get("subject") {
            Some(node) => {
                let at = f.at("subject");
                self.fields(node, &at, &["kind", "id"]).and_then(|s| {
                    let kind = self.required(&s, "kind");
                    let kind = self.one_of(kind, s.at("kind"), subjects, |k| k.as_str());
                    let id = self.required_id(&s, "id");
                    Some(ApprovalSubject {
                        kind: kind?,
                        id: id?,
                    })
                })
            }
            None => {
                self.report(f.at("subject"), "required field is missing");
                None
            }
        };
        let revision = self.required(&f, "revision");
        let approved_at = self.time(&f, "approved_at");
        Some(Approval {
            id: id?,
            approver: approver?,
            subject: subject?,
            revision: revision?,
            approved_at: approved_at?,
        })
    }

    fn system(&mut self, node: &Node, path: &str) -> Option<System> {
        let f = self.fields(
            node,
            path,
            &[
                "id",
                "name",
                "kind",
                "domain",
                "layer",
                "lifecycle",
                "owner",
                "purpose",
                "bindings",
                "capabilities",
                "contracts",
                "assessments",
            ],
        )?;
        let id = self.required(&f, "id");
        let name = self.optional(&f, "name");
        let kind = self.required_enum(&f, "kind", SystemKind::ALL, SystemKind::as_str);
        let domain = self.required(&f, "domain");
        let layer = match self.optional(&f, "layer") {
            Ok(Some(value)) => self
                .one_of(Some(value), f.at("layer"), Layer::ALL, Layer::as_str)
                .map(Some)
                .ok_or(()),
            other => other.map(|_| None),
        };
        // A state of the lifecycle the ecosystem declares, or of the six default ones: checked
        // against the ecosystem after the whole topology is read (`crate::lifecycle`).
        let lifecycle = self.required(&f, "lifecycle");
        let owner = self.required(&f, "owner");
        let purpose = self.required(&f, "purpose");
        let bindings: Vec<Option<Binding>> = self
            .list(&f, "bindings", false)
            .into_iter()
            .map(|(path, item)| self.binding(item, &path))
            .collect();
        let capabilities: Vec<Option<Capability>> = self
            .list(&f, "capabilities", false)
            .into_iter()
            .map(|(path, item)| self.capability(item, &path))
            .collect();
        let contracts: Vec<Option<Contract>> = self
            .list(&f, "contracts", false)
            .into_iter()
            .map(|(path, item)| self.contract(item, &path))
            .collect();
        let assessments: Vec<Option<Assessment>> = self
            .list(&f, "assessments", false)
            .into_iter()
            .map(|(path, item)| self.assessment(item, &path))
            .collect();
        let assessments: Option<Vec<Assessment>> = assessments.into_iter().collect();
        let assessments = assessments.filter(|list| {
            self.unique(
                list.iter().map(|a| a.name.as_str()),
                &f.at("assessments"),
                "assessment",
            )
        });
        Some(System {
            id: id?,
            name: name.ok()?,
            kind: kind?,
            domain: domain?,
            layer: layer.ok()?,
            lifecycle: lifecycle?,
            owner: owner?,
            purpose: purpose?,
            bindings: bindings.into_iter().collect::<Option<_>>()?,
            capabilities: capabilities.into_iter().collect::<Option<_>>()?,
            contracts: contracts.into_iter().collect::<Option<_>>()?,
            assessments: assessments?,
        })
    }

    fn binding(&mut self, node: &Node, path: &str) -> Option<Binding> {
        let f = self.fields(node, path, &["id", "kind", "locator"])?;
        let id = self.required(&f, "id");
        let kind = self.required_enum(&f, "kind", BindingKind::ALL, BindingKind::as_str);
        let locator = self.required(&f, "locator");
        Some(Binding {
            id: id?,
            kind: kind?,
            locator: locator?,
        })
    }

    fn capability(&mut self, node: &Node, path: &str) -> Option<Capability> {
        let f = self.fields(node, path, &["id", "context"])?;
        let id = self.required(&f, "id");
        let context = self.required(&f, "context");
        Some(Capability {
            id: id?,
            context: context?,
        })
    }

    fn contract(&mut self, node: &Node, path: &str) -> Option<Contract> {
        let f = self.fields(node, path, &["id", "kind", "stability", "reference"])?;
        let id = self.required(&f, "id");
        let kind = self.required_enum(&f, "kind", ContractKind::ALL, ContractKind::as_str);
        let stability = self.required_enum(&f, "stability", Stability::ALL, Stability::as_str);
        let reference = self.required(&f, "reference");
        Some(Contract {
            id: id?,
            kind: kind?,
            stability: stability?,
            reference: reference?,
        })
    }

    fn alias(&mut self, node: &Node, path: &str) -> Option<Alias> {
        let f = self.fields(node, path, &["name", "target"])?;
        let name = self.required(&f, "name");
        let target = self.required(&f, "target");
        Some(Alias {
            name: name?,
            target: target?,
        })
    }

    fn relationship(&mut self, node: &Node, path: &str) -> Option<Relationship> {
        let f = self.fields(
            node,
            path,
            &["id", "type", "source", "target", "status", "justification"],
        )?;
        let id = self.required(&f, "id");
        let edge_type = self.required_enum(&f, "type", EdgeType::ALL, EdgeType::as_str);
        let source = self.endpoint(&f, "source");
        let target = self.endpoint(&f, "target");
        let status = match self.optional(&f, "status") {
            Ok(Some(value)) => self
                .one_of(
                    Some(value),
                    f.at("status"),
                    RelationshipStatus::ALL,
                    RelationshipStatus::as_str,
                )
                .map(Some)
                .ok_or(()),
            other => other.map(|_| None),
        };
        let justification = self.optional(&f, "justification");
        Some(Relationship {
            id: id?,
            edge_type: edge_type?,
            source: source?,
            target: target?,
            status: status.ok()?,
            justification: justification.ok()?,
        })
    }

    fn endpoint(&mut self, parent: &Fields<'_>, key: &str) -> Option<EndpointRef> {
        let path = parent.at(key);
        let Some(node) = parent.get(key) else {
            self.report(path, "required field is missing");
            return None;
        };
        let f = self.fields(node, &path, &["kind", "id"])?;
        let kind = self.required_enum(&f, "kind", EndpointKind::ALL, EndpointKind::as_str);
        let id = self.required(&f, "id");
        Some(EndpointRef {
            kind: kind?,
            id: id?,
        })
    }

    /// An ID field: a non-empty string in the character set of R11 (TS-ID-CHARS).
    fn required_id(&mut self, fields: &Fields<'_>, key: &str) -> Option<String> {
        let id = self.required(fields, key)?;
        if !is_id(&id) {
            self.diagnostics.push(Diagnostic::new(
                Code::IdChars,
                fields.at(key),
                format!(
                    "ID `{id}` is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`"
                ),
            ));
            return None;
        }
        Some(id)
    }

    /// A change file (`docs/change.md`): its schema and one change.
    fn change_file(&mut self, node: &Node) -> Option<Change> {
        let top = self.fields(node, "$", &["schema", "change"])?;
        self.schema(&top)?;
        let Some(node) = top.get("change") else {
            self.report("$.change", "required field is missing");
            return None;
        };
        let f = self.fields(
            node,
            "$.change",
            &["id", "base_revision", "actor", "operations", "approvals"],
        )?;
        let id = self.required_id(&f, "id");
        let base_revision = self.required(&f, "base_revision");
        let actor = self.required(&f, "actor");
        let items = self.list(&f, "operations", true);
        if items.is_empty() && matches!(f.get("operations"), Some(Node::Seq(_))) {
            self.report(f.at("operations"), "must not be empty");
        }
        let operations: Vec<Option<Operation>> = items
            .into_iter()
            .map(|(path, item)| self.operation(item, &path))
            .collect();
        let operations: Option<Vec<Operation>> = operations.into_iter().collect();
        let approvals: Vec<Option<Approval>> = self
            .list(&f, "approvals", false)
            .into_iter()
            .map(|(path, item)| {
                self.approval(
                    item,
                    &path,
                    &[ApprovalSubjectKind::Transition, ApprovalSubjectKind::Change],
                )
            })
            .collect();
        let approvals: Option<Vec<Approval>> = approvals.into_iter().collect();
        let approvals = approvals.filter(|list| {
            let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
            for approval in list {
                *counts.entry(&approval.id).or_default() += 1;
            }
            let mut unique = true;
            for (id, count) in counts.into_iter().filter(|(_, n)| *n > 1) {
                self.diagnostics.push(Diagnostic::new(
                    Code::DuplicateId,
                    format!("{}[{id}]", f.at("approvals")),
                    format!("ID `{id}` is declared {count} times"),
                ));
                unique = false;
            }
            unique
        });
        Some(Change {
            id: id?,
            base_revision: base_revision?,
            actor: actor?,
            operations: operations?,
            approvals: approvals?,
        })
    }

    /// One operation of a change: `relocate` and `transition` are the ones this release reads.
    fn operation(&mut self, node: &Node, path: &str) -> Option<Operation> {
        let op = match node {
            Node::Map(entries) => entries.iter().find_map(|(k, v)| match (k, v) {
                (Node::Str(k), Node::Str(v)) if k == "op" => Some(v.as_str()),
                _ => None,
            }),
            _ => None,
        };
        let keys: &[&str] = if op == Some("transition") {
            &["op", "system", "to"]
        } else {
            &["op", "system", "from", "to"]
        };
        let f = self.fields(node, path, keys)?;
        let op = self.required(&f, "op")?;
        if op == "transition" {
            let system = self.required_id(&f, "system");
            let to = self.required(&f, "to");
            return Some(Operation::Transition(Transition {
                system: system?,
                to: to?,
            }));
        }
        if op != "relocate" {
            self.report(
                f.at("op"),
                format!("`{op}` is not one of: relocate, transition (the other operations of § 11.2 are not read yet)"),
            );
            return None;
        }
        let system = self.required_id(&f, "system");
        let from = self.required(&f, "from");
        let to = self.required(&f, "to");
        let (system, from, to) = (system?, from?, to?);
        if from == to {
            self.report(
                f.at("to"),
                "`to` is the locator `from` names; a relocation moves a binding",
            );
            return None;
        }
        Some(Operation::Relocate(Relocation { system, from, to }))
    }
}

/// Reads a change file's text (`docs/change.md`), or the diagnostics that refuse it, sorted.
pub(crate) fn change_str(text: &str) -> Result<Change, Vec<Diagnostic>> {
    change_node(&parse_str(text)?)
}

/// Reads a change file from disk under the bound of every file (TS-INPUT-SIZE; TS-FILE when it
/// cannot be read).
pub(crate) fn change_file(path: &Path) -> Result<Change, Vec<Diagnostic>> {
    let bytes =
        read_bounded(path, MAX_INPUT_BYTES).map_err(|error| vec![cannot_read("$", &error)])?;
    change_node(&parse_bytes(&bytes)?)
}

fn change_node(node: &Node) -> Result<Change, Vec<Diagnostic>> {
    let mut reader = Reader::default();
    match reader.change_file(node) {
        Some(change) if reader.diagnostics.is_empty() => Ok(change),
        _ => Err(canonical_order(reader.diagnostics)),
    }
}

/// Puts every list in canonical order: by ID (an alias by name, then target), and by the
/// canonical form of the item where two items share a key.
fn canonicalize(topology: &mut Topology) {
    /// Sorts `items` by `id`, then each run of items with one ID by their canonical form (JSON).
    /// The canonical form is written only for such a run, not for every item (design § 16).
    fn sort<T: serde::Serialize>(items: &mut [T], id: impl Fn(&T) -> &str) {
        items.sort_by(|a, b| id(a).cmp(id(b)));
        for run in items.chunk_by_mut(|a, b| id(a) == id(b)) {
            if run.len() > 1 {
                run.sort_by_cached_key(|item| {
                    serde_json::to_string(item).expect("an item serializes")
                });
            }
        }
    }
    for system in &mut topology.systems {
        sort(&mut system.bindings, |b| &b.id);
        sort(&mut system.capabilities, |c| &c.id);
        sort(&mut system.contracts, |c| &c.id);
        sort(&mut system.assessments, |a| &a.name);
    }
    let ecosystem = &mut topology.ecosystem;
    if let Some(lifecycle) = &mut ecosystem.system_lifecycle {
        for state in &mut lifecycle.states {
            state.requirements.sort();
        }
        sort(&mut lifecycle.states, |s| &s.name);
        for transition in &mut lifecycle.transitions {
            transition.requirements.sort();
        }
        lifecycle
            .transitions
            .sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
    }
    for kind in &mut ecosystem.assessments {
        kind.readings.sort();
    }
    sort(&mut ecosystem.assessments, |k| &k.name);
    for rule in &mut ecosystem.approval_rules {
        rule.approvers.sort();
        rule.approvers.dedup();
    }
    ecosystem.approval_rules.sort_by_key(|rule| rule.subject);
    for exception in &mut topology.exceptions {
        exception.approval.sort();
        exception.approval.dedup();
    }
    sort(&mut topology.exceptions, |e| &e.id);
    sort(&mut topology.approvals, |a| &a.id);
    sort(&mut topology.systems, |s| &s.id);
    sort(&mut topology.aliases, |a| &a.name);
    sort(&mut topology.relationships, |r| &r.id);
    for policy in &mut topology.policies {
        policy.canonicalize();
    }
    sort(&mut topology.policies, |p| &p.id);
}
