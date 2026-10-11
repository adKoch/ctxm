//! Loading one golden vector case from its folder (layout: `tests/vectors/README.md`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const OPERATION_FILE: &str = "operation";
const EXPECTED_FILE: &str = "expected";
const EXPECTED_CONFLICT_FILE: &str = "expected-conflict";
const SETTING_KEYS: [&str; 2] = ["operation", "merge-type"];

/// What an operation produced, or what a case expects it to produce. Bytes, so binary files are
/// compared exactly as stored.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Merged(Vec<u8>),
    Conflicted(Vec<u8>),
}

impl Outcome {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Outcome::Merged(bytes) | Outcome::Conflicted(bytes) => bytes,
        }
    }
}

pub struct Case {
    pub operation: String,
    pub merge_type: Option<String>,
    pub inputs: BTreeMap<String, Vec<u8>>,
    pub expected: Outcome,
}

pub fn load_case(folder: &Path) -> Result<Case, String> {
    let mut files = read_files(folder)?;
    let settings = parse_settings(&take_settings_file(&mut files)?)?;
    let operation = settings
        .get("operation")
        .cloned()
        .ok_or("the `operation` file has no `operation:` line")?;
    let expected = take_expected(&mut files)?;
    Ok(Case {
        operation,
        merge_type: settings.get("merge-type").cloned(),
        inputs: files,
        expected,
    })
}

fn read_files(folder: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("cannot read folder: {error}"))?;
    let mut files = BTreeMap::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let bytes = fs::read(&path).map_err(|error| format!("cannot read {name}: {error}"))?;
        files.insert(name, bytes);
    }
    Ok(files)
}

fn take_settings_file(files: &mut BTreeMap<String, Vec<u8>>) -> Result<String, String> {
    let bytes = files
        .remove(OPERATION_FILE)
        .ok_or_else(|| format!("missing file `{OPERATION_FILE}`"))?;
    String::from_utf8(bytes).map_err(|_| format!("`{OPERATION_FILE}` is not UTF-8 text"))
}

fn take_expected(files: &mut BTreeMap<String, Vec<u8>>) -> Result<Outcome, String> {
    match (
        files.remove(EXPECTED_FILE),
        files.remove(EXPECTED_CONFLICT_FILE),
    ) {
        (Some(output), None) => Ok(Outcome::Merged(output)),
        (None, Some(marked)) => Ok(Outcome::Conflicted(marked)),
        (None, None) => Err(format!(
            "missing `{EXPECTED_FILE}` or `{EXPECTED_CONFLICT_FILE}`"
        )),
        (Some(_), Some(_)) => Err(format!(
            "`{EXPECTED_FILE}` and `{EXPECTED_CONFLICT_FILE}` are both present"
        )),
    }
}

/// Unknown keys are rejected so a misspelt `merge-type:` cannot silently run the default.
fn parse_settings(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut settings = BTreeMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("`{OPERATION_FILE}` line without `key: value`: `{line}`"))?;
        let key = key.trim();
        if !SETTING_KEYS.contains(&key) {
            return Err(format!("unknown key `{key}` in `{OPERATION_FILE}`"));
        }
        settings.insert(key.to_string(), value.trim().to_string());
    }
    Ok(settings)
}
