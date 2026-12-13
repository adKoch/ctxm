//! Rendering: fills the variables of an opted-in fragment before it is merged (ADR-007). Pure:
//! the inputs are the fragment bytes, the variables and the built-ins; templates can include or
//! import nothing, and an undefined variable is an error. Applying it to files is TSK-013.

mod context;
mod error;
mod renderer;

#[cfg(test)]
mod tests;

pub use context::{ProjectBuiltins, RenderContext, VariableLayers};
pub use error::{RenderError, RenderProblem};
pub use renderer::{FragmentText, Renderer};
