//! The ESS system in `spec/` against the design it types (docs/design/topospec-v0.1.md § 6.1,
//! § 6.3, § 7, § 11.1) and against the story's scope. Each expected value is a literal taken
//! from the design, read back from the resolved IR of the pinned `ess` release
//! (`ess specify inspect`), not from `spec/` itself.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec")
}

/// The resolved IR of one declaration of `spec/`, run in `spec/` so that its `requires:` pin
/// decides the `ess` release.
fn inspect(name: &str) -> Value {
    let output = Command::new("ess")
        .current_dir(spec_dir())
        .args([
            "specify",
            "inspect",
            "--path",
            ".",
            "--format",
            "json",
            "--strict-requires",
            name,
        ])
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    assert!(
        output.status.success(),
        "ess specify inspect {name} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("ess specify inspect prints JSON")
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|v| v.as_str().expect("a string").to_string())
        .collect()
}

/// The 14 edge types of design § 7, in its order.
const EDGE_TYPES: [&str; 14] = [
    "build_depends_on",
    "test_depends_on",
    "uses_contract",
    "requires_capability",
    "provides_capability",
    "realizes",
    "runtime_calls",
    "publishes_event",
    "subscribes_event",
    "deploys_on",
    "contains",
    "governed_by",
    "supersedes",
    "generated_from",
];

/// `spec/` declares exactly the 14 edge types of § 7, and the negative example that claims to
/// copy them ("as spec/0-foundation/shared.yaml declares them") does. Without this, a 15th edge
/// type such as `depends_on` added to `spec/` leaves every other test green: the negative
/// example only reads its own copy.
#[test]
fn edge_type_is_the_closed_set_of_section_7_in_spec_and_its_negative_example() {
    let spec = strings(&inspect("topospec.shared.EdgeType")["types"]["body"]["variants"]);
    assert_eq!(spec, EDGE_TYPES, "spec/ EdgeType is not the § 7 set");

    let path = spec_dir().join("negative/edge-type-outside-enumeration/0-foundation/shared.yaml");
    let text = std::fs::read_to_string(&path).expect("the negative example reads");
    let doc: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&text).expect("the negative example parses");
    let edge = doc["types"]
        .as_sequence()
        .expect("types")
        .iter()
        .find(|t| t["name"].as_str() == Some("topospec.shared.EdgeType"))
        .expect("the negative example declares EdgeType");
    let copied: Vec<String> = edge["variants"]
        .as_sequence()
        .expect("variants")
        .iter()
        .map(|v| v.as_str().expect("a variant").to_string())
        .collect();
    assert_eq!(
        copied, spec,
        "the negative example's EdgeType is not the one spec/ declares"
    );
}

/// The System lifecycle is § 6.3's six values, spelled on the wire as § 6.3 spells them,
/// entered at `experimental` and moved by exactly the nine arrows of § 11.1.
#[test]
fn system_lifecycle_is_section_6_3_and_section_11_1() {
    let lifecycle = &inspect("topospec.system.System")["entities"]["lifecycle"];
    assert_eq!(lifecycle["initial"], "Experimental");
    assert_eq!(strings(&lifecycle["terminal"]), ["Retired"]);

    let wire: BTreeSet<String> = lifecycle["naming"]
        .as_object()
        .expect("lifecycle naming")
        .values()
        .map(|n| n["wire"].as_str().expect("a wire name").to_string())
        .collect();
    let expected: BTreeSet<String> = [
        "experimental",
        "incubating",
        "validated",
        "graduated",
        "deprecated",
        "retired",
    ]
    .map(String::from)
    .into();
    assert_eq!(wire, expected, "the wire values are not § 6.3's");

    let mut arrows = BTreeSet::new();
    for transition in lifecycle["transitions"].as_array().expect("transitions") {
        let to = transition["to"].as_str().expect("to").to_string();
        for from in strings(&transition["from"]) {
            arrows.insert((from, to.clone()));
        }
    }
    let expected: BTreeSet<(String, String)> = [
        ("Experimental", "Incubating"),
        ("Incubating", "Validated"),
        ("Validated", "Graduated"),
        ("Experimental", "Retired"),
        ("Incubating", "Deprecated"),
        ("Validated", "Deprecated"),
        ("Graduated", "Deprecated"),
        ("Deprecated", "Retired"),
        ("Validated", "Incubating"),
    ]
    .map(|(f, t)| (f.to_string(), t.to_string()))
    .into();
    assert_eq!(arrows, expected, "the transitions are not § 11.1's");
}

