//! Pins of what `Cargo.toml` says: the package facts, the two dependencies and the workspace (B01-AC-1), and the release profiles (B01-AC-2).
//! The manifest is read as text and parsed by hand (std only); comments and wording are not looked at here.

const MANIFEST: &str = include_str!("../Cargo.toml");

/// The `key = value` lines of one `[section]`, comments and blank lines left out.
fn section(name: &str) -> Vec<(String, String)> {
    let header = format!("[{name}]");
    let mut inside = false;
    let mut out = Vec::new();
    for line in MANIFEST.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == header;
        } else if inside && !line.is_empty() && !line.starts_with('#') {
            if let Some((key, value)) = line.split_once('=') {
                out.push((key.trim().to_string(), value.trim().to_string()));
            }
        }
    }
    out
}

fn get(name: &str, key: &str) -> String {
    let found = section(name).into_iter().find(|(k, _)| k == key);
    found.unwrap_or_else(|| panic!("[{name}] has no `{key}`")).1
}

/// The quoted strings of a `[ "a", "b" ]` array value, in order.
fn strings(array: &str) -> Vec<String> {
    let inner = array.trim().trim_start_matches('[').trim_end_matches(']');
    inner.split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect()
}

/// The value of `key` inside an inline table `{ a = 1, b = [..] }`, as written.
fn inline(table: &str, key: &str) -> String {
    let body = format!(" {}", table.trim().trim_start_matches('{').trim_end_matches('}'));
    let at = body.find(&format!(" {key} =")).unwrap_or_else(|| panic!("no `{key}` in {table}"));
    let rest = body[at + key.len() + 3..].trim_start();
    let end = if rest.starts_with('[') { rest.find(']').map(|i| i + 1) } else { rest.find(',') };
    rest[..end.unwrap_or(rest.len())].trim().to_string()
}

#[test]
fn b01_ac1_package_facts() {
    assert_eq!(get("package", "name"), "\"phonolite\"", "B01-AC-1 name");
    assert_eq!(get("package", "version"), "\"0.1.0\"", "B01-AC-1 version");
    assert_eq!(get("package", "edition"), "\"2021\"", "B01-AC-1 edition");
    assert_eq!(get("package", "rust-version"), "\"1.75\"", "B01-AC-1 rust-version");
    assert_eq!(get("package", "license"), "\"(MIT OR Apache-2.0) AND OFL-1.1\"", "B01-AC-1 license");
}

#[test]
fn b01_ac1_exactly_two_dependencies() {
    let deps = section("dependencies");
    let names: Vec<&str> = deps.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names, ["phonolite-mpeg", "protolith"], "B01-AC-1 dependencies");
    assert_eq!(inline(&deps[0].1, "path"), "\"mpeg\"", "B01-AC-1 phonolite-mpeg path");
    assert_eq!(inline(&deps[1].1, "path"), "\"../protolith\"", "B01-AC-1 protolith path");
    assert_eq!(inline(&deps[1].1, "default-features"), "false", "B01-AC-1 protolith default features");
    let mut features = strings(&inline(&deps[1].1, "features"));
    features.sort();
    assert_eq!(features, ["bmp", "font-terminus-12", "ui", "x11"], "B01-AC-1 protolith features");
}

#[test]
fn b01_ac1_workspace_members() {
    let members = strings(&get("workspace", "members"));
    assert_eq!(members, ["mpeg"], "B01-AC-1 workspace members (the package itself is the root)");
}

#[test]
fn b01_ac2_release_profile() {
    assert_eq!(get("profile.release", "opt-level"), "\"z\"", "B01-AC-2 opt-level");
    assert_eq!(get("profile.release", "lto"), "\"fat\"", "B01-AC-2 lto");
    assert_eq!(get("profile.release", "codegen-units"), "1", "B01-AC-2 codegen-units");
    assert_eq!(get("profile.release", "panic"), "\"abort\"", "B01-AC-2 panic");
    assert_eq!(get("profile.release", "strip"), "true", "B01-AC-2 strip");
}

#[test]
fn b01_ac2_decoder_built_for_speed() {
    let profile = section("profile.release.package.phonolite-mpeg");
    assert_eq!(profile, [("opt-level".to_string(), "3".to_string())], "B01-AC-2 phonolite-mpeg opt-level");
}
