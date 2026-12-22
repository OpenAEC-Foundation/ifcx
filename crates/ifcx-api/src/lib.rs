//! A project session over ordered IFCX source documents.
//!
//! The application supplies the sources and chooses one edit target. Reads
//! compose whole attributes at exact paths. Applying edits changes only the
//! target in memory. Keep domain types and file publication in the caller.
//!
//! ```
//! use ifcx_api::{Layer, Project};
//! use ifcx_core::parser;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let design = parser::from_str(r#"{"data":[{"path":"K1","attributes":{"example::width":400}}]}"#)?;
//! let drawing = parser::from_str(r#"{"data":[]}"#)?;
//! let mut project = Project::from_layers([
//!     Layer::read_only("design", design),
//!     Layer::writable("drawing", drawing),
//! ])?;
//! let mut edit = project.begin_edit("drawing")?;
//! edit.set_attribute("K1", "example::label", "K-02");
//! let changes = edit.finish();
//! let drawing = project.apply(&changes)?;
//! assert_eq!(drawing.attribute("K1", "example::label").unwrap(), "K-02");
//! assert!(drawing.attribute("K1", "example::width").is_none());
//! assert_eq!(project.view().attribute("K1", "example::width").unwrap().source, "design");
//! # Ok(())
//! # }
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod edit;
mod project;

pub use edit::{AttributeEdit, ChangeSet, EditSession};
pub use project::{Attribute, Layer, Project, View};

/// Failures while resolving a project, selecting a target or applying a batch.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A project requires at least one source.
    #[error("project has no layers")]
    NoLayers,
    /// Each layer needs a caller-supplied identity.
    #[error("empty layer ID")]
    EmptyLayerId,
    /// A repeated source or import cycle needs explicit resolution.
    #[error("repeated layer ID '{0}'")]
    DuplicateLayer(String),
    /// A caller-provided resolver failed.
    #[error("failed to import '{uri}' from '{parent}': {source}")]
    Import {
        /// Importing source.
        parent: String,
        /// Original import URI.
        uri: String,
        /// Error from the resolver.
        source: ifcx_core::IfcxError,
    },
    /// The project contains no source with this ID.
    #[error("unknown layer '{0}'")]
    UnknownLayer(String),
    /// This source was registered for reading only.
    #[error("read-only layer '{0}'")]
    ReadOnly(String),
    /// The change set belongs to a previous revision or another session.
    #[error("layer '{0}' no longer matches the change set's base revision")]
    StaleBase(String),
    /// Both the path and attribute name must be nonempty.
    #[error("empty path or attribute name")]
    EmptyAddress,
    /// Several rows in the selected source define the same key.
    #[error("multiple contributions to '{key}' at '{path}' in the edit target")]
    AmbiguousAttribute {
        /// Object path in the source.
        path: String,
        /// Repeated key.
        key: String,
    },
}