/// The field names (identity and fields) of one entity of `spec/`.
fn field_names(entity: &str) -> BTreeSet<String> {
    let ir = inspect(entity);
    let entity = &ir["entities"];
    let mut names: BTreeSet<String> = entity["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| f["name"].as_str().expect("a field name").to_string())
        .collect();
    names.insert(
        entity["identity"]["name"]
            .as_str()
            .expect("an identity")
            .to_string(),
    );
    names
}

/// Each of the ten nouns the story scopes carries the required minimum of § 6.1, under the
/// field names `spec/` gives them (lifecycle is the System's ESS lifecycle, tested above).
#[test]
fn each_noun_carries_the_section_6_1_minimum_fields() {
    let minimum: [(&str, &[&str]); 10] = [
        (
            "ecosystem.Ecosystem",
            &["ecosystem_id", "schema_version", "policy_refs"],
        ),
        ("system.System", &["system_id", "kind", "purpose", "owner"]),
        (
            "system.Binding",
            &["binding_id", "system_id", "kind", "locator"],
        ),
        (
            "relationship.Relationship",
            &["relationship_id", "source", "target", "type"],
        ),
        (
            "capability.Capability",
            &["capability_id", "context", "provider"],
        ),
        (
            "contract.Contract",
            &["contract_id", "provider", "kind", "stability", "reference"],
        ),
        (
            "policy.Policy",
            &["policy_id", "scope", "severity", "predicate"],
        ),
        (
            "policy.Exception",
            &[
                "exception_id",
                "policy_id",
                "scope",
                "rationale",
                "approval",
                "expiry",
            ],
        ),
        (
            "observation.Observation",
            &["subject", "assertion", "source", "revision", "collector"],
        ),
        (
            "change.Change",
            &["change_id", "base_revision", "operations", "actor"],
        ),
    ];
    for (noun, fields) in minimum {
        let have = field_names(&format!("topospec.{noun}"));
        for field in fields {
            assert!(
                have.contains(*field),
                "{noun} lacks `{field}` of § 6.1; it has {have:?}"
            );
        }
    }
}

/// The story leaves out "Domain, Layer, Component and Ownership beyond a reference field", so a
/// System keeps a reference to its domain and its layer (§ 6.3 classifies every system by
/// both; § 8 writes `domain:` and `layer:` on each system). The slice fixture gives each system
/// "kind, domain, layer, lifecycle, purpose", and the layer matrix (§ 9.3, TS004) reads the
/// layer of each system.
#[test]
fn system_keeps_a_reference_to_its_domain_and_its_layer() {
    let have = field_names("topospec.system.System");
    for field in ["domain", "layer"] {
        assert!(
            have.contains(field),
            "System has no `{field}` reference field; it has {have:?}"
        );
    }
}

/// The blocks of design § 22 R13, in layer order: each is one ESS domain `topospec.<block>` in
/// the file `<n>-<layer>/<block>.yaml` directly under `spec/`, the numbered layer directory
/// MetaSpec reads a pack's layer from.
const BLOCKS: [(&str, &str); 9] = [
    ("0-foundation", "shared"),
    ("1-governance", "policy"),
    ("2-model", "system"),
    ("3-boundary", "capability"),
    ("3-boundary", "contract"),
    ("4-composition", "ecosystem"),
    ("4-composition", "relationship"),
    ("5-evidence", "observation"),
    ("6-evolution", "change"),
];

/// The one domain the blocks replaced, spelled in two parts so that this file does not name it.
const REPLACED_DOMAIN: &str = concat!("topospec", ".topology");

fn yaml(path: &Path) -> serde_yaml_ng::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    serde_yaml_ng::from_str(&text)
        .unwrap_or_else(|error| panic!("{} parses: {error}", path.display()))
}

fn texts(value: &serde_yaml_ng::Value, what: &str) -> Vec<String> {
    value
        .as_sequence()
        .unwrap_or_else(|| panic!("{what} is a list"))
        .iter()
        .map(|v| v.as_str().expect("a text").to_string())
        .collect()
}

#[test]
fn each_block_is_one_domain_in_a_numbered_layer_directory() {
    let listed = texts(
        &yaml(&spec_dir().join("ess-inputs.yaml"))["specification"],
        "spec/ess-inputs.yaml specification",
    );
    let mut files = vec!["system.yaml".to_string()];
    files.extend(BLOCKS.map(|(layer, block)| format!("{layer}/{block}.yaml")));
    assert_eq!(
        listed, files,
        "spec/ess-inputs.yaml does not list the blocks in layer order"
    );

    let domains = texts(
        &yaml(&spec_dir().join("system.yaml"))["domains"],
        "spec/system.yaml domains",
    );
    let expected: Vec<String> = BLOCKS.map(|(_, block)| format!("topospec.{block}")).into();
    assert_eq!(
        domains, expected,
        "spec/system.yaml does not name the blocks"
    );

    for (layer, block) in BLOCKS {
        let doc = yaml(&spec_dir().join(format!("{layer}/{block}.yaml")));
        assert_eq!(
            doc["domain"].as_str(),
            Some(format!("topospec.{block}").as_str()),
            "spec/{layer}/{block}.yaml does not declare the domain of its block"
        );
    }
}

/// A negative example keeps each of its domains where `spec/` keeps it, so that it differs from
/// `spec/` only in its defect.
#[test]
fn each_negative_example_keeps_its_domains_in_their_layer_directories() {
    let negative = spec_dir().join("negative");
    for entry in std::fs::read_dir(&negative).expect("spec/negative/ exists") {
        let dir = entry.expect("a readable directory entry").path();
        if !dir.is_dir() {
            continue;
        }
        let listed = texts(
            &yaml(&dir.join("ess-inputs.yaml"))["specification"],
            "a negative example's specification",
        );
        for file in listed.iter().filter(|f| *f != "system.yaml") {
            let place = BLOCKS
                .iter()
                .any(|(layer, block)| *file == format!("{layer}/{block}.yaml"));
            assert!(
                place,
                "{} lists {file}, which is no block file of spec/",
                dir.display()
            );
        }
    }
}

fn files_below(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("a readable directory entry").path();
        if path.is_dir() {
            files_below(&path, found);
        } else {
            found.push(path);
        }
    }
}

#[test]
fn no_file_under_spec_names_the_replaced_domain() {
    assert!(
        !spec_dir().join("domains").exists(),
        "spec/domains/ still exists; the blocks live in layer directories"
    );
    let mut files = Vec::new();
    files_below(&spec_dir(), &mut files);
    for file in files {
        let text = std::fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("{} reads: {error}", file.display()));
        assert!(
            !text.contains(REPLACED_DOMAIN),
            "{} names the replaced domain {REPLACED_DOMAIN}",
            file.display()
        );
    }
}

