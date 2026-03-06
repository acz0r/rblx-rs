use std::{env, path::Path};
use anyhow::Context;
use futures::future;
use reqwest::{Client, header::{HeaderMap, HeaderValue}};
use serde::Deserialize;
use crate::symbol_map::SymbolMap;

pub mod raw_class;
pub mod raw_data_type;
pub mod raw_enum;

const ENGINE_DOCS_URL: &str = "https://api.github.com/repos/Roblox/creator-docs/contents/content/en-us/reference/engine";

pub async fn run() -> anyhow::Result<()> {
    dotenvy::from_path(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".env")
    )?;

    let mut client_builder = Client::builder().user_agent("rblx-rs");
    if let Ok(github_token) = env::var("GITHUB_TOKEN") {
        let mut header_map = HeaderMap::with_capacity(1);
        header_map.insert("Authorization", HeaderValue::from_str(
            &format!("Bearer {}", github_token))?);

        client_builder = client_builder.default_headers(header_map);
    }

    let client = client_builder.build()?;

    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/raw/");

    let (n_classes, n_data_types, n_enums) = tokio::try_join!(
        fetch_and_write::<raw_class::RawClass>(client.clone(), out_dir.clone(), "classes", "class", "classes"),
        fetch_and_write::<raw_data_type::RawDataType>(client.clone(), out_dir.clone(), "datatypes", "data type", "data types"),
        fetch_and_write::<raw_enum::RawEnum>(client, out_dir, "enums", "enum", "enums"),
    )?;

    println!("Successfully wrote {} classes, {} data types, {} enums",
        n_classes?, n_data_types?, n_enums?);

    Ok(())
}

fn fetch_and_write<T>(
    client: Client,
    out_dir: std::path::PathBuf,
    api_path: &'static str,
    kind: &'static str,
    kind_plural: &'static str,
) -> tokio::task::JoinHandle<anyhow::Result<usize>>
where
    T: for<'de> Deserialize<'de> + Send + Sync + serde::Serialize + 'static,
{
    tokio::spawn(async move {
        let map = fetch_all_for_path::<T>(&client, api_path, kind, kind_plural).await?;
        // Derive the output subdirectory from kind_plural ("data types" → "data_types")
        let subdir = out_dir.join(kind_plural.replace(' ', "_"));
        write_symbol_map(&map, &subdir).await
    })
}

async fn write_symbol_map<T: serde::Serialize>(
    map: &SymbolMap<T>,
    out_dir: &Path,
) -> anyhow::Result<usize> {
    tokio::fs::create_dir_all(out_dir).await?;

    let names: Vec<String> = map.keys().map(|s| s.to_owned()).collect();

    let file_list = names.iter().map(|n| format!("{n}.yaml")).collect::<Vec<_>>().join(", ");
    println!("Writing [{file_list}]");

    future::try_join_all(
        names.iter()
            .map(|name| {
                let item = map.get(name)?;
                let yaml = serde_yaml::to_string(item)?;
                let path = out_dir.join(format!("{}.yaml", name));
                Ok(async move {
                    tokio::fs::write(&path, yaml).await?;
                    anyhow::Ok(())
                })
            })
            .collect::<anyhow::Result<Vec<_>>>()?
    ).await?;

    Ok(names.len())
}

async fn fetch_all_for_path<T>(
    client: &Client,
    path: &str,
    kind: &str,
    kind_plural: &str,
) -> anyhow::Result<SymbolMap<T>>
where
    T: for<'de> Deserialize<'de> + Send,
{
    println!("Fetching {kind} entries from {ENGINE_DOCS_URL}...");

    let entries: Vec<GithubEntry> = client
        .get(format!("{ENGINE_DOCS_URL}/{path}"))
        .send().await?
        .json().await?;

    println!("Parsing {kind} files...");

    let items: SymbolMap<T> = future::try_join_all(
        entries.iter()
            .filter(|entry|
                entry.entry_type == EntryType::File && entry.name.ends_with(".yaml"))
            .filter_map(|entry| {
                let download_url = entry.download_url.clone()?;
                Some((entry.name.clone(), download_url))
            })
            .map(|(file_name, download_url)| async move {
                let content = client.get(&download_url).send().await?.text().await?;
                let named: Named<T> = serde_yaml::from_str(&content)
                    .with_context(|| format!("while parsing {kind} file '{file_name}'"))?;

                anyhow::Ok(named.into())
            })
    ).await?
        .into_iter()
        .collect();

    println!("Successfully fetched {} {kind_plural}", items.len());

    Ok(items)
}

#[derive(Deserialize)]
struct GithubEntry {
    name: String,
    download_url: Option<String>,
    #[serde(rename = "type")]
    entry_type: EntryType,
}

#[derive(Deserialize, PartialEq)]
enum EntryType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "dir")]
    Dir,
}

#[derive(Deserialize)]
pub struct Named<T> {
    pub name: String,
    #[serde(flatten)]
    pub inner: T,
}

impl<T> From<Named<T>> for (String, T) {
    fn from(named: Named<T>) -> Self {
        (named.name, named.inner)
    }
}
