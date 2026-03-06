use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use crate::symbol_map::SymbolMap;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawClass {
    pub summary: String,
    pub description: String,
    pub inherits: Vec<String>,
    pub tags: HashSet<ClassTag>,
    pub properties: SymbolMap<RawClassProperty>,
    pub methods: SymbolMap<RawMethod>,
    pub events: SymbolMap<RawEvent>,
    pub callbacks: SymbolMap<RawCallback>,
    #[serde(rename = "type", skip)]
    _type: (),
    #[serde(rename = "memory_category", skip)]
    _memory_category: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "descendants", skip)]
    _descendants: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum ClassTag {
    NotCreatable,
    Service,
    NotReplicated,
    NotBrowsable,
    Deprecated,
    PlayerReplicated,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawClassProperty {
    pub summary: String,
    pub description: String,
    #[serde(rename = "type")]
    pub r#type: String,
    pub tags: HashSet<ClassPropertyTag>,
    pub security: PropertySecurity,
    pub thread_safety: ThreadSafety,
    #[serde(rename = "category", skip)]
    _category: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "serialization", skip)]
    _serialization: (),
    #[serde(rename = "capabilities", skip)]
    _capabilities: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum ClassPropertyTag {
    Hidden,
    NotReplicated,
    ReadOnly,
    NotScriptable,
    Deprecated,
    NotBrowsable,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PropertySecurity {
    pub read: Security,
    pub write: Security,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash, Default)]
pub enum Security {
    #[default]
    None,
    #[serde(rename = "LocalUserSecurity")]
    LocalUser,
    #[serde(rename = "PluginSecurity")]
    Plugin,
    #[serde(rename = "RobloxScriptSecurity")]
    RobloxScript,
    #[serde(rename = "RobloxEngineSecurity")]
    RobloxEngine,
    #[serde(rename = "NotAccessibleSecurity")]
    NotAccessible,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash, Default)]
pub enum ThreadSafety {
    ReadSafe,
    Unsafe,
    #[default]
    Safe,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawMethod {
    pub summary: String,
    pub description: String,
    pub parameters: SymbolMap<RawParameter>,
    pub returns: Vec<RawReturn>,
    pub tags: HashSet<MethodTag>,
    #[serde(default)]
    pub security: Security,
    #[serde(default)]
    pub thread_safety: ThreadSafety,
    #[serde(rename = "capabilities", skip)]
    _capabilities: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum MethodTag {
    Yields,
    Deprecated,
    CustomLuaState,
    NotBrowsable,
    CanYield,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawEvent {
    pub summary: String,
    pub description: String,
    pub parameters: SymbolMap<RawParameter>,
    pub tags: HashSet<EventTag>,
    pub security: Security,
    #[serde(rename = "capabilities", skip)]
    _capabilities: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum EventTag {
    Deprecated,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawCallback {
    pub summary: String,
    pub description: String,
    pub parameters: SymbolMap<RawParameter>,
    pub returns: Vec<RawReturn>,
    pub tags: HashSet<CallbackTag>,
    pub security: Security,
    pub thread_safety: ThreadSafety,
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
    #[serde(rename = "capabilities", skip)]
    _capabilities: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "writeCapabilities", skip)]
    _write_capabilities: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum CallbackTag {
    Deprecated,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawParameter {
    #[serde(rename = "type")]
    pub r#type: String,
    pub summary: String,
    #[serde(rename = "default", skip)]
    _default: (),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawReturn {
    #[serde(rename = "type")]
    pub r#type: String,
    pub summary: String,
}
