//! The documentation site is published from `main` (`.github/workflows/pages.yml`) and the
//! README's status paragraph says what the command line does today and links the published site.
//! These tests read the workflow file and `README.md`.

use std::path::PathBuf;

use serde_yaml_ng::Value as Yaml;

/// The workflow that builds, checks and publishes the site, relative to the repository root.
const WORKFLOW: &str = ".github/workflows/pages.yml";
/// The condition of the deploy job and of the upload step: the ref is `main`, on a push or by
/// hand. A pull request and a manual run from another branch build and check and deploy nothing.
const DEPLOY_IF: &str = "github.ref == 'refs/heads/main' && (github.event_name == 'push' || github.event_name == 'workflow_dispatch')";
/// The published site.
const SITE: &str = "https://beyond10x.github.io/topospec/";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    let path = repo_root().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

fn workflow() -> Yaml {
    serde_yaml_ng::from_str(&read(WORKFLOW)).unwrap_or_else(|e| panic!("{WORKFLOW}: {e}"))
}

/// The mapping `permissions` as pairs of strings, sorted.
fn permissions(value: &Yaml) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = value
        .as_mapping()
        .unwrap_or_else(|| panic!("permissions is a mapping: {value:?}"))
        .iter()
        .map(|(k, v)| {
            let k = k.as_str().expect("a permission name").to_string();
            let v = v.as_str().expect("a permission level").to_string();
            (k, v)
        })
        .collect();
    pairs.sort();
    pairs
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Whether `uses` names `action` pinned by a full commit SHA: `<action>@<40 lowercase hex>`.
fn pinned(uses: &str, action: &str) -> bool {
    uses.strip_prefix(action)
        .and_then(|rest| rest.strip_prefix('@'))
        .is_some_and(|sha| {
            sha.len() == 40 && sha.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
        })
}

/// The steps of the job `name`.
fn steps<'a>(workflow: &'a Yaml, name: &str) -> &'a Vec<Yaml> {
    workflow["jobs"][name]["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("jobs.{name}.steps"))
}

/// The one step of `steps` that uses `action`, with its position.
fn step_using<'a>(steps: &'a [Yaml], action: &str) -> (usize, &'a Yaml) {
    let found: Vec<(usize, &Yaml)> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.split('@').next() == Some(action))
        })
        .collect();
    assert_eq!(found.len(), 1, "one step uses {action}: {found:?}");
    found[0]
}

#[test]
fn the_pin_check_takes_only_a_full_commit_sha() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    assert!(pinned(
        &format!("actions/deploy-pages@{sha}"),
        "actions/deploy-pages"
    ));
    for refused in [
        "actions/deploy-pages@v5".to_string(),
        "actions/deploy-pages@v5.0.1".to_string(),
        format!("actions/deploy-pages@{}", &sha[..39]),
        format!("actions/deploy-pages@{sha}0"),
        format!("actions/deploy-pages@{}", sha.to_uppercase()),
        format!("actions/deploy-pages-x@{sha}"),
        format!("actions/deploy-pages{sha}"),
    ] {
        assert!(!pinned(&refused, "actions/deploy-pages"), "{refused}");
    }
}

