//! Read-only adapter for the experimental OpenAEC section package.
//! Reconstruct ordered alpha JSON sources before composition. Never extract
//! ZIP paths to disk, fetch imports, or infer layer order from section order.
#![forbid(unsafe_code)]

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{value::RawValue, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use zip::ZipArchive;

const MIB: usize = 1024 * 1024;
const MAX_OUTPUT: usize = 96 * MIB;
type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid section package: {0}")]
    Invalid(&'static str),
    #[error("Section package exceeds read limits")]
    Limit,
    #[error("Source checksum mismatch: {0}")]
    Checksum(String),
}
use Error::{Invalid, Limit};
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub struct Package {
    pub entrypoint: String,
    /// Embedded schema documents, outside the priority stack.
    pub schemas: Vec<Source>,
    /// Low to high priority, with one JSON document per independently owned layer.
    pub layers: Vec<Source>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub path: String,
    pub sections: Vec<Section>,
    #[serde(skip)]
    pub document: String,
}

#[derive(Debug, Serialize)]
pub struct Section {
    pub index: usize,
    /// Zero-based position in this layer's data array.
    pub start: usize,
    pub count: usize,
    pub header: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Directory {
    experiment: String,
    entrypoint: String,
    schema_sources: Vec<Schema>,
    layer_stack: Vec<Layer>,
}
#[derive(Deserialize)]
struct Schema {
    uri: String,
    path: String,
    sha256: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Layer {
    layer_id: String,
    source_path: String,
    source_header: Value,
    source_sha256: String,
    section_indices: Vec<usize>,
    imports: Vec<Value>,
    key_order: Vec<String>,
    json_style: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index<'a> {
    header: Value,
    imports: Vec<Value>,
    attribute_tables: Vec<Table>,
    #[serde(borrow)]
    sections: Vec<DataSection<'a>>,
}
#[derive(Deserialize)]
struct Table {
    filename: String,
    #[serde(rename = "type")]
    encoding: String,
}
#[derive(Deserialize)]
struct DataSection<'a> {
    header: Value,
    #[serde(borrow)]
    nodes: Vec<&'a RawValue>,
}
#[derive(Deserialize)]
struct Opinion<'a> {
    name: String,
    opinion: String,
    #[serde(borrow)]
    value: Option<&'a RawValue>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Address {
    #[serde(rename = "typeID")]
    type_id: String,
    component_index: usize,
}

fn valid_name(name: &str) -> bool {
    name.len() <= 256
        && !name.contains(['\\', ':', '\0'])
        && name.split('/').all(|s| !matches!(s, "" | "." | ".."))
}

fn archive(input: &[u8]) -> Result<Archive<'_>> {
    if input.len() > 32 * MIB {
        return Err(Limit);
    }
    let mut z = ZipArchive::new(Cursor::new(input))?;
    if z.len() > 256 || z.decompressed_size().is_none_or(|n| n > 128 * MIB as u128) {
        return Err(Limit);
    }
    if z.has_overlapping_entries()? {
        return Err(Invalid("overlapping ZIP entries"));
    }
    for i in 0..z.len() {
        let f = z.by_index_raw(i)?;
        let name = std::str::from_utf8(f.name_raw()).map_err(|_| Invalid("ZIP path"))?;
        if !valid_name(name) || !f.is_file() || f.encrypted() || f.is_symlink() {
            return Err(Invalid("ZIP member"));
        }
    }
    Ok(z)
}

fn read(z: &mut Archive<'_>, name: &str, max: usize) -> Result<String> {
    let f = z.by_name(name)?;
    let len = f.size();
    if len > max as u64 {
        return Err(Limit);
    }
    let mut buf = String::new();
    f.take(len + 1).read_to_string(&mut buf)?;
    if buf.len() as u64 != len {
        return Err(Invalid("member size"));
    }
    Ok(buf)
}

fn verify(text: &str, digest: &str, name: &str) -> Result<()> {
    if format!("{:x}", Sha256::digest(text.as_bytes())) != digest {
        return Err(Error::Checksum(name.to_owned()));
    }
    Ok(())
}

type Tables<'a> = HashMap<&'a str, Vec<&'a str>>;

