//! Renders fragments with MiniJinja, configured so a template can reach nothing but its inputs.

use minijinja::{AutoEscape, Environment, UndefinedBehavior};

use super::context::RenderContext;
use super::error::RenderError;
use crate::library::FlatEntry;

/// The only global functions a fragment may call; everything else the engine registers (such as
/// `debug()`, which dumps the whole context) is removed.
const ALLOWED_GLOBALS: [&str; 3] = ["range", "dict", "namespace"];

/// One fragment of a flattened template with its bytes, as read by the caller.
#[derive(Debug, Clone, Copy)]
pub struct FragmentText<'a> {
    /// Names the fragment in errors and says whether it is opted in.
    pub entry: &'a FlatEntry,
    /// The fragment as stored; text when the entry is opted in.
    pub bytes: &'a [u8],
}

/// Renders fragments; build it once and reuse it.
pub struct Renderer {
    pub(super) engine: Environment<'static>,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    /// No loader is set and the `multi_template` feature is off, so `include`, `import` and
    /// `extends` are refused. Undefined variables are errors. The trailing newline is kept so
    /// the rendered text differs from the fragment only where a variable stood.
    pub fn new() -> Self {
        let mut engine = Environment::new();
        engine.set_undefined_behavior(UndefinedBehavior::Strict);
        engine.set_keep_trailing_newline(true);
        // The default callback escapes by the fragment's file extension (.html, .xml ...); a
        // value must not change with the file name. `{% autoescape true %}` stays the author's choice.
        engine.set_auto_escape_callback(|_| AutoEscape::None);
        remove_unlisted_globals(&mut engine);
        Self { engine }
    }

    /// The text to merge: rendered when the entry is opted in, otherwise the fragment's own
    /// bytes, `{{ }}` included.
    pub fn render_entry(
        &self,
        fragment: FragmentText<'_>,
        context: &RenderContext,
    ) -> Result<Vec<u8>, RenderError> {
        if !fragment.entry.render {
            return Ok(fragment.bytes.to_vec());
        }
        self.render_text(fragment, context).map(String::into_bytes)
    }

    /// Renders a format-2 `entry.target` expression with the same strict sandbox used for
    /// fragment content, regardless of `entry.render`. Format-1 entries keep their literal target
    /// unchanged.
    pub fn render_target(
        &self,
        entry: &FlatEntry,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        if !entry.renders_target() {
            return Ok(entry.target.clone());
        }
        self.render_target_expression(&entry.fragment, &entry.target, context)
    }

    /// Renders a format-2 target expression string with the strict sandbox.
    pub(crate) fn render_target_expression(
        &self,
        name: &str,
        target: &str,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        self.engine
            .render_named_str(name, target, context.as_value())
            .map_err(|error| RenderError::from_engine(name, &error, self.unfilled(target, context)))
    }

    /// Renders every fragment; when any fails, returns the errors of all of them and no output,
    /// so the caller can report them before writing anything (ADR-007).
    pub fn render_all(
        &self,
        fragments: &[FragmentText<'_>],
        context: &RenderContext,
    ) -> Result<Vec<Vec<u8>>, Vec<RenderError>> {
        let results: Vec<_> = fragments
            .iter()
            .map(|fragment| self.render_entry(*fragment, context))
            .collect();
        if results.iter().all(Result::is_ok) {
            return Ok(results.into_iter().flatten().collect());
        }
        Err(results.into_iter().filter_map(Result::err).collect())
    }

    fn render_text(
        &self,
        fragment: FragmentText<'_>,
        context: &RenderContext,
    ) -> Result<String, RenderError> {
        let name = &fragment.entry.fragment;
        let text = std::str::from_utf8(fragment.bytes).map_err(|_| RenderError::not_utf8(name))?;
        self.engine
            .render_named_str(name, text, context.as_value())
            .map_err(|error| RenderError::from_engine(name, &error, self.unfilled(text, context)))
    }

    /// The variables `text` reads that neither `context` nor a global holds, sorted: the
    /// engine's strict mode fails on the first without naming it. Found without running the
    /// text, so one only an untaken branch reads is named too.
    fn unfilled(&self, text: &str, context: &RenderContext) -> Vec<String> {
        let Ok(template) = self.engine.template_from_str(text) else {
            return Vec::new();
        };
        let is_global = |name: &str| self.engine.globals().any(|(global, _)| global == name);
        let mut unfilled: Vec<String> = template
            .undeclared_variables(false)
            .into_iter()
            .filter(|name| !context.holds(name) && !is_global(name))
            .collect();
        unfilled.sort();
        unfilled
    }
}

/// An allow-list, so a global added by a later MiniJinja version is refused until chosen here.
fn remove_unlisted_globals(engine: &mut Environment<'static>) {
    let unlisted: Vec<String> = engine
        .globals()
        .map(|(name, _)| name.to_string())
        .filter(|name| !ALLOWED_GLOBALS.contains(&name.as_str()))
        .collect();
    for name in unlisted {
        engine.remove_global(&name);
    }
}
