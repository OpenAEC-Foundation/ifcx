//! Native storage for existing local IFCX sources.

use crate::{Error, Layer, Project, View};
use ifcx_core::IfcxError;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

impl Layer {
    /// Bind an explicit source ID to an existing local file.
    /// Useful with [Project::open] for custom import or access policies.
    pub fn writable_file(id: impl Into<String>, path: impl AsRef<Path>) -> ifcx_core::Result<Self> {
        let path = path.as_ref().canonicalize()?;
        let mut layer = Self::writable_json(id, fs::read_to_string(&path)?)?;
        layer.file = Some(path);
        Ok(layer)
    }
}

fn local_layer(root: &Path, path: &Path) -> ifcx_core::Result<Layer> {
    let relative = path.strip_prefix(root).map_err(|_| {
        IfcxError::Other(format!(
            "import outside the project directory: {}",
            path.display()
        ))
    })?;
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ifcx"))
        || !path.is_file()
    {
        return Err(IfcxError::Other(format!(
            "expected a local .ifcx file: {}",
            path.display()
        )));
    }
    let id = relative.with_extension("");
    let id = id
        .to_str()
        .ok_or_else(|| IfcxError::Other("non-UTF-8 layer name".into()))?;
    Layer::writable_file(id.replace(std::path::MAIN_SEPARATOR, "/"), path)
}

impl Project {
    /// Open an existing local IFCX file and its relative IFCX imports.
    ///
    /// Paths must stay inside the entry directory. Each source is an edit
    /// target named by its relative path without the extension, using '/'.
    /// Use [Project::open] for remote imports or per-layer access policies.
    pub fn open_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        let entry = path.as_ref().canonicalize()?;
        let root = entry
            .parent()
            .ok_or_else(|| io::Error::other("missing project directory"))?;
        Self::open(local_layer(root, &entry)?, |parent, import| {
            let uri = &import.uri;
            if uri.contains([':', '\\', '?', '#']) || uri.starts_with('/') {
                return Err(IfcxError::Other(format!(
                    "expected a relative local import: {uri}"
                )));
            }
            let directory = parent
                .file
                .as_deref()
                .and_then(Path::parent)
                .ok_or_else(|| IfcxError::Other("missing source directory".into()))?;
            let relative: PathBuf = uri.split('/').collect();
            local_layer(root, &directory.join(relative).canonicalize()?)
        })
    }

    /// Merge and save exactly one local file. Other layers stay untouched.
    pub fn save(&mut self, id: &str) -> Result<(), Error> {
        self.save_with(id, |_| Ok(()))
    }

    /// Check the proposed view before committing a local file.
    /// Other layers are the session's versions. The validator can consult
    /// newer external inputs and return [Error::Validation] to stop the write.
    pub fn save_with(
        &mut self,
        id: &str,
        validate: impl FnOnce(View<'_>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let layer = self
            .layer(id)
            .ok_or_else(|| Error::UnknownLayer(id.into()))?;
        if !layer.is_writable() {
            return Err(Error::ReadOnly(id.into()));
        }
        let path = layer
            .file
            .clone()
            .ok_or_else(|| Error::MissingFile(id.into()))?;
        let current = fs::read_to_string(&path)?;
        let save = self.prepare_save(id, &current, current.as_str())?;
        self.publish_save(save, |candidate, view| {
            validate(view)?;
            replace(id, &path, candidate.version(), candidate.text())
        })
    }
}

// Use a stable sibling lock. Locking the target itself would leave concurrent
// writers locking different files once the first writer replaces the target.
fn replace(id: &str, path: &Path, expected: &str, text: &str) -> Result<(), Error> {
    let check = || {
        if path.canonicalize()? != path || fs::read(path)? != expected.as_bytes() {
            return Err(Error::StorageChanged(id.into()));
        }
        Ok(())
    };
    if text == expected {
        return check();
    }
    let mut lock_name = path.as_os_str().to_owned();
    lock_name.push(".lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_name)?;
    lock.try_lock().map_err(io::Error::from)?;
    let permissions = fs::metadata(path)?.permissions();
    if permissions.readonly() {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "read-only IFCX file").into());
    }
    let mut tmp = NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| io::Error::other("missing source directory"))?,
    )?;
    tmp.write_all(text.as_bytes())?;
    tmp.as_file().set_permissions(permissions)?;
    tmp.as_file().sync_all()?;
    check()?;
    tmp.persist(path).map_err(|err| err.error)?;
    Ok(())
}