// Borrow rows rather than materialising every vertex of a mesh as a Value.
// A table row may be reused many times, so bound reconstructed bytes too.
fn node(raw: &RawValue, tables: &Tables<'_>, remaining: &mut usize) -> Result<String> {
    let fields: IndexMap<String, &RawValue> = serde_json::from_str(raw.get())?;
    if !fields.get("path").is_some_and(|v| {
        serde_json::from_str::<String>(v.get()).is_ok_and(|s| !s.trim().is_empty())
    }) {
        return Err(Invalid("node path"));
    }
    let mut output = IndexMap::new();
    for (field, raw) in fields {
        let encoded = match field.as_str() {
            "path" => raw.to_owned(),
            "attributes" | "children" | "inherits" => {
                let entries: Vec<Opinion> = serde_json::from_str(raw.get())?;
                let mut values: IndexMap<String, Option<&RawValue>> = IndexMap::new();
                let mut names = HashSet::new();
                for op in entries {
                    if op.name.is_empty() || !names.insert(op.name.clone()) {
                        return Err(Invalid("duplicate or empty opinion name"));
                    }
                    let v = match (op.opinion.as_str(), op.value) {
                        ("DELETE", None) => None,
                        ("PASS_THROUGH", None) => continue,
                        ("VALUE", Some(v)) if field == "attributes" => {
                            let addr: Address = serde_json::from_str(v.get())?;
                            let row = tables
                                .get(addr.type_id.as_str())
                                .and_then(|rows| rows.get(addr.component_index))
                                .ok_or(Invalid("table reference"))?;
                            *remaining = remaining.checked_sub(row.len()).ok_or(Limit)?;
                            Some(serde_json::from_str::<&RawValue>(row)?)
                        }
                        ("VALUE", Some(v)) => {
                            if serde_json::from_str::<String>(v.get())?.trim().is_empty() {
                                return Err(Invalid("relationship path"));
                            }
                            Some(v)
                        }
                        _ => return Err(Invalid("opinion")),
                    };
                    values.insert(op.name, v);
                }
                serde_json::value::to_raw_value(&values)?
            }
            _ => return Err(Invalid("unsupported node field")),
        };
        output.insert(field, encoded);
    }
    Ok(serde_json::to_string(&output)?)
}

fn restore(
    layer: Layer,
    index: &Index<'_>,
    tables: &Tables<'_>,
    used: &mut HashSet<usize>,
    remaining: &mut usize,
) -> Result<Source> {
    let id = layer.layer_id;
    if id.trim().is_empty()
        || layer.source_header["id"] != id
        || !valid_name(&layer.source_path)
        || layer.section_indices.is_empty()
        || layer.imports.len() > 1000
        || layer.imports.iter().any(|i| !index.imports.contains(i))
    {
        return Err(Invalid("layer metadata"));
    }
    let mut data = String::from("[");
    let mut sections = vec![];
    let mut start = 0;
    for sid in layer.section_indices {
        let section = index.sections.get(sid).ok_or(Invalid("section index"))?;
        if !used.insert(sid) || section.header["id"] != id {
            return Err(Invalid("section membership"));
        }
        let count = section.nodes.len();
        sections.push(Section {
            index: sid,
            start,
            count,
            header: section.header.clone(),
        });
        start += count;
        for n in &section.nodes {
            if data.len() > 1 {
                data.push(',')
            }
            data.push_str(&node(n, tables, remaining)?);
            if data.len() > MAX_OUTPUT {
                return Err(Limit);
            }
        }
    }
    data.push(']');
    let mut doc = IndexMap::new();
    for key in layer.key_order {
        if doc.contains_key(&key) {
            return Err(Invalid("document keys"));
        }
        let field = match key.as_str() {
            "header" => serde_json::value::to_raw_value(&layer.source_header)?,
            "data" => RawValue::from_string(std::mem::take(&mut data))?,
            "imports" => serde_json::value::to_raw_value(&layer.imports)?,
            "schemas" => RawValue::from_string("{}".into())?,
            _ => return Err(Invalid("document keys")),
        };
        doc.insert(key, field);
    }
    if doc.len() != 4 {
        return Err(Invalid("document keys"));
    }
    let mut document = serde_json::to_string(&doc)?;
    if layer.json_style == "indent2" {
        if document.len() > 8 * MIB {
            return Err(Limit);
        }
        document = serde_json::to_string_pretty(&serde_json::from_str::<Value>(&document)?)?;
    } else if layer.json_style != "compact" {
        return Err(Invalid("JSON style"));
    }
    verify(&document, &layer.source_sha256, &layer.source_path)?;
    Ok(Source {
        id,
        path: layer.source_path,
        sections,
        document,
    })
}

