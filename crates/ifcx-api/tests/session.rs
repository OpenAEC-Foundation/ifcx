use ifcx_api::{AttributeEdit, Error, Layer, Project};
use ifcx_core::{parser, IfcxDocument, IfcxError};
use serde_json::{json, Value};

fn doc(data: Value) -> IfcxDocument {
    serde_json::from_value(json!({"data":data})).unwrap()
}

fn column() -> Project {
    Project::from_layers([
        Layer::writable(
            "structure",
            doc(json!([{"path":"K1","attributes":{"width":400}}])),
        ),
        Layer::writable(
            "drawing",
            doc(json!([{"path":"K1","attributes":{"label":"A"}}])),
        ),
    ])
    .unwrap()
}

#[test]
fn label_edit_does_not_author_a_width_but_an_equal_override_survives() {
    let mut project = column();
    let mut edit = project.begin_edit("drawing").unwrap();
    assert!(edit.local_attribute("K1", "width").is_none());
    assert_eq!(
        project.view().attribute("K1", "width").unwrap().source,
        "structure"
    );
    edit.set_attribute("K1", "label", "B");
    let drawing = project.apply(&edit.finish()).unwrap();
    assert!(drawing.attribute("K1", "width").is_none());

    let mut edit = project.begin_edit("drawing").unwrap();
    edit.set_attribute("K1", "width", 400);
    let changes = edit.finish();
    assert_eq!(changes.len(), 1);
    project.apply(&changes).unwrap();
    let mut edit = project.begin_edit("structure").unwrap();
    edit.set_attribute("K1", "width", 450);
    project.apply(&edit.finish()).unwrap();
    let width = project.view().attribute("K1", "width").unwrap();
    assert_eq!(width.source, "drawing");
    assert_eq!(width.value, 400);

    let mut edit = project.begin_edit("drawing").unwrap();
    edit.withdraw_attribute("K1", "width");
    assert!(edit.local_attribute("K1", "width").is_none());
    let changes = edit.finish();
    assert_eq!(
        changes.iter().next(),
        Some(("K1", "width", &AttributeEdit::Withdraw))
    );
    project.apply(&changes).unwrap();
    let width = project.view().attribute("K1", "width").unwrap();
    assert_eq!(width.source, "structure");
    assert_eq!(width.value, 450);
}

#[test]
fn cancel_or_revert_is_a_no_op_and_null_is_a_value() {
    let mut project = column();
    let before = project.layer("drawing").unwrap().revision();
    {
        let mut edit = project.begin_edit("drawing").unwrap();
        edit.set_attribute("K1", "label", "cancelled");
        assert_eq!(edit.local_attribute("K1", "label").unwrap(), "cancelled");
        assert_eq!(project.view().attribute("K1", "label").unwrap().value, "A");
    }
    let mut edit = project.begin_edit("drawing").unwrap();
    edit.set_attribute("K1", "label", "B");
    edit.set_attribute("K1", "label", "A");
    edit.set_attribute("new", "a", true);
    edit.withdraw_attribute("new", "a");
    let changes = edit.finish();
    assert!(changes.is_empty());
    assert_eq!(project.apply(&changes).unwrap().revision(), before);
    let mut edit = project.begin_edit("drawing").unwrap();
    edit.set_attribute("new", "a", Value::Null);
    edit.set_attribute("new", "b", true);
    let layer = project.apply(&edit.finish()).unwrap();
    assert_eq!(layer.document().data.len(), 2);
    assert_eq!(
        project.view().attribute("new", "a").unwrap().value,
        &Value::Null
    );
}

#[test]
fn stale_and_foreign_batches_are_rejected_without_partial_writes() {
    let mut project = column();
    let mut edit = project.begin_edit("drawing").unwrap();
    edit.set_attribute("K1", "label", "old edit");
    edit.set_attribute("K2", "label", "new object");
    let pending = edit.finish();
    assert!(matches!(column().apply(&pending), Err(Error::StaleBase(_))));
    let mut edit = project.begin_edit("drawing").unwrap();
    edit.set_attribute("K1", "label", "other edit");
    project.apply(&edit.finish()).unwrap();
    assert!(matches!(project.apply(&pending), Err(Error::StaleBase(_))));
    assert_eq!(pending.len(), 2);
    assert_eq!(
        project.view().attribute("K1", "label").unwrap().value,
        "other edit"
    );
    assert!(project.view().attribute("K2", "label").is_none());
}

#[test]
fn independent_sources_can_advance_separately() {
    let mut project = column();
    let mut a = project.begin_edit("drawing").unwrap();
    let mut b = project.begin_edit("structure").unwrap();
    a.set_attribute("K1", "label", "B");
    b.set_attribute("K1", "width", 450);
    let (a, b) = (a.finish(), b.finish());
    project.apply(&a).unwrap();
    project.apply(&b).unwrap();
    assert_eq!(project.view().entries()[0].attributes["width"], 450);
    assert_eq!(project.view().entries()[0].attributes["label"], "B");
}

