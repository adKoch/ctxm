//! The identifier of a release plan: SHA-256 over everything the release stores and everything
//! its review shows, as an apply plan's is made (`apply::identity::Fingerprint`).

use super::{FileState, ReviewedFile, TemplateFile};
use crate::apply::identity::Fingerprint;
use crate::library::releases::{NewRelease, Release};

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm release plan 2";

/// The release's template, version, released text and the library's identifier it was read
/// at; the latest version before it with its commit and its release time; then each reviewed
/// file.
pub(super) fn identify(
    release: &NewRelease,
    since: Option<&Release>,
    review: &[ReviewedFile],
) -> String {
    let mut hash = Fingerprint::new(IDENTITY_VERSION);
    hash.text(release.template.as_str());
    hash.text(&release.version.to_string());
    hash.text(&release.manifest);
    hash.text(&release.read_at);
    hash_since(&mut hash, since);
    hash.count(review.len());
    review
        .iter()
        .for_each(|reviewed| hash_file(&mut hash, reviewed));
    hash.finish()
}

fn hash_since(hash: &mut Fingerprint, since: Option<&Release>) {
    hash.flag(since.is_some());
    if let Some(latest) = since {
        hash.text(&latest.version.to_string());
        hash.text(&latest.commit);
        hash.text(&latest.released_at.unix_seconds().to_string());
    }
}

fn hash_file(hash: &mut Fingerprint, reviewed: &ReviewedFile) {
    match &reviewed.file {
        TemplateFile::Manifest => hash.text("template.toml"),
        TemplateFile::Fragment(path) => {
            hash.text("fragment");
            hash.text(path);
        }
    }
    hash_state(hash, reviewed.before.as_ref());
    hash_state(hash, reviewed.after.as_ref());
}

fn hash_state(hash: &mut Fingerprint, state: Option<&FileState>) {
    hash.flag(state.is_some());
    if let Some(state) = state {
        hash.flag(state.executable);
        hash.bytes(&state.bytes);
    }
}
