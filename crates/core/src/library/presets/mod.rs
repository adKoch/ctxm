//! Composable variable presets (REQ-014): preset names (`[A-Za-z0-9_-]+`), ordered preset lists,
//! library-level `local/presets/<name>.toml` files, and pinned resolution with template-local
//! `[presets.<name>]` overrides. The page: `wiki/pages/core/library/templates/presets.md`.

mod error;
mod file;
mod name;
mod resolve;

pub use error::PresetError;
pub use file::PresetFile;
pub use name::{check_preset_list, check_preset_name, parse_preset_list, PresetNameProblem};
pub use resolve::{PresetScope, PresetSource, PresetSummary};
