//! JSON saves for one source. Only publication depends on the storage backend.

use crate::{Error, Layer, Project, View};
use ifcx_core::{parser, save, IfcxDocument, IfcxError};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug)]
pub(crate) struct JsonSource {
    opened: String,
    base: Value,
}

// Use the same projection on both sides. A default supplied by the parser
// (e.g. an empty schema map) must never look like an authored change.
fn project_json(doc: &IfcxDocument) -> ifcx_core::Result<Value> {
    serde_json::to_value(doc).map_err(IfcxError::from)
}

impl Layer {
    /// Open a writable source from its exact UTF-8 text, including any BOM.
    pub fn writable_json(
        id: impl Into<String>,
        text: impl Into<String>,
    ) -> ifcx_core::Result<Self> {
        let opened = text.into();
        let document = parser::from_str(opened.strip_prefix('\u{feff}').unwrap_or(&opened))?;
        let base = project_json(&document)?;
        let mut layer = Self::writable(id, document);
        layer.source = Some(JsonSource { opened, base });
        Ok(layer)
    }
}

/// A parsed, unpublished merge for one layer and one storage version.
/// Dropping it leaves the project and its pending changes intact.
#[derive(Debug)]
#[must_use]
pub struct PreparedSave<V> {
    candidate: Layer,
    revision: Uuid,
    version: V,
}

impl<V> PreparedSave<V> {
    /// ID of the only layer this save can replace.
    pub fn target(&self) -> &str {
        self.candidate.id()
    }

    /// The caller's storage token for the exact text supplied at preparation.
    pub fn version(&self) -> &V {
        &self.version
    }

    /// Merged source, with its index already rebuilt.
    pub fn layer(&self) -> &Layer {
        &self.candidate
    }

    /// Publish this exact text, including unfamiliar fields and untouched digits.
    pub fn text(&self) -> &str {
        &self
            .candidate
            .source
            .as_ref()
            .expect("prepared JSON source")
            .opened
    }
}

impl Project {
    /// Merge local edits onto the latest source text without publishing them.
    /// Read current and version together, e.g. a response body and its ETag.
    /// The local layer, never the composed view, supplies the application data.
    pub fn prepare_save<V>(
        &self,
        id: &str,
        current: &str,
        version: V,
    ) -> Result<PreparedSave<V>, Error> {
        let layer = self
            .layer(id)
            .ok_or_else(|| Error::UnknownLayer(id.into()))?;
        if !layer.is_writable() {
            return Err(Error::ReadOnly(id.into()));
        }
        let source = layer
            .source
            .as_ref()
            .ok_or_else(|| Error::MissingSource(id.into()))?;
        let ours = project_json(layer.document())?;
        let merged = save::save_onto(current, &source.opened, &source.base, &ours, &[])?;
        let candidate = Layer::writable_json(id, merged)?;
        // Changing the graph requires the caller's resolver and access policy.
        // Simply swapping the document would leave a stale composition.
        if !candidate.document().imports.iter().map(|i| &i.uri).eq(layer
            .document()
            .imports
            .iter()
            .map(|i| &i.uri))
        {
            return Err(Error::ImportsChanged(id.into()));
        }
        Ok(PreparedSave {
            candidate,
            revision: layer.revision(),
            version,
        })
    }

    /// Check the local revision, then let the caller validate and publish.
    ///
    /// The callback sees the candidate in place of its original layer. Other
    /// layers come from this session. Recheck external dependencies as needed.
    /// Write only if the storage version still matches. Return success only
    /// after publishing the exact candidate text. An error keeps local edits.
    ///
    /// The exclusive borrow covers both publication and refresh. No fallible
    /// parsing or indexing remains after the callback succeeds.
    pub fn publish_save<V>(
        &mut self,
        save: PreparedSave<V>,
        publish: impl FnOnce(&PreparedSave<V>, View<'_>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let index = self
            .layers
            .iter()
            .position(|l| l.id() == save.target())
            .ok_or_else(|| Error::UnknownLayer(save.target().into()))?;
        if self.layers[index].revision() != save.revision {
            return Err(Error::StaleBase(save.target().into()));
        }
        publish(
            &save,
            View {
                project: self,
                replacement: Some(save.layer()),
            },
        )?;
        let layer = &mut self.layers[index];
        #[cfg(not(target_arch = "wasm32"))]
        let file = layer.file.take();
        *layer = save.candidate;
        #[cfg(not(target_arch = "wasm32"))]
        {
            layer.file = file;
        }
        Ok(())
    }
}