#[test]
fn repeated_paths_match_core_reads_and_ambiguous_edits_fail_as_a_batch() {
    let data = json!([
        {"path":"K1","attributes":{"width":350,"label":"A"}},
        {"path":"K1","attributes":{"width":400,"cost":5}}
    ]);
    let mut project = Project::from_layers([Layer::writable("source", doc(data))]).unwrap();
    let view = project.view();
    let entries = view.entries();
    assert_eq!(entries.len(), 1);
    for (key, value) in &entries[0].attributes {
        assert_eq!(view.attribute("K1", key).unwrap().value, value);
    }
    let mut edit = project.begin_edit("source").unwrap();
    edit.set_attribute("K1", "label", "B");
    edit.withdraw_attribute("K1", "width");
    assert!(matches!(
        project.apply(&edit.finish()),
        Err(Error::AmbiguousAttribute { .. })
    ));
    assert_eq!(project.view().attribute("K1", "label").unwrap().value, "A");
    let mut edit = project.begin_edit("source").unwrap();
    edit.set_attribute("K1", "label", "B");
    let rows = &project.apply(&edit.finish()).unwrap().document().data;
    assert_eq!(rows[0].attributes["label"], "B");
    assert!(!rows[1].attributes.contains_key("label"));
}

#[test]
fn source_round_trip_preserves_unknown_fields_headers_and_null_links() {
    let mut raw = json!({"header":{"author":"","future":false},"future":9,
        "imports":[{"uri":"schema","note":"v1"}],"schemas":{},
        "data":[{"path":"T","future":"x","children":{"a":null},"inherits":{"b":null},
                 "attributes":{"future":{"unknown":12},"label":"A"}}]});
    let mut p = Project::from_layers([Layer::writable(
        "only",
        parser::from_str(&raw.to_string()).unwrap(),
    )])
    .unwrap();
    let mut edit = p.begin_edit("only").unwrap();
    edit.set_attribute("T", "label", "B");
    let source = p.apply(&edit.finish()).unwrap();
    let saved = parser::to_string(source.document()).unwrap();
    let reopened = parser::from_str(&saved).unwrap();
    raw["data"][0]["attributes"]["label"] = json!("B");
    assert_eq!(serde_json::to_value(reopened).unwrap(), raw);
}

#[test]
fn imports_are_depth_first_weak_to_strong_with_explicit_access() {
    let source = |name: &str, imports: &[&str]| {
        let mut data = doc(json!([{"path":"a","attributes":{"k":name}}]));
        data.imports = imports
            .iter()
            .map(|uri| ifcx_core::IfcxImport {
                uri: uri.to_string(),
                additional: Default::default(),
            })
            .collect();
        Layer::read_only(name, data)
    };
    let p = Project::open(source("entry", &["a", "b"]), |parent, i| {
        match (parent.id(), i.uri.as_str()) {
            ("entry", "a") => Ok(source("a", &["child"])),
            ("entry", "b") => Ok(source("b", &[])),
            ("a", "child") => Ok(source("child", &[])),
            _ => panic!(),
        }
    })
    .unwrap();
    assert_eq!(
        p.layers().iter().map(Layer::id).collect::<Vec<_>>(),
        ["child", "a", "b", "entry"]
    );
    assert_eq!(p.view().attribute("a", "k").unwrap().source, "entry");
    assert!(matches!(p.begin_edit("a"), Err(Error::ReadOnly(_))));
    assert!(matches!(
        p.begin_edit("absent"),
        Err(Error::UnknownLayer(_))
    ));
    let cycle = Project::open(source("a", &["a"]), |_, _| Ok(source("a", &[])));
    assert!(matches!(cycle, Err(Error::DuplicateLayer(_))));
    let missing = Project::open(source("a", &["b"]), |_, _| {
        Err(IfcxError::Other("missing".into()))
    });
    assert!(matches!(missing,Err(Error::Import {parent,uri,..}) if parent=="a" && uri=="b"));
}

#[test]
fn invalid_sources_and_addresses_are_rejected() {
    assert!(matches!(Project::from_layers([]), Err(Error::NoLayers)));
    assert!(matches!(
        Project::from_layers([Layer::read_only("", doc(json!([])))]),
        Err(Error::EmptyLayerId)
    ));
    assert!(matches!(
        Project::from_layers([
            Layer::read_only("x", doc(json!([]))),
            Layer::writable("x", doc(json!([])))
        ]),
        Err(Error::DuplicateLayer(_))
    ));
    let mut p = column();
    let mut edit = p.begin_edit("drawing").unwrap();
    edit.set_attribute("K1", "label", "new");
    edit.set_attribute("Z", "", false);
    assert!(matches!(p.apply(&edit.finish()), Err(Error::EmptyAddress)));
    assert_eq!(p.view().attribute("K1", "label").unwrap().value, "A");
}
