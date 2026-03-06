use std::collections::HashSet;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::{cmd::fetch::raw_class::{RawMethod, RawParameter, RawReturn}, symbol_map::SymbolMap};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDataType {
    pub summary: String,
    pub description: String,
    pub tags: HashSet<DataTypeTag>,
    pub constructors: SymbolMap<RawConstructor>,
    pub constants: SymbolMap<RawConstant>,
    pub properties: SymbolMap<RawDataTypeProperty>,
    pub methods: SymbolMap<RawMethod>,
    pub functions: SymbolMap<RawFunction>,
    pub math_operations: Vec<RawMathOperation>,
    #[serde(rename = "type", skip)]
    _type: (),
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum DataTypeTag {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawConstructor {
    pub summary: String,
    pub description: String,
    pub parameters: SymbolMap<RawParameter>,
    pub tags: HashSet<ConstructorTag>,
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum ConstructorTag {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawConstant {
    #[serde(rename = "type")]
    pub r#type: String,
    pub summary: String,
    pub description: String,
    pub tags: HashSet<ConstantTag>,
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum ConstantTag {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDataTypeProperty {
    #[serde(rename = "type")]
    pub r#type: String,
    pub summary: String,
    pub description: String,
    pub tags: HashSet<DataTypePropertyTag>,
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
    #[serde(rename = "default", skip)]
    _default: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum DataTypePropertyTag {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawFunction {
    pub summary: String,
    pub description: String,
    pub parameters: SymbolMap<RawParameter>,
    pub returns: Vec<RawReturn>,
    pub tags: HashSet<FunctionTag>,
    #[serde(rename = "code_samples", skip)]
    _code_samples: (),
    #[serde(rename = "deprecation_message", skip)]
    _deprecation_message: (),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum FunctionTag {
    Deprecated,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub enum MathOperationTag {}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawMathOperation {
    #[serde(rename = "name", default)]
    _name: Ignored,
    pub operation: String,
    pub summary: String,
    pub description: String,
    pub type_a: String,
    pub type_b: String,
    pub return_type: String,
    pub tags: HashSet<MathOperationTag>,
    #[serde(rename = "code_samples", default)]
    _code_samples: Ignored,
    #[serde(rename = "deprecation_message", default)]
    _deprecation_message: Ignored,
}

#[derive(Debug, Default)]
struct Ignored;

impl Serialize for Ignored {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_unit()
    }
}

impl<'de> Deserialize<'de> for Ignored {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(d).map(|_| Ignored)
    }
}