/// `ci/pack-manifest.yaml` is the draft MetaSpec manifest of this pack
/// (docs/design/metaspec-pack-answers.md, answer 7): its blocks are the domains of `spec/`,
/// named without the `topospec.` prefix.
#[test]
fn the_pack_manifest_reads_the_blocks_of_spec() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ci/pack-manifest.yaml");
    let doc = yaml(&path);
    for (key, value) in [
        ("format", "metaspec-pack/1"),
        ("pack", "topospec"),
        ("visibility", "public"),
    ] {
        assert_eq!(
            doc[key].as_str(),
            Some(value),
            "ci/pack-manifest.yaml `{key}`"
        );
    }
    assert_eq!(doc["blocks"]["path"].as_str(), Some("spec"));
    assert_eq!(doc["blocks"]["strip_prefix"].as_str(), Some("topospec."));
}

/// One block file of a system: the number of its layer directory, the block its `domain:`
/// names, its path and its text.
struct BlockFile {
    layer: u32,
    block: String,
    path: PathBuf,
    text: String,
}

/// The block files of the system in `root`: each `<n>-<layer>/<block>.yaml` directly under it.
fn block_files(root: &Path) -> Vec<BlockFile> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(root).expect("a readable system directory") {
        let dir = entry.expect("a readable directory entry").path();
        let name = dir
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let Some((number, _)) = name.split_once('-') else {
            continue;
        };
        let Ok(layer) = number.parse::<u32>() else {
            continue;
        };
        if !dir.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&dir).expect("a readable layer directory") {
            let path = file.expect("a readable directory entry").path();
            if path.extension().is_none_or(|e| e != "yaml") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
            files.push(BlockFile {
                layer,
                block: String::new(),
                path,
                text,
            });
        }
    }
    for file in &mut files {
        let doc: serde_yaml_ng::Value = serde_yaml_ng::from_str(&file.text)
            .unwrap_or_else(|error| panic!("{} parses: {error}", file.path.display()));
        let domain = doc["domain"]
            .as_str()
            .unwrap_or_else(|| panic!("{} declares no domain", file.path.display()));
        file.block = domain
            .strip_prefix("topospec.")
            .unwrap_or_else(|| panic!("{} declares {domain}", file.path.display()))
            .to_string();
    }
    files
}

/// The block of every qualified reference `topospec.<block>.<name>` in `text`.
fn referenced_blocks(text: &str, found: &mut Vec<String>) {
    const PREFIX: &str = "topospec.";
    let mut rest = text;
    while let Some(at) = rest.find(PREFIX) {
        let before = rest[..at].chars().next_back();
        let after = &rest[at + PREFIX.len()..];
        rest = after;
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
            continue;
        }
        let end = after
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(after.len());
        let qualified = after[end..]
            .strip_prefix('.')
            .and_then(|name| name.chars().next())
            .is_some_and(|c| c.is_ascii_alphabetic());
        if end > 0 && qualified {
            found.push(after[..end].to_string());
        }
    }
}

/// Every string of a YAML document, keys included.
fn yaml_strings<'a>(value: &'a serde_yaml_ng::Value, found: &mut Vec<&'a str>) {
    match value {
        serde_yaml_ng::Value::String(text) => found.push(text),
        serde_yaml_ng::Value::Sequence(items) => {
            for item in items {
                yaml_strings(item, found);
            }
        }
        serde_yaml_ng::Value::Mapping(map) => {
            for (key, item) in map {
                yaml_strings(key, found);
                yaml_strings(item, found);
            }
        }
        serde_yaml_ng::Value::Tagged(tagged) => yaml_strings(&tagged.value, found),
        _ => {}
    }
}

/// Each reference of a block file to a block of a higher layer, or to a block the system does
/// not hold, as `<path>: <block> (layer n) -> <block> (layer m)`.
fn upward_references(files: &[BlockFile]) -> Vec<String> {
    let layers: std::collections::BTreeMap<&str, u32> = files
        .iter()
        .map(|file| (file.block.as_str(), file.layer))
        .collect();
    let mut found = BTreeSet::new();
    for file in files {
        let doc: serde_yaml_ng::Value = serde_yaml_ng::from_str(&file.text)
            .unwrap_or_else(|error| panic!("{} parses: {error}", file.path.display()));
        let mut strings = Vec::new();
        yaml_strings(&doc, &mut strings);
        let mut blocks = Vec::new();
        for text in strings {
            referenced_blocks(text, &mut blocks);
        }
        for block in blocks {
            match layers.get(block.as_str()) {
                Some(layer) if *layer <= file.layer => {}
                Some(layer) => {
                    found.insert(format!(
                        "{}: {} (layer {}) -> {block} (layer {layer})",
                        file.path.display(),
                        file.block,
                        file.layer
                    ));
                }
                None => {
                    found.insert(format!(
                        "{}: {} (layer {}) -> {block}, a block the system does not hold",
                        file.path.display(),
                        file.block,
                        file.layer
                    ));
                }
            }
        }
    }
    found.into_iter().collect()
}

/// Design § 22 R13 (5): a block references only blocks of its own or a lower layer, the number
/// of its layer directory. Read from the files of `spec/` and of each negative example, which
/// keep their blocks where `spec/` keeps them.
#[test]
fn each_block_references_only_blocks_of_its_own_or_a_lower_layer() {
    let mut roots = vec![spec_dir()];
    for entry in std::fs::read_dir(spec_dir().join("negative")).expect("spec/negative/ exists") {
        let dir = entry.expect("a readable directory entry").path();
        if dir.is_dir() {
            roots.push(dir);
        }
    }
    for root in roots {
        let files = block_files(&root);
        assert!(
            !files.is_empty(),
            "{} holds no block file in a numbered layer directory",
            root.display()
        );
        let upward = upward_references(&files);
        assert!(
            upward.is_empty(),
            "a block references a block of a higher layer:\n{}",
            upward.join("\n")
        );
    }
}

