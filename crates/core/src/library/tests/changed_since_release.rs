//! Test support: a library where `coding` was released at 2.0 and has changed since, for any
//! core test of what a link with a version reads. `coding` at 2.0 holds a file, an executable
//! file, a directory and a plain link to `base`; since then every one of them changed, `coding`
//! gained an entry and a link to `extra`. Templates that link it: `game` (`coding@2.0`), `plain`
//! (`coding`), `ahead` (`coding@9.9`, never released).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::library::{Library, ReadFrom, Releases, TemplateName, TemplateReference};

/// A file as a reader gives it: a target in the project, or a fragment's path in a copy.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReadFile {
    pub path: String,
    pub bytes: Vec<u8>,
    pub executable: bool,
}

/// One file `coding@2.0` brings, as it was released.
struct Released {
    fragment: &'static str,
    target: &'static str,
    bytes: &'static [u8],
    executable: bool,
}

const RELEASED: [Released; 5] = [
    released("base/rule.md", "BASE.md", b"Base as released.\n", false),
    released("coding/rule.md", "RULE.md", b"Rule as released.\n", false),
    released("coding/hook.sh", "hooks/check.sh", b"echo released\n", true),
    released(
        "coding/skill/a.md",
        "skills/coding/a.md",
        b"A as released.\n",
        false,
    ),
    released(
        "coding/skill/b.md",
        "skills/coding/b.md",
        b"B as released.\n",
        false,
    ),
];

const fn released(
    fragment: &'static str,
    target: &'static str,
    bytes: &'static [u8],
    executable: bool,
) -> Released {
    Released {
        fragment,
        target,
        bytes,
        executable,
    }
}

const CODING_AT_RELEASE: &str = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n\
     [[entry]]\nfragment = \"coding/hook.sh\"\ntarget = \"hooks/check.sh\"\n\
     [[entry]]\nfragment = \"coding/skill\"\ntarget = \"skills/coding\"\n\
     [[entry]]\nlink = \"base\"\n";

const BASE: &str = "[[entry]]\nfragment = \"base/rule.md\"\ntarget = \"BASE.md\"\n";

const EXTRA: &str = "[[entry]]\nfragment = \"extra/rule.md\"\ntarget = \"EXTRA.md\"\n";

pub struct ChangedSinceRelease {
    pub now: MemoryStore,
    pub past: MemoryLibrary,
}

impl ChangedSinceRelease {
    pub fn new() -> Self {
        let now = changed_since_release();
        let past = MemoryLibrary::new(at_release())
            .with_release("coding", "2.0", 100)
            .with_commit(now.clone());
        Self { now, past }
    }

    /// The same library with one more template now, which no release holds.
    pub fn with_template(self, name: &str, text: &str) -> Self {
        let now = self.now.with_template(name, text);
        Self { now, ..self }
    }

    /// The library as an entry point hands it to the core: its content now and its releases.
    pub fn library(&self) -> Library<'_> {
        Library {
            store: &self.now,
            releases: &self.past,
        }
    }

    /// Where every entry `coding@2.0` brings is read.
    pub fn at_release(&self) -> ReadFrom {
        let reference = TemplateReference::parse("coding@2.0").unwrap();
        let name = TemplateName::parse(reference.name()).unwrap();
        let releases = Releases::of_template(&self.past, &name).unwrap();
        let release = releases.latest().unwrap().clone();
        ReadFrom::Release { reference, release }
    }
}

/// `coding@2.0`'s files by target, as an apply writes them.
pub fn released_targets() -> Vec<ReadFile> {
    let files = RELEASED.iter().map(|file| (file.target.to_string(), file));
    sorted(files.collect())
}

/// `coding@2.0`'s files by fragment, as a copy named `copy` owns them.
pub fn released_copies() -> Vec<ReadFile> {
    let files = RELEASED
        .iter()
        .map(|file| (format!("copy/{}", file.fragment), file));
    sorted(files.collect())
}

fn sorted(files: Vec<(String, &Released)>) -> Vec<ReadFile> {
    let mut read: Vec<ReadFile> = files
        .into_iter()
        .map(|(path, file)| ReadFile {
            path,
            bytes: file.bytes.to_vec(),
            executable: file.executable,
        })
        .collect();
    read.sort();
    read
}

fn at_release() -> MemoryStore {
    let mut store = MemoryStore::default()
        .with_template("coding", CODING_AT_RELEASE)
        .with_template("base", BASE)
        .with_directory("coding/skill");
    for file in &RELEASED {
        store = store.with_fragment_bytes(file.fragment, file.bytes);
        if file.executable {
            store = store.with_executable(file.fragment);
        }
    }
    store
}

/// Every fragment edited, the executable mark dropped, a directory file gone and one added, an
/// entry and a link added; and the templates that link `coding`.
fn changed_since_release() -> MemoryStore {
    let coding_now = format!(
        "{CODING_AT_RELEASE}[[entry]]\nfragment = \"coding/new.md\"\ntarget = \"NEW.md\"\n\
         [[entry]]\nlink = \"extra\"\n"
    );
    MemoryStore::default()
        .with_template("coding", &coding_now)
        .with_template("base", BASE)
        .with_template("extra", EXTRA)
        .with_directory("coding/skill")
        .with_fragment_bytes("extra/rule.md", b"Extra.\n")
        .with_fragment_bytes("base/rule.md", b"Base edited since.\n")
        .with_fragment_bytes("coding/rule.md", b"Rule edited since.\n")
        .with_fragment_bytes("coding/hook.sh", b"echo edited since\n")
        .with_fragment_bytes("coding/skill/a.md", b"A edited since.\n")
        .with_fragment_bytes("coding/skill/c.md", b"C added since.\n")
        .with_fragment_bytes("coding/new.md", b"New since.\n")
        .with_template("game", "[[entry]]\nlink = \"coding@2.0\"\n")
        .with_template("plain", "[[entry]]\nlink = \"coding\"\n")
        .with_template("ahead", "[[entry]]\nlink = \"coding@9.9\"\n")
}
