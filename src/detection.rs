use std::{error::Error, fs, path::Path};

use cargo_metadata::{MetadataCommand, TargetKind};
use serde_json::Value;

use crate::{
    configuration::Configuration,
    package_manager::PackageManager,
};

pub(crate) fn detect(
    directory: &Path,
) -> Result<Configuration, Box<dyn Error>> {
    let cargo_manifest = directory.join("Cargo.toml");
    let node_manifest = directory.join("package.json");

    if cargo_manifest.is_file() {
        let metadata = MetadataCommand::new()
            .manifest_path(cargo_manifest)
            .no_deps()
            .exec()?;

        let package = metadata
            .root_package()
            .ok_or("Expected a Rust package at the project root")?;

        let executable = package.targets.iter().any(|target| {
            target.kind.contains(&TargetKind::Bin)
        });

        return Ok(Configuration::rust(executable));
    }

    if node_manifest.is_file() {
        let manifest: Value =
            serde_json::from_str(&fs::read_to_string(node_manifest)?)?;

        let package_manager = detect_package_manager(directory, &manifest)?;

        let has_script = |name: &str| {
            manifest
                .get("scripts")
                .and_then(|scripts| scripts.get(name))
                .and_then(Value::as_str)
                .is_some_and(|script| !script.trim().is_empty())
        };

        return Ok(Configuration::node(
            package_manager,
            has_script("lint"),
            has_script("test"),
            has_script("build"),
        ));
    }

    Err("No supported project manifest found".into())
}

fn detect_package_manager(
    directory: &Path,
    manifest: &Value,
) -> Result<PackageManager, Box<dyn Error>> {
    if let Some(manager) = manifest
        .get("packageManager")
        .and_then(Value::as_str)
    {
        return match manager.split('@').next() {
            Some("npm") => Ok(PackageManager::Npm),
            Some("pnpm") => Ok(PackageManager::Pnpm),
            Some("yarn") => Ok(PackageManager::Yarn),
            _ => Err(format!("Unsupported package manager: {manager}").into()),
        };
    }

    let managers = [
        ("package-lock.json", PackageManager::Npm),
        ("pnpm-lock.yaml", PackageManager::Pnpm),
        ("yarn.lock", PackageManager::Yarn),
    ];

    let detected: Vec<_> = managers
        .into_iter()
        .filter(|(file, _)| directory.join(file).is_file())
        .map(|(_, manager)| manager)
        .collect();

    match detected.as_slice() {
        [] => Ok(PackageManager::Npm),
        [manager] => Ok(*manager),
        _ => Err("Multiple package managers detected".into()),
    }
}
