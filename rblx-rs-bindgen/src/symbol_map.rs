use std::collections::HashMap;
use std::hash::Hash;
use std::fmt;
use std::marker::PhantomData;

use anyhow::Context;
use serde::{de::{Deserializer, MapAccess, SeqAccess, Visitor}, ser::Serializer, Deserialize, Serialize};
use string_interner::{StringInterner, backend::{Backend, StringBackend}};

pub struct SymbolMap<T, B: Backend = StringBackend> {
    syms: StringInterner<B>,
    map: HashMap<B::Symbol, T>,
}

impl<T, B: Backend> SymbolMap<T, B>
where
    B::Symbol: Hash + Eq,
{
    pub fn new() -> Self {
        Self {
            syms: StringInterner::new(),
            map: HashMap::new(),
        }
    }

    pub fn insert(&mut self, kv_pair: (impl AsRef<str>, T)) -> Option<T> {
        let sym = self.syms.get_or_intern(kv_pair.0);
        self.map.insert(sym, kv_pair.1)
    }

    pub fn key(&self, sym: &str) -> anyhow::Result<B::Symbol> {
        self.syms.get(sym)
            .with_context(|| format!("Failed to locate key for symbol '{}'", sym))
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.map.keys()
            .filter_map(|sym| self.syms.resolve(*sym))
    }

    pub fn get(&self, sym: &str) -> anyhow::Result<&T> {
        let key = self.key(sym)?;
        self.map.get(&key)
            .with_context(|| format!("Failed to get value for symbol '{}'", sym))
    }

    pub fn get_mut(&mut self, sym: &str) -> anyhow::Result<&mut T> {
        let key = self.key(sym)?;
        self.map.get_mut(&key)
            .with_context(|| format!("Failed to get value for symbol '{}'", sym))
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn remove(&mut self, sym: &str) -> Option<T> {
        let key = self.key(sym).ok()?;
        // Symbol will still remain in StringInterner
        self.map.remove(&key)
    }
}

impl<T, B: Backend, S: AsRef<str>> FromIterator<(S, T)> for SymbolMap<T, B>
where
    B::Symbol: Hash + Eq,
{
    fn from_iter<I: IntoIterator<Item = (S, T)>>(iter: I) -> Self {
        let mut map = Self::new();
        for kv_pair in iter {
            map.insert(kv_pair);
        }
        map
    }
}

#[derive(Deserialize)]
struct NamedItem<T> {
    name: String,
    #[serde(flatten)]
    inner: T,
}

struct SymbolMapVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for SymbolMapVisitor<T> {
    type Value = SymbolMap<T>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a sequence of named items or a name-keyed map")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut map = SymbolMap::new();
        while let Some(NamedItem { name, inner }) = seq.next_element::<NamedItem<T>>()? {
            // Strip class-qualified prefix e.g. "Accessory.AccessoryType" → "AccessoryType"
            let key = name.rsplit_once('.')
                .map_or_else(|| name.clone(), |(_, s)| s.to_owned());
            map.insert((key, inner));
        }
        Ok(map)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
        let mut map = SymbolMap::new();
        while let Some((name, inner)) = access.next_entry::<String, T>()? {
            map.insert((name, inner));
        }
        Ok(map)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for SymbolMap<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(SymbolMapVisitor(PhantomData))
    }
}

impl<T: std::fmt::Debug, B: Backend> std::fmt::Debug for SymbolMap<T, B>
where
    B::Symbol: Hash + Eq,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut dbg = f.debug_map();
        for (sym, val) in &self.map {
            if let Some(key) = self.syms.resolve(*sym) {
                dbg.entry(&key, val);
            }
        }
        dbg.finish()
    }
}

impl<T: Serialize, B: Backend> Serialize for SymbolMap<T, B>
where
    B::Symbol: Hash + Eq,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let map: std::collections::HashMap<&str, &T> = self.map.iter()
            .filter_map(|(sym, val)| self.syms.resolve(*sym).map(|k| (k, val)))
            .collect();
        map.serialize(serializer)
    }
}
