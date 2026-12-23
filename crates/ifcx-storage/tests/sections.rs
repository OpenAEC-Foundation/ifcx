use ifcx_core::{compose::compose, parser};
use ifcx_storage::{open, Error};
use serde_json::{json, Value};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

fn fixture(change: impl FnOnce(&mut Value, &mut Value)) -> Vec<u8> {
    let mut index: Value =
        serde_json::from_str(include_str!("../../../examples/sections/index.json")).unwrap();
    let mut directory: Value = serde_json::from_str(include_str!(
        "../../../examples/sections/openaec-layers.json"
    ))
    .unwrap();
    change(&mut index, &mut directory);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("index.json", index.to_string()),
        ("openaec-layers.json", directory.to_string()),
        (
            "tables/note.ndjson",
            include_str!("../../../examples/sections/tables/note.ndjson").into(),
        ),
    ] {
        writer
            .start_file(name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(data.as_bytes()).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn ordered_layers_roundtrip_through_core() {
    let p = open(&fixture(|_, _| {})).unwrap();
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../../../conformance/sections.json")).unwrap();
    assert_eq!(p.layers.len(), 2);
    assert_eq!(
        p.layers[0]
            .sections
            .iter()
            .map(|s| (s.index, s.start, s.count))
            .collect::<Vec<_>>(),
        [(2, 0, 1), (1, 1, 1)]
    );
    assert_eq!(p.layers[1].sections[0].index, 0);
    let mut docs = vec![];
    for (source, want) in p.layers.iter().zip(expected) {
        assert_eq!(
            serde_json::from_str::<Value>(&source.document).unwrap(),
            want
        );
        let doc = parser::from_str(&source.document).unwrap();
        let reopened = parser::from_str(&parser::to_string(&doc).unwrap()).unwrap();
        assert_eq!(
            doc.header.as_ref().unwrap().author,
            reopened.header.as_ref().unwrap().author
        );
        assert_eq!(serde_json::to_value(&reopened.data).unwrap(), want["data"]);
        docs.push(reopened);
    }
    let flat = compose(&[&docs[0], &docs[1]]);
    assert_eq!(
        serde_json::to_value(flat).unwrap()[0]["attributes"]["vendor::note"],
        "Override"
    );
}

#[test]
fn refuses_missing_or_ambiguous_mappings() {
    for indices in [json!([2]), json!([2, 2]), json!([2, 0]), json!([2, 99])] {
        let bytes = fixture(|_, d| d["layerStack"][0]["sectionIndices"] = indices);
        assert!(matches!(open(&bytes), Err(Error::Invalid(_))));
    }
    let bytes = fixture(|_, d| d["entrypoint"] = json!("urn:no-such-layer"));
    assert!(matches!(open(&bytes), Err(Error::Invalid(_))));
}

#[test]
fn checks_table_addresses_and_reconstructed_bytes() {
    let bytes = fixture(|i, _| {
        i["sections"][0]["nodes"][0]["attributes"][0]["value"]["componentIndex"] = json!(2)
    });
    assert!(matches!(
        open(&bytes),
        Err(Error::Invalid("table reference"))
    ));
    let bytes = fixture(|i, _| {
        i["sections"][0]["nodes"][0]["attributes"][0]["value"]["componentIndex"] = json!(0)
    });
    assert!(matches!(open(&bytes), Err(Error::Checksum(_))));
    let bytes = fixture(|i, _| i["attributeTables"][0]["type"] = json!("CBOR"));
    assert!(matches!(open(&bytes), Err(Error::Invalid(_))));
    assert!(open(b"PK\x03\x04").is_err());
}
