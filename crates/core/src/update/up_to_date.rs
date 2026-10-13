//! Whether an update brings nothing new, the test `ctxm update` and the API's `getIncoming` share
//! so they cannot disagree.

use crate::history::History;

use super::{UpdateChange, UpdatePlan};

impl UpdatePlan {
    /// Nothing new: the history after the update is the one `before` the update (same pin and
    /// values), and no file is written, so writing would change nothing.
    pub fn is_up_to_date(&self, before: &History) -> bool {
        let left_alone = |change| matches!(change, UpdateChange::Unchanged | UpdateChange::Skip);
        *self.history() == before.clone().sorted()
            && self.files().iter().all(|file| left_alone(file.change))
    }
}
