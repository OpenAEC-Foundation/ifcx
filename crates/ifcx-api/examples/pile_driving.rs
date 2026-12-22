//! A planning application can keep its own typed facade over the generic API.
//! Run with `cargo run -p ifcx-api --example pile_driving`.

use ifcx_api::{EditSession, Layer, Project, View};
use ifcx_core::{parser, IfcxError};
use serde_json::json;

const ACTIVITY: &str = "openaec::planning::activity";
const WORK_REF: &str = "openaec::work::reference";

/// An application handle. The current task data lives in the project.
struct Task<'a> {
    path: &'a str,
}

impl Task<'_> {
    fn name<'a>(&self, view: View<'a>) -> Option<&'a str> {
        view.attribute(self.path, ACTIVITY)?
            .value
            .get("name")?
            .as_str()
    }

    fn schedule(
        &self,
        edit: &mut EditSession<'_>,
        work: &str,
        piles: &[&str],
        name: &str,
    ) -> Result<(), &'static str> {
        // Read both complete local values. Other fields, including fields that
        // this version of the application cannot interpret, travel with them.
        let mut activity = edit
            .local_attribute(self.path, ACTIVITY)
            .cloned()
            .ok_or("missing local activity")?;
        let mut links = edit
            .local_attribute(self.path, WORK_REF)
            .cloned()
            .ok_or("missing local work references")?;
        let mut matching = links
            .as_array_mut()
            .ok_or("expected an array")?
            .iter_mut()
            .filter(|link| link["work"] == work);
        let link = matching.next().ok_or("work not linked")?;
        if matching.next().is_some() {
            return Err("ambiguous work assignment");
        }
        link["elements"] = json!(piles);
        *activity.get_mut("name").ok_or("missing name")? = name.into();
        edit.set_attribute(self.path, ACTIVITY, activity);
        edit.set_attribute(self.path, WORK_REF, links);
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let entry = include_str!("../../../examples/project-edit/project.ifcx");
    let mut project = Project::open(
        Layer::read_only("project", parser::from_str(entry)?),
        |_, import| {
            let layer = match import.uri.as_str() {
                "planning.ifcx" => Layer::writable(
                    "planning",
                    parser::from_str(include_str!("../../../examples/project-edit/planning.ifcx"))?,
                ),
                "work.ifcx" => Layer::read_only(
                    "work",
                    parser::from_str(include_str!("../../../examples/project-edit/work.ifcx"))?,
                ),
                "costs.ifcx" => Layer::read_only(
                    "costs",
                    parser::from_str(include_str!("../../../examples/project-edit/costs.ifcx"))?,
                ),
                uri => return Err(IfcxError::Other(format!("unknown import {uri}"))),
            };
            Ok(layer)
        },
    )?;
    let monday = Task {
        path: "taak-heien-1",
    };
    let tuesday = Task {
        path: "taak-heien-2",
    };
    let mut edit = project.begin_edit("planning")?;
    monday.schedule(
        &mut edit,
        "werk-heien",
        &["paal-01", "paal-02"],
        "Heien P01 t/m P02",
    )?;
    tuesday.schedule(
        &mut edit,
        "werk-heien",
        &["paal-03", "paal-04", "paal-05", "paal-06"],
        "Heien P03 t/m P06",
    )?;

    let changes = edit.finish();
    assert_eq!(changes.len(), 4);
    assert_eq!(monday.name(project.view()), Some("Heien P01 t/m P03"));
    let target = project.apply(&changes)?;
    let saved = parser::to_string(target.document())?;
    let reopened = parser::from_str(&saved)?;
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../../conformance/project-edit.json"))?;
    assert_eq!(serde_json::to_value(reopened.data)?, expected);

    let view = project.view();
    for task in [monday, tuesday] {
        println!("{}", task.name(view).ok_or("missing task")?);
    }
    let item = view
        .attribute("post-heien", "openaec::cost::estimateItem")
        .ok_or("missing item")?;
    assert_eq!(item.source, "costs");
    assert_eq!(item.value["total"], 1500);
    println!(
        "{} edits to {}. Example cost remains EUR {}.",
        changes.len(),
        changes.target(),
        item.value["total"]
    );
    Ok(())
}

#[test]
fn reschedule_and_reopen() {
    main().unwrap();
}