/// The check above finds a planted upward reference: Exception (layer 1) to System (layer 2).
#[test]
fn a_reference_from_a_lower_to_a_higher_layer_is_found() {
    let mut files = block_files(&spec_dir());
    let policy = files
        .iter_mut()
        .find(|file| file.block == "policy")
        .expect("spec/ holds the policy block");
    let anchor = "      - name: expiry\n        type: Timestamp\n";
    assert!(
        policy.text.contains(anchor),
        "the Exception of spec/1-governance/policy.yaml has an `expiry` field"
    );
    policy.text = policy.text.replace(
        anchor,
        &format!("{anchor}      - name: system\n        type: topospec.system.System\n"),
    );
    let upward = upward_references(&files);
    assert_eq!(upward.len(), 1, "one upward reference: {upward:?}");
    assert!(
        upward[0].ends_with("policy (layer 1) -> system (layer 2)"),
        "{}",
        upward[0]
    );
}

/// A resolved type reference of the IR as it is written in `spec/`: `Optional<string>`,
/// `List<topospec.shared.SystemKind>`, `topospec.shared.Visibility`.
fn render(type_ref: &Value) -> String {
    match type_ref["kind"].as_str() {
        Some("primitive" | "declared") => type_ref["name"].as_str().expect("a name").to_string(),
        Some("optional") => format!("Optional<{}>", render(&type_ref["of"])),
        Some("list") => format!("List<{}>", render(&type_ref["of"])),
        other => format!("<{other:?}>"),
    }
}

/// The field names of one entity of `spec/`, identity included, each with its rendered type.
fn field_types(entity: &str) -> std::collections::BTreeMap<String, String> {
    let ir = inspect(entity);
    let entity = &ir["entities"];
    let mut fields: std::collections::BTreeMap<String, String> = entity["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| {
            (
                f["name"].as_str().expect("a field name").to_string(),
                render(&f["type_ref"]),
            )
        })
        .collect();
    fields.insert(
        entity["identity"]["name"]
            .as_str()
            .expect("an identity")
            .to_string(),
        render(&entity["identity"]["type_ref"]),
    );
    fields
}

/// Design § 22 R14, items 2, 3, 6, 7, 8 and 9: the fields the design review found without a
/// home, each with the type the design gives it (§ 6.3, § 6.4, § 6.5, § 7, § 9.1, § 9.4,
/// § 10.3). Optional where the design calls the value optional or "where available".
#[test]
fn the_fields_the_design_review_found_missing_have_their_types() {
    let expected: [(&str, &[(&str, &str)]); 8] = [
        (
            "relationship.Relationship",
            &[
                ("optional", "Optional<boolean>"),
                ("scope", "Optional<string>"),
                ("conditions", "List<topospec.shared.FeatureCondition>"),
                ("environment", "Optional<string>"),
                ("version_constraint", "Optional<string>"),
                ("status", "Optional<topospec.shared.RelationshipStatus>"),
                ("justification", "Optional<string>"),
            ],
        ),
        (
            "system.System",
            &[
                ("name", "Optional<string>"),
                ("owns", "List<string>"),
                ("excludes", "List<string>"),
                ("roles", "List<topospec.shared.SystemKind>"),
                ("domains", "List<topospec.shared.DomainId>"),
                ("criticality", "Optional<topospec.shared.Criticality>"),
                ("brand", "Optional<string>"),
                ("placeholders", "List<topospec.shared.SystemField>"),
            ],
        ),
        (
            "system.Component",
            &[
                ("component_id", "topospec.shared.ComponentId"),
                ("system_id", "topospec.shared.SystemId"),
            ],
        ),
        (
            "observation.Observation",
            &[
                ("observed_at", "timestamp"),
                ("confidence", "string"),
                ("attribution", "topospec.shared.Attribution"),
                ("artifact_digest", "Optional<string>"),
            ],
        ),
        (
            "contract.Contract",
            &[
                ("visibility", "topospec.shared.Visibility"),
                ("version_scheme", "Optional<string>"),
                ("compatibility_policy", "Optional<string>"),
            ],
        ),
        (
            "policy.Policy",
            &[
                ("mode", "topospec.shared.PolicyMode"),
                ("explanation", "string"),
            ],
        ),
        (
            "policy.Exception",
            &[
                ("scope", "topospec.policy.ExceptionScope"),
                ("created_revision", "string"),
            ],
        ),
        (
            "ecosystem.Ecosystem",
            &[
                ("aliases", "List<topospec.system.Alias>"),
                ("name", "Optional<string>"),
                ("purpose", "Optional<string>"),
            ],
        ),
    ];
    for (noun, fields) in expected {
        let have = field_types(&format!("topospec.{noun}"));
        for (field, ty) in fields {
            assert_eq!(
                have.get(*field).map(String::as_str),
                Some(*ty),
                "{noun}.{field}; the entity has {have:?}"
            );
        }
    }
}

/// The closed sets design § 22 R14 adds, each the values the design lists: criticality
/// (§ 6.3), contract visibility (§ 6.5), policy mode (§ 9.1) and observation attribution
/// (§ 6.6: attributable or "marked ambiguous").
#[test]
fn the_closed_sets_of_the_review_hold_the_design_values() {
    for (name, values) in [
        (
            "Criticality",
            &["exploratory", "supporting", "strategic", "critical"][..],
        ),
        ("Visibility", &["public", "internal"][..]),
        ("PolicyMode", &["report", "enforce"][..]),
        ("Attribution", &["exact", "ambiguous"][..]),
    ] {
        let ir = inspect(&format!("topospec.shared.{name}"));
        assert_eq!(ir["types"]["body"]["kind"], "enum", "{name} is an enum");
        assert_eq!(
            strings(&ir["types"]["body"]["variants"]),
            values,
            "{name} is not the design's set"
        );
    }
}

