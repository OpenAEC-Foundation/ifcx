//! # ifcx-core
//!
//! Read and write IFCX JSON with [`parser`]. The [`document`] module defines
//! the data model. Use [`query`] to filter entries and [`compose`] to combine
//! contributions from multiple layers. An application that saves a file it
//! opened uses [`save`], which keeps everything it does not know.
//!
//! ## Header metadata
//!
//! Header metadata is optional. An absent header or field stays absent when saved,
//! while an explicitly empty string stays empty. In the Rust API these are
//! `None` and `Some(String::new())`, respectively. Explicit JSON `null` is rejected
//! for headers and their string fields. [`IfcxDocument::new`] supplies metadata
//! for a new document. Parsing and saving never generate it. Empty `imports` and
//! `schemas` are still written even when the source omitted those collections.
//! The derived JSON schema describes the reader model. Full IFCX conformance
//! requires additional checks.
//!
//! ## Quick start
//!
//! ```rust
//! use ifcx_core::parser;
//!
//! // Parse from JSON
//! let json = r#"{
//!     "header": {
//!         "id": "test",
//!         "ifcxVersion": "ifcx_alpha",
//!         "dataVersion": "1.0.0",
//!         "author": "test",
//!         "timestamp": "2025-01-01T00:00:00Z"
//!     },
//!     "imports": [],
//!     "schemas": {},
//!     "data": []
//! }"#;
//! let doc = parser::from_str(json).unwrap();
//! assert!(doc.data.is_empty());
//! assert_eq!(doc.header.as_ref().unwrap().author.as_deref(), Some("test"));
//! ```

pub mod compose;
pub mod document;
pub mod error;
pub mod parser;
pub mod query;
pub use ifcx_save as save;

// Re-export key types
pub use document::{IfcxDataEntry, IfcxDocument, IfcxHeader, IfcxImport};
pub use error::{IfcxError, Result};
