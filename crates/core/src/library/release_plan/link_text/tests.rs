use super::{write_links, PinnedLink};
use crate::library::releases::TemplateName;
use crate::library::version::TemplateReference;
use crate::library::ReleasePlanError;

fn pinned_at_base_1_1(entry: usize) -> PinnedLink {
    PinnedLink {
        entry,
        latest: TemplateReference::parse("base@1.1").unwrap(),
    }
}

// catches: an edit of the text that changes more than the pinned links' values (here one value
// written over twice) released anyway, because nothing reads the edited text back.
#[test]
fn a_text_that_does_not_read_back_with_only_its_links_changed_is_refused() {
    let template = TemplateName::parse("game").unwrap();
    let written = "[[entry]]\nlink = \"base\"\n";
    let twice = [pinned_at_base_1_1(0), pinned_at_base_1_1(0)];

    let error = ReleasePlanError::from(write_links(&template, written, &twice).unwrap_err());

    let unwritable = ReleasePlanError::LinksUnwritable {
        template: "game".to_string(),
    };
    assert_eq!(error, unwritable);
}
