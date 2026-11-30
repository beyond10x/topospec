//! Writes `marker` beside this file when Cargo runs it. The Cargo adapter's test fails if the
//! marker exists after discovery: discovery never runs a repository's scripts (design § 16).

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    std::fs::write(std::path::Path::new(&dir).join("marker"), "build.rs ran\n")
        .expect("write the marker");
}
