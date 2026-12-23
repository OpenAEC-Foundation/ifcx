use ifcx_api::{Error, Layer, Project, SaveError};
use ifcx_core::parser;
use serde_json::{json, Value};

const FILE: &str = r#"{"data":[{"path":"a","attributes":{"x":1}}]}"#;

fn session() -> Project {
    Project::from_layers([Layer::writable_json("plan", FILE).unwrap()]).unwrap()
}

fn set(project: &mut Project, x: i32) {
    let mut edit = project.begin_edit("plan").unwrap();
    edit.set_attribute("a", "x", x);
    project.apply(&edit.finish()).unwrap();
}

#[test]
fn conditional_publication_replaces_the_baseline_and_index_together() {
    let mut p = session();
    set(&mut p, 2);
    set(&mut p, 3);
    let mut remote = r#"{"data":[{"path":"a","attributes":{"x":1}},{"path":"b","attributes":{"note":"first","big":9007199254740993123,"fine":1.50}}]}"#.to_owned();
    let mut version = 4;
    let first = p.prepare_save("plan", &remote, version).unwrap();
    assert_eq!(first.target(), "plan");
    assert_eq!(first.layer().attribute("a", "x").unwrap(), 3);
    assert!(p.view().attribute("b", "note").is_none());
    let stale = p.begin_edit("plan").unwrap().finish();
    p.publish_save(first, |candidate, view| {
        assert_eq!(*candidate.version(), version);
        assert_eq!(view.attribute("b", "note").unwrap().value, "first");
        assert_eq!(view.entries().len(), 2);
        remote = candidate.text().to_owned();
        version += 1;
        Ok(())
    })
    .unwrap();
    assert!(matches!(p.apply(&stale), Err(Error::StaleBase(_))));
    assert_eq!(p.view().attribute("b", "note").unwrap().value, "first");

    // A second concurrent edit to the note must survive another save.
    remote = remote.replace("first", "second");
    version += 1;
    set(&mut p, 4);
    let second = p.prepare_save("plan", &remote, version).unwrap();
    p.publish_save(second, |candidate, _| {
        if *candidate.version() != version {
            return Err(Error::StorageChanged(candidate.target().into()));
        }
        remote = candidate.text().to_owned();
        Ok(())
    })
    .unwrap();
    assert_eq!(p.view().attribute("b", "note").unwrap().value, "second");
    assert_eq!(p.view().attribute("a", "x").unwrap().value, 4);
    assert!(remote.contains("9007199254740993123") && remote.contains("1.50"));
    assert_eq!(
        p.prepare_save("plan", &remote, version + 1).unwrap().text(),
        remote
    );
}

#[test]
fn stale_and_foreign_candidates_never_reach_the_writer() {
    let mut p = session();
    let first = p.prepare_save("plan", FILE, 1).unwrap();
    let foreign = session().prepare_save("plan", FILE, 1).unwrap();
    set(&mut p, 3);
    for candidate in [first, foreign] {
        assert!(matches!(
            p.publish_save(candidate, |_, _| panic!("stale write")),
            Err(Error::StaleBase(_))
        ));
    }
    let a = p.prepare_save("plan", FILE, 1).unwrap();
    let b = p.prepare_save("plan", FILE, 1).unwrap();
    p.publish_save(a, |_, _| Ok(())).unwrap();
    assert!(matches!(
        p.publish_save(b, |_, _| unreachable!()),
        Err(Error::StaleBase(_))
    ));
}

#[test]
fn rejected_publish_preserves_the_local_revision_and_pending_edits() {
    let mut p = session();
    set(&mut p, 5);
    let before = p.layer("plan").unwrap().revision();
    let current = FILE.replace(r#""x":1"#, r#""x":1,"other":2"#);
    let save = p.prepare_save("plan", &current, "etag-1").unwrap();
    let result = p.publish_save(save, |c, _| {
        assert_eq!(*c.version(), "etag-1");
        Err(Error::StorageChanged(c.target().into()))
    });
    assert!(matches!(result, Err(Error::StorageChanged(_))));
    assert_eq!(p.layer("plan").unwrap().revision(), before);
    assert_eq!(p.view().attribute("a", "x").unwrap().value, 5);
    assert!(p.view().attribute("a", "other").is_none());
    let retry = p.prepare_save("plan", FILE, "etag-2").unwrap();
    assert_eq!(retry.layer().attribute("a", "x").unwrap(), 5);
    assert!(retry.layer().attribute("a", "other").is_none());
}

#[test]
fn conflicts_and_invalid_sources_fail_before_publication() {
    let mut p = session();
    set(&mut p, 2);
    let other = FILE.replace(":1", ":3");
    assert!(matches!(p.prepare_save("plan", &other, ()),
        Err(Error::Merge(SaveError::Clash(paths))) if paths == ["a/x"]));
    assert!(p.prepare_save("plan", "invalid", ()).is_err());
    let graph = FILE.replace(r#""data""#, r#""imports":[{"uri":"new.ifcx"}],"data""#);
    assert!(matches!(
        p.prepare_save("plan", &graph, ()),
        Err(Error::ImportsChanged(_))
    ));
    assert_eq!(p.view().attribute("a", "x").unwrap().value, 2);
    let q = Project::from_layers([
        Layer::read_only("work", parser::from_str(FILE).unwrap()),
        Layer::writable("parsed", parser::from_str(FILE).unwrap()),
    ])
    .unwrap();
    assert!(matches!(
        q.prepare_save("parsed", FILE, ()),
        Err(Error::MissingSource(_))
    ));
    assert!(matches!(
        q.prepare_save("work", FILE, ()),
        Err(Error::ReadOnly(_))
    ));
    assert!(matches!(
        q.prepare_save("other", FILE, ()),
        Err(Error::UnknownLayer(_))
    ));
}

#[test]
fn withdrawal_is_local_and_distinct_from_an_explicit_null() {
    let source = "\u{feff}{ \"data\":[{\"path\":\"K1\",\"children\":{\"a\":null},\"attributes\":{\"width\":400}}] }\r\n";
    let mut p = Project::from_layers([
        Layer::read_only(
            "design",
            parser::from_str(r#"{"data":[{"path":"K1","attributes":{"width":450,"height":3}}]}"#)
                .unwrap(),
        ),
        Layer::writable_json("drawing", source).unwrap(),
    ])
    .unwrap();
    assert_eq!(
        p.prepare_save("drawing", source, ()).unwrap().text(),
        source
    );
    let mut e = p.begin_edit("drawing").unwrap();
    e.withdraw_attribute("K1", "width");
    e.set_attribute("K1", "label", Value::Null);
    p.apply(&e.finish()).unwrap();
    let candidate = p.prepare_save("drawing", source, ()).unwrap();
    p.publish_save(candidate, |c, view| {
        assert!(c.text().starts_with('\u{feff}'));
        assert!(!c.text().contains("width") && !c.text().contains("height"));
        assert!(!c.text().contains("schemas") && !c.text().contains("imports"));
        assert_eq!(c.layer().attribute("K1", "label"), Some(&json!(null)));
        assert_eq!(c.layer().document().data[0].children["a"], None);
        assert_eq!(view.attribute("K1", "width").unwrap().value, 450);
        Ok(())
    })
    .unwrap();
    assert_eq!(p.view().attribute("K1", "width").unwrap().source, "design");
}
