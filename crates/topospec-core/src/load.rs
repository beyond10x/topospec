//! Reading declaration files into the model.
//!
//! The authored form is YAML (`docs/format.md`). The text is parsed into a tree that keeps every
//! mapping entry, so a key given twice is found (`TS-DUPLICATE-KEY`) rather than silently
//! dropped; the tree is then read field by field (`TS-SCHEMA`) into a [`Topology`] in canonical
//! order.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use crate::model::{
    Alias, Binding, BindingKind, Capability, Code, Contract, ContractKind, Diagnostic, Ecosystem,
    EdgeType, EndpointKind, EndpointRef, Layer, Lifecycle, Relationship, SCHEMA, Stability, System,
    SystemKind, Topology, canonical_order,
};

/// The largest input read, in bytes (16 MiB, design § 22 R11).
pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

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
    load_str(text)
}

/// Reads one declaration file's text into a topology in canonical order, or the diagnostics that
/// refuse it, sorted. A UTF-8 byte order mark at the start is dropped.
pub fn load_str(text: &str) -> Result<Topology, Vec<Diagnostic>> {
    if text.len() > MAX_INPUT_BYTES {
        return Err(too_large());
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let node: Node = serde_yaml_ng::from_str(text)
        .map_err(|error| vec![Diagnostic::new(Code::Yaml, "$", error.to_string())])?;
    match crate::yaml_tag::first_tag(text) {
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

    let mut reader = Reader::default();
    let topology = reader.topology(&node);
    match topology {
        Some(mut topology) if reader.diagnostics.is_empty() => {
            canonicalize(&mut topology);
            Ok(topology)
        }
        _ => Err(canonical_order(reader.diagnostics)),
    }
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

    fn topology(&mut self, node: &Node) -> Option<Topology> {
        let top = self.fields(
            node,
            "$",
            &["schema", "ecosystem", "systems", "aliases", "relationships"],
        )?;
        // Without the known schema the format is unknown: its finding is the only one.
        let mut schema_reader = Reader::default();
        let schema = match schema_reader.required(&top, "schema") {
            Some(schema) if schema == SCHEMA => schema,
            Some(schema) => {
                self.diagnostics = vec![Diagnostic::new(
                    Code::Schema,
                    "$.schema",
                    format!("unsupported schema `{schema}`; this release reads `{SCHEMA}`"),
                )];
                return None;
            }
            None => {
                self.diagnostics = schema_reader.diagnostics;
                return None;
            }
        };

        let ecosystem = match top.get("ecosystem") {
            Some(node) => self.ecosystem(node, "$.ecosystem"),
            None => {
                self.report("$.ecosystem", "required field is missing");
                None
            }
        };
        let systems: Vec<Option<System>> = self
            .list(&top, "systems", true)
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

        Some(Topology {
            schema,
            ecosystem: ecosystem?,
            systems: systems.into_iter().collect::<Option<_>>()?,
            aliases: aliases.into_iter().collect::<Option<_>>()?,
            relationships: relationships.into_iter().collect::<Option<_>>()?,
        })
    }

    fn ecosystem(&mut self, node: &Node, path: &str) -> Option<Ecosystem> {
        let f = self.fields(node, path, &["id", "name", "purpose"])?;
        let id = self.required(&f, "id");
        let name = self.optional(&f, "name");
        let purpose = self.optional(&f, "purpose");
        Some(Ecosystem {
            id: id?,
            name: name.ok()?,
            purpose: purpose.ok()?,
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
        let lifecycle = self.required_enum(&f, "lifecycle", Lifecycle::ALL, Lifecycle::as_str);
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
        let f = self.fields(node, path, &["id", "type", "source", "target"])?;
        let id = self.required(&f, "id");
        let edge_type = self.required_enum(&f, "type", EdgeType::ALL, EdgeType::as_str);
        let source = self.endpoint(&f, "source");
        let target = self.endpoint(&f, "target");
        Some(Relationship {
            id: id?,
            edge_type: edge_type?,
            source: source?,
            target: target?,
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
}

/// Puts every list in canonical order: by ID (an alias by name, then target), and by the
/// canonical form of the item where two items share a key.
fn canonicalize(topology: &mut Topology) {
    fn key<T: serde::Serialize>(id: &str, item: &T) -> (String, String) {
        (
            id.to_string(),
            serde_json::to_string(item).expect("an item serializes"),
        )
    }
    for system in &mut topology.systems {
        system.bindings.sort_by_cached_key(|b| key(&b.id, b));
        system.capabilities.sort_by_cached_key(|c| key(&c.id, c));
        system.contracts.sort_by_cached_key(|c| key(&c.id, c));
    }
    topology.systems.sort_by_cached_key(|s| key(&s.id, s));
    topology.aliases.sort_by_cached_key(|a| key(&a.name, a));
    topology.relationships.sort_by_cached_key(|r| key(&r.id, r));
}