/// An alias is a name and its target (§ 6.2), the two fields the loader reads (docs/format.md).
#[test]
fn an_alias_is_a_name_and_a_target() {
    let ir = inspect("topospec.system.Alias");
    let body = &ir["types"]["body"];
    assert_eq!(body["kind"], "struct");
    let fields: Vec<(String, String)> = body["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| {
            (
                f["name"].as_str().expect("a name").to_string(),
                render(&f["type_ref"]),
            )
        })
        .collect();
    assert_eq!(
        fields,
        [
            ("name".to_string(), "topospec.shared.AliasName".to_string()),
            (
                "target".to_string(),
                "topospec.shared.TopologyRef".to_string()
            ),
        ]
    );
}

/// A system owns its components (§ 6.1 Component: "ID, containing system"), as it owns its
/// bindings, so a `contains` edge and a `component` endpoint name something the model declares.
#[test]
fn a_system_owns_its_components() {
    let ir = inspect("topospec.system.System");
    let relation = ir["entities"]["relations"]
        .as_array()
        .expect("relations")
        .iter()
        .find(|r| r["name"] == "components")
        .cloned()
        .expect("System has a `components` relation");
    assert_eq!(relation["kind"], "owns", "{relation}");
    assert_eq!(
        relation["target"], "topospec.system.Component",
        "{relation}"
    );
    assert_eq!(relation["cardinality"], "many", "{relation}");
}

/// § 9.4: an exception is scoped to an edge or a system. The scope is a tagged union of exactly
/// those two IDs, so a binding (a repository), a policy or an ecosystem cannot be written.
#[test]
fn an_exception_scope_is_a_system_or_a_relationship() {
    let ir = inspect("topospec.policy.ExceptionScope");
    let body = &ir["types"]["body"];
    assert_eq!(body["kind"], "union", "{body}");
    let variants: Vec<(String, String)> = body["variants"]
        .as_object()
        .expect("variants")
        .iter()
        .map(|(tag, ty)| (tag.clone(), render(ty)))
        .collect();
    assert_eq!(
        variants,
        [
            (
                "relationship".to_string(),
                "topospec.shared.RelationshipId".to_string()
            ),
            ("system".to_string(), "topospec.shared.SystemId".to_string()),
        ]
    );
}

/// § 6.2 and TS001: a system ID is never reused, so IntroduceSystem refuses an ID a system
/// holds, retired or not. The conformance run below shows the refusal for a retired system.
#[test]
fn introduce_system_refuses_an_id_a_system_holds() {
    let ir = inspect("topospec.system.IntroduceSystem");
    let refusal = ir["commands"]["outcomes"]
        .as_array()
        .expect("outcomes")
        .iter()
        .find(|o| o["condition"]["kind"] == "existing_instance")
        .cloned()
        .expect("IntroduceSystem has an `existing_instance` outcome");
    assert_eq!(
        refusal["error"], "topospec.system.SystemIdTaken",
        "{refusal}"
    );
}

/// The fields of the System entity, its identity left out.
fn system_fields() -> BTreeSet<String> {
    let mut fields = field_names("topospec.system.System");
    fields.remove("system_id");
    fields
}

/// The names of a list of `{name, ...}` objects of the IR.
fn names(value: &Value) -> BTreeSet<String> {
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|v| v["name"].as_str().expect("a name").to_string())
        .collect()
}

