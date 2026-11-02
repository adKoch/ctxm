//! Which fragment files the other templates of the library use, so an edit neither changes nor
//! removes a file another template still needs (ADR-019 §3).

use super::resolve::fragment_paths;
use crate::library::{LibraryStore, Manifest, StoreError};

/// The fragment paths of every template but the authored one.
pub(super) struct Usage {
    uses: Vec<Use>,
    /// Templates whose `template.toml` cannot be read, with their text: what they use is unknown.
    unreadable: Vec<Use>,
}

/// A template and a path it names: a fragment it uses, or (unreadable) its whole text.
struct Use {
    template: String,
    path: String,
}

impl Usage {
    pub fn read(store: &dyn LibraryStore, authored: &str) -> Result<Self, StoreError> {
        let mut usage = Self {
            uses: Vec::new(),
            unreadable: Vec::new(),
        };
        for template in store.list_templates()? {
            if template != authored {
                usage.add(store, template)?;
            }
        }
        Ok(usage)
    }

    fn add(&mut self, store: &dyn LibraryStore, template: String) -> Result<(), StoreError> {
        let Some(text) = store.read_template(&template)? else {
            return Ok(());
        };
        match Manifest::parse(&template, &text) {
            Ok(manifest) => self.uses.extend(fragment_paths(&manifest).map(|path| Use {
                template: template.clone(),
                path: path.to_string(),
            })),
            Err(_) => self.unreadable.push(Use {
                template,
                path: text,
            }),
        }
        Ok(())
    }

    /// The first other template that uses the fragment file `file`, directly or through a
    /// directory fragment holding it. A template that cannot be read uses it when its text names
    /// the file or one of its folders: what it means cannot be known, so the file is kept. The
    /// top folder is left out: it is a template's own folder, named by every link to it.
    pub fn user_of(&self, file: &str) -> Option<&str> {
        let using = |used: &&Use| covers(&used.path, file);
        let naming = |broken: &&Use| {
            let mut named = folders_and_self(file).skip(1);
            named.any(|path| broken.path.contains(path)) || broken.path.contains(file)
        };
        let user = self.uses.iter().find(using);
        let user = user.or_else(|| self.unreadable.iter().find(naming));
        user.map(|found| found.template.as_str())
    }
}

/// Whether the fragment at `fragment` is the file `file` or a directory holding it.
pub(super) fn covers(fragment: &str, file: &str) -> bool {
    match file.strip_prefix(fragment) {
        Some("") => true,
        Some(rest) => rest.starts_with('/'),
        None => false,
    }
}

/// `a`, `a/b` and `a/b/c` for `a/b/c`.
pub(super) fn folders_and_self(path: &str) -> impl Iterator<Item = &str> {
    let folders = path.match_indices('/').map(|(index, _)| &path[..index]);
    folders.chain(std::iter::once(path))
}
