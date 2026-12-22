//! Editing one source at a time.

use crate::{Error, Layer, Project};
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;

/// An intentional edit of a whole attribute in one source.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeEdit {
    /// Author a local value, even if it equals a weaker contribution.
    Set(Value),
    /// Remove the local contribution, allowing a weaker one to show through.
    Withdraw,
}

/// One batch bound to the exact in-memory revision of a writable source.
/// A change set is reusable for inspection after a rejected apply.
#[derive(Debug)]
#[must_use]
pub struct ChangeSet {
    target: String,
    base: Uuid,
    edits: BTreeMap<(String, String), AttributeEdit>,
}

impl ChangeSet {
    /// Source ID selected at the start of the edit.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Session-local revision of that source at the start of the edit.
    pub fn base_revision(&self) -> Uuid {
        self.base
    }

    /// Number of distinct local attributes that would change.
    pub fn len(&self) -> usize {
        self.edits.len()
    }

    /// True if this batch leaves the source unchanged.
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty()
    }

    /// Inspect edits in deterministic path and attribute order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str, &AttributeEdit)> {
        self.edits
            .iter()
            .map(|((path, key), edit)| (path.as_str(), key.as_str(), edit))
    }
}

/// Pending edits to one layer. Drop the session to cancel everything.
#[derive(Debug)]
#[must_use]
pub struct EditSession<'a> {
    layer: &'a Layer,
    changes: ChangeSet,
}

impl EditSession<'_> {
    /// Selected source, before the pending edits.
    pub fn target(&self) -> &Layer {
        self.layer
    }

    /// Read only this layer, including earlier edits in the batch.
    /// Use this to update a field without copying values from other layers.
    pub fn local_attribute(&self, path: &str, key: &str) -> Option<&Value> {
        match self.changes.edits.get(&(path.into(), key.into())) {
            Some(AttributeEdit::Set(value)) => Some(value),
            Some(AttributeEdit::Withdraw) => None,
            None => self.layer.attribute(path, key),
        }
    }

    /// Replace the complete local attribute, creating a path if necessary.
    /// A JSON null remains an explicit value.
    pub fn set_attribute(&mut self, path: &str, key: &str, value: impl Into<Value>) {
        self.stage(path, key, AttributeEdit::Set(value.into()));
    }

    /// Retract a local value. This does not suppress lower contributions or
    /// delete the path, its children, or any of its other attributes.
    pub fn withdraw_attribute(&mut self, path: &str, key: &str) {
        self.stage(path, key, AttributeEdit::Withdraw);
    }

    fn stage(&mut self, path: &str, key: &str, edit: AttributeEdit) {
        let local = self.layer.attribute(path, key);
        let unchanged = match &edit {
            AttributeEdit::Set(value) => local == Some(value),
            AttributeEdit::Withdraw => local.is_none(),
        };
        let address = (path.into(), key.into());
        if unchanged {
            self.changes.edits.remove(&address);
        } else {
            self.changes.edits.insert(address, edit);
        }
    }

    /// Detach the edits without modifying the project.
    pub fn finish(self) -> ChangeSet {
        self.changes
    }
}

impl Project {
    /// Stage a batch against one writable source.
    pub fn begin_edit(&self, id: &str) -> Result<EditSession<'_>, Error> {
        let layer = self
            .layer(id)
            .ok_or_else(|| Error::UnknownLayer(id.into()))?;
        if !layer.is_writable() {
            return Err(Error::ReadOnly(id.into()));
        }
        Ok(EditSession {
            layer,
            changes: ChangeSet {
                target: id.into(),
                base: layer.revision(),
                edits: BTreeMap::new(),
            },
        })
    }

    /// Check every edit first, then apply the batch to one in-memory source.
    /// Returns the updated layer for inspection or serialization. There is no
    /// disk I/O, automatic rebase or validation of cross-layer dependencies.
    pub fn apply(&mut self, changes: &ChangeSet) -> Result<&Layer, Error> {
        let id = changes.target();
        let layer = self
            .layers
            .iter_mut()
            .find(|l| l.id() == id)
            .ok_or_else(|| Error::UnknownLayer(id.into()))?;
        if !layer.is_writable() {
            return Err(Error::ReadOnly(id.into()));
        }
        if layer.revision() != changes.base_revision() {
            return Err(Error::StaleBase(id.into()));
        }
        for (path, key, _) in changes.iter() {
            layer.check_target(path, key)?;
        }
        layer.apply(changes);
        Ok(layer)
    }
}
