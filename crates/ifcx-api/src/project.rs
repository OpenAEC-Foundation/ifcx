//! Source documents and borrowed, composed views.

use crate::Error;
use ifcx_core::{compose, IfcxDataEntry, IfcxDocument, IfcxImport};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// One document with a caller-chosen stable source ID and access policy.
/// Its revision is local to this in-memory session.
#[derive(Debug)]
pub struct Layer {
    id: String,
    writable: bool,
    revision: Uuid,
    document: IfcxDocument,
    // Preserve all rows. Two contributions to a path may supply different keys.
    rows: HashMap<String, Vec<usize>>,
    pub(crate) source: Option<crate::storage::JsonSource>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) file: Option<std::path::PathBuf>,
}

impl Layer {
    /// Register a document for inspection only.
    pub fn read_only(id: impl Into<String>, document: IfcxDocument) -> Self {
        let mut rows = HashMap::<_, Vec<usize>>::new();
        for (i, entry) in document.data.iter().enumerate() {
            rows.entry(entry.path.clone()).or_default().push(i);
        }
        Self {
            id: id.into(),
            writable: false,
            revision: Uuid::new_v4(),
            document,
            rows,
            source: None,
            #[cfg(not(target_arch = "wasm32"))]
            file: None,
        }
    }

    /// Register an in-memory edit target. For lossless saves, use [Self::writable_json].
    pub fn writable(id: impl Into<String>, document: IfcxDocument) -> Self {
        Self {
            writable: true,
            ..Self::read_only(id, document)
        }
    }

    /// Stable source name used for lookups and targeting.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Whether this session permits edits in this source.
    pub fn is_writable(&self) -> bool {
        self.writable
    }

    /// Opaque optimistic concurrency token. Never written into the IFCX header.
    pub fn revision(&self) -> Uuid {
        self.revision
    }

    /// Original source including its metadata and any applied edits.
    pub fn document(&self) -> &IfcxDocument {
        &self.document
    }

    fn indices(&self, path: &str) -> &[usize] {
        self.rows.get(path).map(Vec::as_slice).unwrap_or_default()
    }

    /// Last local contribution to this key. An explicit JSON null is a value.
    pub fn attribute(&self, path: &str, key: &str) -> Option<&Value> {
        self.indices(path)
            .iter()
            .rev()
            .find_map(|&i| self.document.data[i].attributes.get(key))
    }

    pub(crate) fn check_target(&self, path: &str, key: &str) -> Result<(), Error> {
        if path.trim().is_empty() || key.trim().is_empty() {
            return Err(Error::EmptyAddress);
        }
        let mut matches = self
            .indices(path)
            .iter()
            .filter(|&&i| self.document.data[i].attributes.contains_key(key));
        if matches.nth(1).is_some() {
            return Err(Error::AmbiguousAttribute {
                path: path.into(),
                key: key.into(),
            });
        }
        Ok(())
    }

    // The entire set has passed preflight. Existing keys stay in their own rows.
    pub(crate) fn apply(&mut self, changes: &crate::ChangeSet) {
        for (path, key, change) in changes.iter() {
            let rows = self.rows.entry(path.into()).or_default();
            let index = rows
                .iter()
                .copied()
                .find(|&i| self.document.data[i].attributes.contains_key(key))
                .or_else(|| rows.last().copied())
                .unwrap_or_else(|| {
                    let i = self.document.data.len();
                    self.document.data.push(IfcxDataEntry::new(path));
                    rows.push(i);
                    i
                });
            let fields = &mut self.document.data[index].attributes;
            match change {
                crate::AttributeEdit::Set(value) => {
                    fields.insert(key.into(), value.clone());
                }
                crate::AttributeEdit::Withdraw => {
                    fields.remove(key);
                }
            }
        }
        if !changes.is_empty() {
            self.revision = Uuid::new_v4();
        }
    }
}

/// Ordered sources, weakest first. Each project owns its documents.
#[derive(Debug)]
pub struct Project {
    pub(crate) layers: Vec<Layer>,
}

impl Project {
    /// Start from an explicitly resolved list. Imports in the documents stay untouched.
    pub fn from_layers(layers: impl IntoIterator<Item = Layer>) -> Result<Self, Error> {
        let layers: Vec<_> = layers.into_iter().collect();
        if layers.is_empty() {
            return Err(Error::NoLayers);
        }
        let mut seen = HashSet::new();
        for layer in &layers {
            if layer.id.trim().is_empty() {
                return Err(Error::EmptyLayerId);
            }
            if !seen.insert(layer.id()) {
                return Err(Error::DuplicateLayer(layer.id.clone()));
            }
        }
        Ok(Self { layers })
    }

    /// Resolve a tree of imports in list order, imported sources before their parent.
    /// The caller provides all I/O, permissions and canonical IDs. Repeated IDs
    /// (including cycles) are rejected. Use `from_layers` for a pre-resolved graph.
    pub fn open(
        root: Layer,
        mut resolve: impl FnMut(&Layer, &IfcxImport) -> ifcx_core::Result<Layer>,
    ) -> Result<Self, Error> {
        let mut seen = HashSet::from([root.id.clone()]);
        let mut stack = vec![(root, 0)];
        let mut ordered = Vec::new();
        while let Some((parent, next)) = stack.last_mut() {
            if let Some(import) = parent.document.imports.get(*next) {
                let child = resolve(parent, import).map_err(|source| Error::Import {
                    parent: parent.id.clone(),
                    uri: import.uri.clone(),
                    source,
                })?;
                if child.id.trim().is_empty() {
                    return Err(Error::EmptyLayerId);
                }
                if !seen.insert(child.id.clone()) {
                    return Err(Error::DuplicateLayer(child.id));
                }
                *next += 1;
                stack.push((child, 0));
            } else {
                ordered.push(stack.pop().unwrap().0);
            }
        }
        Self::from_layers(ordered)
    }

    /// Inspect individual sources in composition order.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Inspect one source without composing anything into it.
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    /// Borrow the current state without copying all documents.
    pub fn view(&self) -> View<'_> {
        View {
            project: self,
            replacement: None,
        }
    }
}

/// A value and the source that supplied it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attribute<'a> {
    /// ID of the contributing layer.
    pub source: &'a str,
    /// The complete, unmodified attribute value.
    pub value: &'a Value,
}

/// Read access to a consistent project state, for application-side wrappers.
#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    pub(crate) project: &'a Project,
    pub(crate) replacement: Option<&'a Layer>,
}

impl<'a> View<'a> {
    fn layers(self) -> impl DoubleEndedIterator<Item = &'a Layer> {
        self.project.layers.iter().map(move |layer| {
            self.replacement
                .filter(|r| r.id() == layer.id())
                .unwrap_or(layer)
        })
    }

    /// Resolve one exact-path attribute without materializing the full composition.
    pub fn attribute(self, path: &str, key: &str) -> Option<Attribute<'a>> {
        self.layers().rev().find_map(|layer| {
            Some(Attribute {
                source: layer.id(),
                value: layer.attribute(path, key)?,
            })
        })
    }

    /// Materialize a snapshot using the core's exact-path composition rules.
    /// Save a source document, never this flattened list.
    pub fn entries(self) -> Vec<IfcxDataEntry> {
        let documents: Vec<_> = self.layers().map(Layer::document).collect();
        compose::compose(&documents)
    }
}
