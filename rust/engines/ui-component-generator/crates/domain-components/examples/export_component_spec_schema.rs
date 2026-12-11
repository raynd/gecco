use domain_components::component_spec_json_schema;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(5)
        .ok_or("could not locate the repository root")?;
    let schema_path = repo_root.join("contracts/component-spec/v1.schema.json");
    fs::create_dir_all(schema_path.parent().ok_or("schema path has no parent")?)?;

    let schema = component_spec_json_schema()?;
    fs::write(
        schema_path,
        format!("{}\n", serde_json::to_string_pretty(&schema)?),
    )?;
    Ok(())
}
