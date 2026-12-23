#![cfg(not(target_arch = "wasm32"))]

use ifcx_api::{Error, Layer, Project, SaveError};
use serde_json::{json, Value};
use std::fs;
use tempfile::{tempdir, TempDir};

const PLAN: &str = include_str!("../../../examples/project-edit/planning.ifcx");
const WORK: &str = include_str!("../../../examples/project-edit/work.ifcx");
const REFS: &str = "openaec::work::reference";
const TASK: &str = "taak-heien-1";

fn package() -> TempDir {
    let dir = tempdir().unwrap();
    for (name, text) in [
        (
            "project",
            include_str!("../../../examples/project-edit/project.ifcx"),
        ),
        ("work", WORK),
        ("planning", PLAN),
        (
            "costs",
            include_str!("../../../examples/project-edit/costs.ifcx"),
        ),
    ] {
        fs::write(dir.path().join(format!("{name}.ifcx")), text).unwrap();
    }
    dir
}

fn move_pile(p: &mut Project, pile: &str) {
    let mut edit = p.begin_edit("planning").unwrap();
    for (task, first) in [(TASK, true), ("taak-heien-2", false)] {
        let mut refs = edit.local_attribute(task, REFS).unwrap().clone();
        let piles = refs[0]["elements"].as_array_mut().unwrap();
        if first {
            piles.retain(|el| el != pile);
        } else {
            piles.insert(0, json!(pile));
        }
        edit.set_attribute(task, REFS, refs);
    }
    p.apply(&edit.finish()).unwrap();
}