/// The deploy job: it runs on [`DEPLOY_IF`] only, needs the build job, alone holds `pages: write`
/// and `id-token: write` (the workflow default stays `contents: read`), deploys to the
/// `github-pages` environment with `actions/deploy-pages`, and the build job uploads
/// `website/build` with `actions/upload-pages-artifact` under the same condition, after every
/// check of the site. A pull request still runs the build job; every action is pinned by SHA.
#[test]
fn the_site_is_deployed_from_main_only_by_a_job_that_alone_may_write_pages() {
    let flow = workflow();

    let on = &flow["on"];
    let branches: Vec<Option<&str>> = on["push"]["branches"]
        .as_sequence()
        .expect("on.push.branches")
        .iter()
        .map(Yaml::as_str)
        .collect();
    assert_eq!(branches, [Some("main")], "a push to main");
    for event in ["pull_request", "workflow_dispatch"] {
        assert!(on.get(event).is_some(), "the workflow runs on {event}");
    }
    assert_eq!(
        permissions(&flow["permissions"]),
        pairs(&[("contents", "read")]),
        "the workflow default"
    );
    assert_eq!(
        flow["concurrency"]["cancel-in-progress"].as_str(),
        Some("${{ github.event_name == 'pull_request' }}"),
        "only a pull request's run is cancelled by a later one; a deploy from main is not"
    );

    let jobs = flow["jobs"].as_mapping().expect("jobs");
    let names: Vec<&str> = jobs.keys().map(|k| k.as_str().expect("a job id")).collect();
    assert_eq!(names, ["build", "deploy"], "the jobs");

    let build = &flow["jobs"]["build"];
    assert_eq!(build["name"].as_str(), Some("Build documentation"));
    assert!(
        build.get("if").is_none(),
        "the build job runs on every event"
    );
    assert!(
        build.get("permissions").is_none(),
        "the build job keeps the workflow default"
    );
    let build_steps = steps(&flow, "build");
    let (upload_at, upload) = step_using(build_steps, "actions/upload-pages-artifact");
    assert_eq!(
        upload["if"].as_str(),
        Some(DEPLOY_IF),
        "the upload's condition"
    );
    assert_eq!(upload["with"]["path"].as_str(), Some("website/build"));
    assert_eq!(
        upload_at,
        build_steps.len() - 1,
        "the upload follows every build and check step of the site"
    );

    let deploy = &flow["jobs"]["deploy"];
    assert_eq!(
        deploy["if"].as_str(),
        Some(DEPLOY_IF),
        "the deploy's condition"
    );
    let needs = match &deploy["needs"] {
        Yaml::String(one) => vec![one.as_str()],
        Yaml::Sequence(many) => many.iter().filter_map(Yaml::as_str).collect(),
        other => panic!("jobs.deploy.needs: {other:?}"),
    };
    assert_eq!(needs, ["build"], "the deploy needs the build");
    assert_eq!(
        permissions(&deploy["permissions"]),
        pairs(&[("id-token", "write"), ("pages", "write")]),
        "the deploy job's permissions"
    );
    assert_eq!(deploy["environment"]["name"].as_str(), Some("github-pages"));
    let (_, deploy_step) = step_using(steps(&flow, "deploy"), "actions/deploy-pages");
    let id = deploy_step["id"]
        .as_str()
        .expect("the deploy step has an id");
    assert_eq!(
        deploy["environment"]["url"].as_str(),
        Some(format!("${{{{ steps.{id}.outputs.page_url }}}}").as_str()),
        "the environment shows the page URL"
    );
    let minutes = deploy["timeout-minutes"]
        .as_u64()
        .expect("the deploy job is bounded by timeout-minutes");
    assert!((1..=15).contains(&minutes), "timeout-minutes {minutes}");

    for name in ["build", "deploy"] {
        for step in steps(&flow, name) {
            if let Some(uses) = step["uses"].as_str() {
                let action = uses.split('@').next().unwrap_or_default();
                assert!(pinned(uses, action), "jobs.{name}: {uses} is pinned by SHA");
            }
        }
    }
    for action in ["actions/upload-pages-artifact", "actions/deploy-pages"] {
        let job = if action.ends_with("artifact") {
            "build"
        } else {
            "deploy"
        };
        let (_, step) = step_using(steps(&flow, job), action);
        assert!(
            pinned(step["uses"].as_str().unwrap_or_default(), action),
            "{action} is pinned by SHA"
        );
    }
}

/// The subcommands of the CLI, read from its usage line `topospec <a|b|...> [args]`.
fn subcommands() -> Vec<String> {
    let main = read("crates/topospec-cli/src/main.rs");
    let usage = main
        .lines()
        .find(|l| l.starts_with("const USAGE: &str = "))
        .expect("the CLI's USAGE line");
    let list = usage
        .split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(list, _)| list)
        .expect("the subcommands in <...>");
    let names: Vec<String> = list.split('|').map(str::to_string).collect();
    assert!(names.len() > 1, "{usage}");
    names
}

/// The README's status paragraph, the one that starts with `**Status:**`, its whitespace
/// collapsed to single spaces.
fn status_paragraph(readme: &str) -> String {
    let paragraphs: Vec<String> = readme
        .split("\n\n")
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|p| p.starts_with("**Status:**"))
        .collect();
    assert_eq!(paragraphs.len(), 1, "one status paragraph: {paragraphs:?}");
    paragraphs[0].clone()
}

/// The status paragraph names every subcommand of the CLI as `` `topospec <name>`` ``, says
/// nowhere that a subcommand does nothing, and links the published site.
#[test]
fn the_readme_status_names_every_subcommand_and_links_the_published_site() {
    let readme = read("README.md");
    let flat = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    for stale in ["do nothing", "does nothing"] {
        assert!(!flat.contains(stale), "README.md says {stale:?}");
    }
    let status = status_paragraph(&readme);
    for name in subcommands() {
        assert!(
            status.contains(&format!("`topospec {name}")),
            "the status paragraph names `topospec {name}`: {status}"
        );
    }
    assert!(
        status.contains(&format!("]({SITE})")),
        "the status paragraph links {SITE}: {status}"
    );
}
