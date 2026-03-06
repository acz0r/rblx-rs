use std::path::Path;
use anyhow::Context;
use futures::future;
use serde::Deserialize;
use crate::{
    cmd::fetch::{raw_class::RawClass, raw_data_type::RawDataType, raw_enum::RawEnum},
    symbol_map::SymbolMap,
};

const RAW_DOCS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/raw");

pub async fn run() -> anyhow::Result<()> {
    let (classes, data_types, enums) = tokio::try_join!(
        load_raw_dir::<RawClass>("classes"),
        load_raw_dir::<RawDataType>("data_types"),
        load_raw_dir::<RawEnum>("enums"),
    )?;
    println!("Successfully loaded {} classes, {} data types, {} enums",
        classes.len(), data_types.len(), enums.len());
    
    // TODO: patching

    Ok(())
}

pub async fn load_raw_dir<T>(subdir: &str) -> anyhow::Result<SymbolMap<T>>
where
    T: for<'de> Deserialize<'de>,
{
    let dir = Path::new(RAW_DOCS_DIR).join(subdir);

    println!("Loading local raw {subdir} docs...");

    let mut entries = tokio::fs::read_dir(&dir).await
        .with_context(|| format!("reading '{}' — run `fetch` first", dir.display()))?;

    let mut paths = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("yaml") {
            paths.push(path);
        }
    }

    let map: SymbolMap<T> = future::try_join_all(
        paths.into_iter().map(|path| async move {
            let name = path.file_stem()
                .and_then(|s| s.to_str())
                .with_context(|| format!("invalid file name: {}", path.display()))?
                .to_owned();
            let yaml = tokio::fs::read_to_string(&path).await
                .with_context(|| format!("reading '{}'", path.display()))?;
            let item: T = serde_yaml::from_str(&yaml)
                .with_context(|| format!("parsing '{}'", path.display()))?;
            anyhow::Ok((name, item))
        })
    ).await?
        .into_iter()
        .collect();

    Ok(map)
}