#[test]
fn two_sessions_keep_a_note_and_its_digits_through_two_saves() {
    let dir = package();
    let entry = dir.path().join("project.ifcx");
    let file = dir.path().join("planning.ifcx");
    let mut p = Project::open_file(&entry).unwrap();
    assert_eq!(
        p.layers().iter().map(Layer::id).collect::<Vec<_>>(),
        ["work", "planning", "costs", "project"]
    );
    p.save("planning").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), PLAN);
    move_pile(&mut p, "paal-03");
    let mut colleague = Project::open_file(&entry).unwrap();
    let mut note = colleague.begin_edit("planning").unwrap();
    note.set_attribute(TASK, "note", "Kraan A");
    colleague.apply(&note.finish()).unwrap();
    colleague.save("planning").unwrap();
    let theirs = fs::read_to_string(&file).unwrap().replacen(
        r#""Kraan A""#,
        r#""Kraan A","big":9007199254740993123,"fine":1.50"#,
        1,
    );
    fs::write(&file, theirs).unwrap();
    p.save_with("planning", |view| {
        assert_eq!(view.attribute(TASK, "note").unwrap().value, "Kraan A");
        assert_eq!(
            view.attribute(TASK, REFS).unwrap().value[0]["elements"],
            json!(["paal-01", "paal-02"])
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(p.view().attribute(TASK, "note").unwrap().value, "Kraan A");
    let mut edit = p.begin_edit("planning").unwrap();
    edit.set_attribute(TASK, "status", "ready");
    p.apply(&edit.finish()).unwrap();
    p.save("planning").unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert!(saved.contains("9007199254740993123") && saved.contains("1.50"));
    let reopened = Project::open_file(&entry).unwrap();
    let view = reopened.view();
    assert_eq!(view.attribute(TASK, "note").unwrap().value, "Kraan A");
    assert_eq!(view.attribute(TASK, "status").unwrap().value, "ready");
    assert_eq!(
        view.attribute("taak-heien-2", REFS).unwrap().value[0]["elements"][0],
        "paal-03"
    );
    assert_eq!(
        view.attribute("post-heien", "openaec::cost::estimateItem")
            .unwrap()
            .value["total"],
        1500
    );
    assert_eq!(
        view.attribute("werk-heien", "openaec::work").unwrap().value["elements"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    for name in ["project.ifcx", "work.ifcx", "costs.ifcx"] {
        let original = fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/project-edit")
                .join(name),
        )
        .unwrap();
        assert_eq!(fs::read(dir.path().join(name)).unwrap(), original);
    }
}

#[test]
fn overlapping_assignments_do_not_replace_the_file_or_the_local_plan() {
    let dir = package();
    let file = dir.path().join("planning.ifcx");
    let mut a = Project::open_file(&file).unwrap();
    let mut b = Project::open_file(&file).unwrap();
    move_pile(&mut a, "paal-03");
    move_pile(&mut b, "paal-02");
    b.save("planning").unwrap();
    let before = fs::read(&file).unwrap();
    assert!(
        matches!(a.save("planning"),Err(Error::Merge(SaveError::Clash(paths))) if paths.contains(&format!("{TASK}/{REFS}")))
    );
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(
        a.view().attribute(TASK, REFS).unwrap().value[0]["elements"],
        json!(["paal-01", "paal-02"])
    );
}

#[test]
fn validator_can_check_the_latest_work_before_writing() {
    let dir = package();
    let mut p = Project::open_file(dir.path().join("project.ifcx")).unwrap();
    move_pile(&mut p, "paal-03");
    let path = dir.path().join("work.ifcx");
    let mut updated: Value = serde_json::from_str(WORK).unwrap();
    let work = updated["data"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["path"] == "werk-heien")
        .unwrap();
    work["attributes"]["openaec::work"]["elements"]
        .as_array_mut()
        .unwrap()
        .retain(|el| el != "paal-03");
    fs::write(&path, updated.to_string()).unwrap();
    let result = p.save_with("planning", |proposed| {
        let latest = Project::open_file(&path)?;
        let assignments = proposed.attribute("taak-heien-2", REFS).unwrap().value;
        let work = latest
            .view()
            .attribute("werk-heien", "openaec::work")
            .unwrap()
            .value;
        for pile in assignments[0]["elements"].as_array().unwrap() {
            if !work["elements"].as_array().unwrap().contains(pile) {
                return Err(Error::Validation(pile.to_string()));
            }
        }
        Ok(())
    });
    assert!(matches!(result,Err(Error::Validation(msg)) if msg.contains("paal-03")));
    assert_eq!(
        fs::read_to_string(dir.path().join("planning.ifcx")).unwrap(),
        PLAN
    );
}

#[test]
fn later_write_and_lock_contention_leave_edits_retryable() {
    let dir = package();
    let file = dir.path().join("planning.ifcx");
    let mut p = Project::open_file(&file).unwrap();
    move_pile(&mut p, "paal-03");
    let version = p.layer("planning").unwrap().revision();
    let newer = PLAN.replacen(r#""data":"#, r#""note":"Kraan B","data":"#, 1);
    let result = p.save_with("planning", |_| {
        fs::write(&file, &newer)?;
        Ok(())
    });
    assert!(matches!(result, Err(Error::StorageChanged(_))));
    assert_eq!(fs::read_to_string(&file).unwrap(), newer);
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.path().join("planning.ifcx.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    assert!(matches!(p.save("planning"), Err(Error::Io(_))));
    assert_eq!(p.layer("planning").unwrap().revision(), version);
    assert_eq!(fs::read_to_string(&file).unwrap(), newer);
    drop(lock);
    p.save("planning").unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert!(saved.contains("Kraan B"));
    assert_eq!(
        serde_json::from_str::<Value>(&saved).unwrap()["data"][1]["attributes"][REFS][0]
            ["elements"][0],
        "paal-03"
    );
}

#[test]
fn nested_imports_are_relative_to_the_importer_and_stay_under_the_entry() {
    let dir = package();
    let nested = dir.path().join("parts");
    fs::create_dir(&nested).unwrap();
    let entry = dir.path().join("project.ifcx");
    let import = |uri: &str| json!({"data":[],"imports":[{"uri":uri}]}).to_string();
    fs::write(&entry, import("parts/sub.ifcx")).unwrap();
    let sub = nested.join("sub.ifcx");
    fs::write(&sub, import("plan.ifcx")).unwrap();
    fs::write(nested.join("plan.ifcx"), PLAN).unwrap();
    let p = Project::open_file(&entry).unwrap();
    assert!(p.layer("parts/plan").is_some());
    for uri in [
        "../work.ifcx",
        "https://example.org/a.ifcx",
        "/absolute.ifcx",
    ] {
        fs::write(&sub, import(uri)).unwrap();
        assert!(matches!(
            Project::open_file(&sub),
            Err(Error::Import { .. })
        ));
    }
}
