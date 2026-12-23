//! A project session over ordered IFCX source documents.
//!
//! The application supplies the sources and chooses one edit target. Reads
//! compose whole attributes at exact paths. Applying edits changes only the
//! target in memory. Publish one JSON layer through a caller-supplied
//! conditional write or use the native local file adapter.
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
#[cfg(not(target_arch = "wasm32"))]
mod file;
mod project;
mod storage;

pub use edit::{AttributeEdit, ChangeSet, EditSession};
pub use ifcx_core::save::SaveError;
pub use project::{Attribute, Layer, Project, View};
pub use storage::PreparedSave;

/// Failures while resolving, editing or saving a project.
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
    /// A parsed document alone cannot provide the original JSON text.
    #[error("layer '{0}' has no original JSON text")]
    MissingSource(String),
    /// The local file adapter needs a layer opened from a file.
    #[error("layer '{0}' has no local file")]
    MissingFile(String),
    /// The current source could not be merged without losing information.
    #[error(transparent)]
    Merge(#[from] SaveError),
    /// A source could not be read as an IFCX document.
    #[error(transparent)]
    Document(#[from] ifcx_core::IfcxError),
    /// The storage version no longer matches the prepared write.
    #[error("source '{0}' changed in storage; read it again before retrying")]
    StorageChanged(String),
    /// An external edit changed the import graph of an open layer.
    #[error("imports of '{0}' changed; resolve the project again before saving")]
    ImportsChanged(String),
    /// A caller rejected a candidate before publishing it.
    #[error("validation failed: {0}")]
    Validation(String),
    /// Reading, locking or replacing a local file failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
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
