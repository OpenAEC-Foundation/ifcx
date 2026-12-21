use ifcx_core::{compose::compose, IfcxDocument};
use serde_json::Value;

#[test]
fn shared_path_combines_independent_attributes() {
    let base: IfcxDocument =
        serde_json::from_str(include_str!("../../../examples/shared-path/base.ifcx")).unwrap();
    let annotation: IfcxDocument = serde_json::from_str(include_str!(
        "../../../examples/shared-path/annotation.ifcx"
    ))
    .unwrap();
    let expected: Value =
        serde_json::from_str(include_str!("../../../conformance/shared-path.json")).unwrap();

    let entries = compose(&[&base, &annotation]);
    assert_eq!(serde_json::to_value(entries).unwrap(), expected);
}
