//! What a project's turn in `update --all` adds to its update: the notices printed after the
//! review, before the question, and the project's path, which its notes on stderr name because
//! the heading naming it is on stdout.

use ctxm_core::library::PlanClashes;

use crate::commands::clashes;
use crate::output::Output;

pub struct Turn<'a> {
    pub notices: &'a [String],
    /// The project's path in the registry; `None` for `ctxm update` of one project.
    pub project: Option<&'a str>,
}

impl Turn<'_> {
    /// The update of the project in the current directory alone.
    pub const ALONE: Turn<'static> = Turn {
        notices: &[],
        project: None,
    };

    /// `clashes::note_unread`, naming the project in a turn of `update --all`.
    pub fn note_unread(&self, clashes: &PlanClashes, output: &Output) {
        if let Some(note) = clashes::unread_note(clashes, self.project) {
            output.note(&note);
        }
    }
}
