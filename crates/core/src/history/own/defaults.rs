//! The template defaults a history keeps for the own layer (REQ-011 §3): the lock's `[defaults]`.

use std::collections::BTreeMap;

use crate::draft::OwnFragment;

/// The templates' variable defaults the history keeps for the own layer `own`, out of the
/// `template_variables` its whole was flattened with: every one when a part of the layer is
/// rendered, as a part may read any; none otherwise, so a project without a rendered own part
/// records nothing. An unapply that leaves no template renders the parts with them
/// (`unapply/own.rs`), where the library is not read.
pub fn own_layer_defaults(
    own: &[OwnFragment],
    template_variables: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    match own.iter().any(|fragment| fragment.render) {
        true => template_variables.clone(),
        false => BTreeMap::new(),
    }
}