/// Read the OpenAEC experimental v0.1 profile. A draft index alone does
/// not identify editable layers. Reject it instead of guessing membership.
pub fn open(input: &[u8]) -> Result<Package> {
    let mut z = archive(input)?;
    let directory: Directory = serde_json::from_str(&read(&mut z, "openaec-layers.json", MIB)?)?;
    if !matches!(
        directory.experiment.as_str(),
        "OpenAEC sections 0.1" | "Beatrix sections 0.1"
    ) || directory.layer_stack.is_empty()
    {
        return Err(Invalid("unknown package profile"));
    }
    let raw = read(&mut z, "index.json", 24 * MIB)?;
    let index: Index = serde_json::from_str(&raw)?;
    if index.header["ifcxVersion"] != "post-alpha" {
        return Err(Invalid("index version"));
    }
    if index.sections.len() > 1024
        || index.sections.iter().map(|s| s.nodes.len()).sum::<usize>() > 100_000
        || directory.layer_stack.len() > 128
        || index.imports.len() > 1000
    {
        return Err(Limit);
    }
    // Reject incomplete ownership before decoding tables or checking hashes.
    if directory
        .layer_stack
        .iter()
        .map(|l| l.section_indices.len())
        .sum::<usize>()
        != index.sections.len()
    {
        return Err(Invalid("incomplete section mapping"));
    }
    let mut ids = HashSet::new();
    let mut paths = HashSet::new();
    let mut schemas = Vec::new();
    let mut output_budget = MAX_OUTPUT;
    for schema in directory.schema_sources {
        if !paths.insert(schema.path.clone()) || schema.uri.trim().is_empty() {
            return Err(Invalid("schema source"));
        }
        let document = read(&mut z, &schema.path, 8 * MIB)?;
        output_budget = output_budget.checked_sub(document.len()).ok_or(Limit)?;
        verify(&document, &schema.sha256, &schema.path)?;
        let val: Value = serde_json::from_str(&document)?;
        if val["header"]["id"] != schema.uri
            || !ids.insert(schema.uri.clone())
            || !val["schemas"].is_object()
            || val
                .get("data")
                .is_some_and(|data| !data.as_array().is_some_and(Vec::is_empty))
        {
            return Err(Invalid("schema source"));
        }
        schemas.push(Source {
            id: schema.uri,
            path: schema.path,
            sections: vec![],
            document,
        });
    }
    let mut buffers = HashMap::new();
    for t in &index.attribute_tables {
        let k = t
            .filename
            .strip_suffix(".ndjson")
            .ok_or(Invalid("table filename"))?;
        if t.encoding != "NDJSON" || buffers.contains_key(k) {
            return Err(Invalid("unknown or duplicate table"));
        }
        buffers.insert(k, read(&mut z, &t.filename, 64 * MIB)?);
    }
    let mut tables = Tables::new();
    let mut rows = 0;
    for (&k, buf) in &buffers {
        let mut lines = Vec::new();
        for row in buf.lines() {
            rows += 1;
            if rows > 400_000 {
                return Err(Limit);
            }
            lines.push(row);
        }
        tables.insert(k, lines);
    }
    let mut remaining = MAX_OUTPUT;
    let mut used = HashSet::new();
    let mut layers = Vec::new();
    for layer in directory.layer_stack {
        if !ids.insert(layer.layer_id.clone()) || !paths.insert(layer.source_path.clone()) {
            return Err(Invalid("duplicate layer ID or path"));
        }
        let source = restore(layer, &index, &tables, &mut used, &mut remaining)?;
        output_budget = output_budget
            .checked_sub(source.document.len())
            .ok_or(Limit)?;
        layers.push(source);
    }
    if used.len() != index.sections.len() || !layers.iter().any(|l| l.id == directory.entrypoint) {
        return Err(Invalid("unmapped section or unknown entry point"));
    }
    Ok(Package {
        entrypoint: directory.entrypoint,
        schemas,
        layers,
    })
}
