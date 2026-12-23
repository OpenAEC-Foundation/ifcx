//! Run with the path to a local experimental package, regardless of extension.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected package path")?;
    let package = ifcx_storage::open(&std::fs::read(path)?)?;
    println!(
        "{} schemas, {} layers",
        package.schemas.len(),
        package.layers.len()
    );
    for layer in package.layers {
        let doc: ifcx_core::IfcxDocument = serde_json::from_str(&layer.document)?;
        let count: usize = layer.sections.iter().map(|s| s.count).sum();
        assert_eq!(doc.data.len(), count);
        println!(
            "{}: {} sections, {} contributions",
            layer.path,
            layer.sections.len(),
            count
        );
    }
    Ok(())
}
