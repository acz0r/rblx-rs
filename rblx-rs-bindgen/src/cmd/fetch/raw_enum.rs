use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use crate::symbol_map::SymbolMap;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawEnum {
    pub summary: String,
    pub description: String,
    pub tags: HashSet<EnumTag>,
    pub items: SymbolMap<RawEnumItem>,
    #[serde(rename = "type", skip)]
    _type: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum EnumTag {
    Deprecated,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawEnumItem {
    pub summary: String,
    #[serde(default)]
    pub description: String,
    pub value: u32,
    pub tags: HashSet<EnumItemTag>,
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum EnumItemTag {
    Deprecated,
    NotBrowsable,
}