/// The targets a command outcome's `sets:` writes.
fn set_targets(outcome: &Value) -> BTreeSet<String> {
    outcome["sets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["target"].as_str().expect("a target").to_string())
        .collect()
}

/// The outcome `name` of `command`.
fn outcome(command: &Value, name: &str) -> Value {
    command["commands"]["outcomes"]
        .as_array()
        .expect("outcomes")
        .iter()
        .find(|o| o["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("no outcome {name}: {command}"))
}

/// The field of a system that only the commands reading its ecosystem's declared lifecycle set
/// (design § 22 R30): its state under that lifecycle.
const DECLARED_STATE: &str = "declared_lifecycle";

/// Design § 22 R14 (15): a system's authored attributes are reachable. IntroduceSystem takes
/// and sets every field of a system, so no field is left without a value it was given, but its
/// state under a declared lifecycle: that is set only by EnterDeclaredState and
/// TakeDeclaredTransition, which read the declaration (R30), and each of them sets it.
#[test]
fn introduce_system_sets_every_field_of_a_system() {
    let mut fields = system_fields();
    assert!(fields.remove(DECLARED_STATE), "{fields:?}");
    for (command, accepted) in [
        ("topospec.ecosystem.EnterDeclaredState", "entered"),
        ("topospec.ecosystem.TakeDeclaredTransition", "taken"),
    ] {
        let ir = inspect(command);
        let outcome = outcome(&ir, accepted);
        assert_eq!(
            outcome["subject"]["entity"], "topospec.system.System",
            "{outcome}"
        );
        assert_eq!(
            set_targets(&outcome),
            BTreeSet::from([DECLARED_STATE.to_string()]),
            "{command} sets the declared state and nothing else"
        );
    }
    let ir = inspect("topospec.system.IntroduceSystem");
    let mut input = names(&ir["commands"]["input"]);
    assert!(input.remove("system_id"), "{input:?}");
    assert_eq!(
        input, fields,
        "IntroduceSystem takes every field of a system"
    );
    assert_eq!(
        set_targets(&outcome(&ir, "introduced")),
        fields,
        "IntroduceSystem sets every field of a system"
    );
}

/// The fields ReviseSystem changes (R14 (16)): the mutable ones. Kind, purpose, owner, domain
/// and layer change through the operations of § 11.2 (Delegate, Relocate and the like), and the
/// ID never. `placeholders` (R14 (21), R17) is mutable too: marking a value as settled is no
/// change of the value.
const MUTABLE: [&str; 8] = [
    "name",
    "owns",
    "excludes",
    "roles",
    "domains",
    "criticality",
    "brand",
    "placeholders",
];

/// Design § 22 R14 (21), R17: a system's `placeholders` names its fields whose value is a
/// placeholder (§ 8: "Ownership and lifecycle values above are placeholders"), so it names each
/// field of a system but itself, and its lifecycle, which is the state and no field. The state
/// under a declared lifecycle (R30) is that same lifecycle value, so `lifecycle` names it too.
#[test]
fn placeholders_can_name_every_field_of_a_system_and_its_lifecycle() {
    let ir = inspect("topospec.shared.SystemField");
    assert_eq!(ir["types"]["body"]["kind"], "enum", "{ir}");
    let variants: BTreeSet<String> = strings(&ir["types"]["body"]["variants"])
        .into_iter()
        .collect();
    let mut expected = system_fields();
    assert!(expected.remove("placeholders"), "{expected:?}");
    assert!(expected.remove(DECLARED_STATE), "{expected:?}");
    expected.insert("lifecycle".to_string());
    assert_eq!(variants, expected);
}

/// Design § 22 R14 (16): ReviseSystem changes the mutable fields of a system in every state but
/// retired, never its ID; a retired system is refused unchanged.
#[test]
fn revise_system_changes_the_mutable_fields_in_every_state_but_retired() {
    let ir = inspect("topospec.system.ReviseSystem");
    let mut input = names(&ir["commands"]["input"]);
    assert!(input.remove("system_id"), "{input:?}");
    let mutable: BTreeSet<String> = MUTABLE.iter().map(|f| f.to_string()).collect();
    assert_eq!(input, mutable, "ReviseSystem takes the mutable fields");
    assert!(
        mutable.is_subset(&system_fields()),
        "each mutable field is a field of a system"
    );
    let revised = outcome(&ir, "revised");
    assert_eq!(revised["subject"]["effect"], "updates", "{revised}");
    assert_eq!(
        revised["subject"]["entity"], "topospec.system.System",
        "{revised}"
    );
    assert_eq!(
        set_targets(&revised),
        mutable,
        "ReviseSystem sets exactly the mutable fields"
    );
    let refused = outcome(&ir, "retired");
    assert_eq!(
        refused["error"], "topospec.system.SystemStateConflict",
        "{refused}"
    );
    assert!(
        refused.to_string().contains("Retired"),
        "the refusal is guarded by the Retired state: {refused}"
    );
    assert!(
        !revised.to_string().contains("Retired"),
        "the revision is not taken in the Retired state: {revised}"
    );
}

/// Design § 22 R14 (15): the conformance suite observes every field of a system that a command
/// sets, so `SystemById` publishes the identity, the state and every field.
#[test]
fn system_by_id_publishes_every_field_of_a_system() {
    let ir = inspect("topospec.system.SystemById");
    let mut published = names(&ir["views"]["fields"]);
    assert!(published.remove("system_id"), "{published:?}");
    assert!(published.remove("state"), "{published:?}");
    assert_eq!(published, system_fields());
}

/// Design § 22 R14 (20): every authored scenario under `spec/scenarios/` is listed in
/// `spec/ess-inputs.yaml`, and every listed one exists.
#[test]
fn every_authored_scenario_is_listed_in_the_ess_inputs() {
    let mut on_disk: Vec<String> = std::fs::read_dir(spec_dir().join("scenarios"))
        .expect("spec/scenarios/ exists")
        .map(|e| {
            format!(
                "scenarios/{}",
                e.expect("an entry").file_name().to_string_lossy()
            )
        })
        .collect();
    on_disk.sort();
    let inputs = yaml(&spec_dir().join("ess-inputs.yaml"));
    let mut listed = texts(&inputs["scenarios"], "scenarios");
    listed.sort();
    assert!(!on_disk.is_empty(), "spec/scenarios/ holds a scenario");
    assert_eq!(listed, on_disk);
}

/// The characters of design § 22 R11, `^[A-Za-z0-9][A-Za-z0-9._:/-]*$`.
const ID_ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._:/-";

/// Every ID type holds the character set of § 22 R11 (R14 item 10): its alphabet is exactly the
/// allowed characters, it is not empty, and it starts with none of the five that may not start
/// an ID. Read through the chain of newtypes to the one that declares the alphabet.
#[test]
fn every_id_type_holds_the_character_set_of_r11() {
    let ids = [
        "SystemId",
        "DomainId",
        "OwnerRef",
        "AliasName",
        "ComponentId",
        "BindingId",
        "RelationshipId",
        "TopologyRef",
        "CapabilityId",
        "ContractId",
        "PolicyId",
        "ExceptionId",
        "ApprovalId",
        "ObservationId",
        "ChangeId",
        "EcosystemId",
    ];
    let expected_alphabet: BTreeSet<char> = ID_ALPHABET.chars().collect();
    let mut expected_invariants = vec![Value::String("value.count >= 1".to_string())];
    for c in [".", "_", ":", "/", "-"] {
        expected_invariants.push(serde_json::json!({"not": {"value": {"starts_with": c}}}));
    }
    for id in ids {
        let mut name = format!("topospec.shared.{id}");
        let body = loop {
            let ir = inspect(&name);
            let body = ir["types"]["body"].clone();
            assert_eq!(body["kind"], "newtype", "{name} is a newtype");
            if body.get("alphabet").is_some() {
                break body;
            }
            assert_eq!(
                body["of"]["kind"], "declared",
                "{id} reaches the primitive {name} without an alphabet"
            );
            name = body["of"]["name"].as_str().expect("a name").to_string();
        };
        let alphabet: BTreeSet<char> = body["alphabet"]
            .as_str()
            .expect("an alphabet")
            .chars()
            .collect();
        assert_eq!(alphabet, expected_alphabet, "{id}: the alphabet of {name}");
        let invariants = body["invariants"].as_array().expect("invariants");
        for invariant in &expected_invariants {
            assert!(
                invariants.contains(invariant),
                "{id}: {name} lacks the invariant {invariant}; it has {invariants:?}"
            );
        }
    }
}

/// ESS story `an-entity-may-be-a-stored-record-without-a-lifecycle`: ESS cannot yet declare an
/// entity without a lifecycle, so each entity other than System holds one placeholder state
/// (§ 22 R10 item 9), and the state's summary names the story that removes it (R14 item 13).
#[test]
fn each_placeholder_lifecycle_names_the_ess_story_that_removes_it() {
    const STORY: &str = "an-entity-may-be-a-stored-record-without-a-lifecycle";
    for entity in [
        "policy.Policy",
        "policy.Exception",
        "policy.Approval",
        "system.Binding",
        "system.Component",
        "capability.Capability",
        "contract.Contract",
        "ecosystem.Ecosystem",
        "relationship.Relationship",
        "observation.Observation",
        "change.Change",
    ] {
        let ir = inspect(&format!("topospec.{entity}"));
        let lifecycle = &ir["entities"]["lifecycle"];
        assert_eq!(strings(&lifecycle["states"]), ["Declared"], "{entity}");
        let summary = lifecycle["naming"]["Declared"]["summary"]
            .as_str()
            .unwrap_or_default();
        assert!(
            summary.contains(STORY),
            "{entity}: the placeholder state does not name the ESS story: {lifecycle}"
        );
    }
}

/// Design § 11.2 Relocate and § 22 R14 (12), R18: `ess specify inspect` resolves the command
/// `RelocateSystem` in block `change`; it takes the system, the binding, the locator it moves from
/// and to and the base revision, sets only the binding's locator, and refuses a binding of another
/// system and a stale locator with their own errors.
#[test]
fn relocate_system_changes_a_binding_and_nothing_else() {
    let ir = inspect("topospec.change.RelocateSystem");
    let input = names(&ir["commands"]["input"]);
    let expected: BTreeSet<String> = ["system_id", "binding_id", "from", "to", "base_revision"]
        .iter()
        .map(|f| f.to_string())
        .collect();
    assert_eq!(input, expected);
    let relocated = outcome(&ir, "relocated");
    assert_eq!(relocated["subject"]["effect"], "updates", "{relocated}");
    assert_eq!(
        relocated["subject"]["entity"], "topospec.system.Binding",
        "{relocated}"
    );
    assert_eq!(
        set_targets(&relocated),
        BTreeSet::from(["locator".to_string()]),
        "a relocation sets the locator and nothing else"
    );
    for (name, error) in [
        ("same-locator", "topospec.change.SameLocator"),
        ("not-at-from", "topospec.change.BindingNotAtFrom"),
        (
            "binding-of-another-system",
            "topospec.change.BindingOfAnotherSystem",
        ),
    ] {
        let refused = outcome(&ir, name);
        assert_eq!(refused["error"], error, "{refused}");
    }
    let first = &ir["commands"]["outcomes"][0];
    assert_eq!(
        first["name"], "same-locator",
        "a relocation to the locator it moves from is refused before anything else, as the CLI refuses it when it reads the change file: {first}"
    );
    let view = inspect("topospec.system.BindingById");
    assert_eq!(
        names(&view["views"]["fields"]),
        field_names("topospec.system.Binding"),
        "BindingById publishes the identity and every field of a binding"
    );
}

/// Design § 22 R18 (8): each refusal of `RelocateSystem` names the code `topospec change validate`
/// prints for the same case, so the ESS model and the CLI agree. A binding not at `from` at a
/// current base is `TS002` in the CLI, not `TS-STALE-BASE` (a stale base is the digest's, which ESS
/// does not hold), and `from` equal to `to` is `TS-SCHEMA`.
#[test]
fn each_relocate_system_refusal_names_the_code_the_cli_prints() {
    for (error, code) in [
        ("topospec.change.SameLocator", "TS-SCHEMA"),
        ("topospec.change.BindingNotAtFrom", "TS002"),
        ("topospec.change.BindingOfAnotherSystem", "TS002"),
    ] {
        let ir = inspect(error);
        let summary = ir["errors"]["summary"].as_str().expect("a summary");
        assert!(summary.contains(code), "{error} names no {code}: {summary}");
        assert!(
            !summary.contains("TS-STALE-BASE"),
            "{error} names TS-STALE-BASE, which the CLI prints only for a stale digest: {summary}"
        );
    }
}

/// Run one `ess` command in `spec/`, returning its exit status and its standard output.
fn ess(args: &[&str]) -> (std::process::ExitStatus, String, String) {
    let output = Command::new("ess")
        .current_dir(spec_dir())
        .args(args)
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    (
        output.status,
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// R14 item 11, as `task spec` runs it: the suite the specification obliges, with the authored
/// scenarios of `spec/scenarios/`, passes against the ESS reference implementation, and holds
/// each transition of § 11.1, each wrong-state refusal, the refusal of an ID a system holds and
/// the refused reintroduction of a retired system's ID.
#[test]
fn the_conformance_suite_passes_against_the_reference_implementation() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spec-conform");
    std::fs::create_dir_all(&dir).expect("the scratch directory is created");
    let suite = dir.join("suite.json");
    let report = dir.join("report.json");
    let (status, out, err) = ess(&[
        "verify",
        "conform",
        "synthesize",
        "--path",
        ".",
        "--scenarios",
        "scenarios",
        "--suite-format",
        "5",
        "--strict-requires",
        "--out",
        suite.to_str().expect("a UTF-8 path"),
    ]);
    assert!(status.success(), "synthesize failed:\n{out}\n{err}");
    // Every obligation synthesis refuses is covered by an authored scenario that reaches it
    // (`covers:`, design § 22 R30 (6)(e)); an uncovered one fails here. The summary line reads
    // `<n> refusal occurrence(s)`, then `, <m> covered by authored` when m > 0.
    let count = |after: &str| -> Option<u64> {
        let at = out.find(after)?;
        out[..at].rsplit(' ').next()?.parse().ok()
    };
    let refused = count(" refusal occurrence(s)").expect("synthesize prints its refusal count");
    let covered = count(" covered by authored").unwrap_or(0);
    assert_eq!(
        refused, covered,
        "synthesize refused an obligation no authored scenario covers:\n{out}\n{err}"
    );
    let (status, out, err) = ess(&[
        "verify",
        "conform",
        "run",
        "--target",
        "interpreted",
        "--path",
        ".",
        "--suite",
        suite.to_str().expect("a UTF-8 path"),
        "--report-format",
        "2",
        "--report-out",
        report.to_str().expect("a UTF-8 path"),
        "--strict",
        "--strict-requires",
    ]);
    assert!(status.success(), "the run failed:\n{out}\n{err}");
    let report: Value = serde_json::from_slice(&std::fs::read(&report).expect("the report reads"))
        .expect("the report is JSON");
    assert_eq!(report["counts"]["failed"], 0, "{}", report["counts"]);
    assert_eq!(report["counts"]["error"], 0, "{}", report["counts"]);
    assert!(
        report["counts"]["total"].as_u64().unwrap_or_default() >= 14,
        "{}",
        report["counts"]
    );
    let passed: BTreeSet<String> = strings(&report["outcomes"]["passed"]).into_iter().collect();
    let mut required: Vec<String> = [
        ("incubate", "IncubateSystem", "incubated"),
        ("validate", "ValidateSystem", "validated"),
        ("graduate", "GraduateSystem", "graduated"),
        ("deprecate", "DeprecateSystem", "deprecated"),
        ("retire", "RetireSystem", "retired"),
        ("requalify", "RequalifySystem", "requalified"),
    ]
    .iter()
    .map(|(t, c, o)| format!("topospec.system.System/transition/{t}/by/topospec.system.{c}/{o}"))
    .collect();
    required.push("topospec.system.IntroduceSystem/outcome/introduced".to_string());
    for command in [
        "IncubateSystem",
        "ValidateSystem",
        "GraduateSystem",
        "DeprecateSystem",
        "RetireSystem",
        "RequalifySystem",
    ] {
        required.push(format!("topospec.system.{command}/outcome/wrong-state"));
    }
    required.push("topospec.system.IntroduceSystem/outcome/identity-taken".to_string());
    required.push("topospec.system.ReviseSystem/outcome/revised".to_string());
    required.push("topospec.system.ReviseSystem/outcome/retired".to_string());
    required.push("topospec.system/authored/a-retired-system-id-is-not-reintroduced".to_string());
    required.push(
        "topospec.system/authored/a-system-is-revised-in-every-state-but-retired".to_string(),
    );
    required.push("topospec.system/authored/a-placeholder-is-marked-and-settled".to_string());
    for outcome in ["bound", "identity-taken", "unknown-system"] {
        required.push(format!("topospec.system.BindSystem/outcome/{outcome}"));
    }
    for outcome in [
        "relocated",
        "same-locator",
        "not-at-from",
        "binding-of-another-system",
    ] {
        required.push(format!("topospec.change.RelocateSystem/outcome/{outcome}"));
    }
    required.push(
        "topospec.change/authored/a-relocation-moves-one-binding-and-keeps-the-system".to_string(),
    );
    required
        .push("topospec.change/authored/a-relocation-is-refused-as-the-cli-refuses-it".to_string());
    // The authored scenarios that cover the refusals of `AssessSystem` (R30 (6)(e)).
    for scenario in [
        "a-system-records-only-a-declared-assessment",
        "a-system-records-one-assessment-of-each-name",
    ] {
        required.push(format!("topospec.ecosystem/authored/{scenario}"));
    }
    // The approval record of design § 22 R31 and the authored scenario that covers what synthesis
    // cannot witness of its unions.
    for outcome in ["recorded", "identity-taken"] {
        required.push(format!("topospec.policy.RecordApproval/outcome/{outcome}"));
    }
    required.push("topospec.policy/authored/a-graduation-is-approved-by-the-owner".to_string());
    let missing: Vec<&String> = required.iter().filter(|s| !passed.contains(*s)).collect();
    assert!(
        missing.is_empty(),
        "scenarios not passed: {missing:?}\npassed: {passed:?}"
    );
}

/// Design § 22 R14 holds one item for each item of the story's scope (story
/// `spec-review-fixes`), numbered (1) to (13), one for each decision of its fixes, (14) to (20),
/// and (21), the placeholders of story `kpi-catalogue` (R17 (10)).
#[test]
fn the_decision_record_holds_r14_with_one_item_per_scope_item() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/design/topospec-v0.1.md");
    let text = std::fs::read_to_string(&path).expect("the design reads");
    let row = text
        .lines()
        .find(|line| line.starts_with("| R14 |"))
        .expect("§ 22 has a row R14");
    for n in 1..=21 {
        assert!(row.contains(&format!("({n})")), "R14 has no item ({n})");
    }
    assert!(row.contains("`spec-review-fixes`"), "R14 names its story");
}
