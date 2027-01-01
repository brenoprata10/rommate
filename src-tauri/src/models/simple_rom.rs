use serde::{ser::Error, Serialize, Serializer};
use serde_json::Value;

use crate::{enums::suggestion_section_kind::SuggestionSectionKind, models::rom::Rom};

/// ROM payload for frontend surfaces that consume RomM's snake_case schema.
/// Other Tauri commands keep returning `Rom` with its existing camelCase wire shape.
pub struct SimpleRom(pub Rom);

impl From<Rom> for SimpleRom {
    fn from(rom: Rom) -> Self {
        Self(rom)
    }
}

impl Serialize for SimpleRom {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = serde_json::to_value(&self.0).map_err(S::Error::custom)?;
        snake_case_keys(value).serialize(serializer)
    }
}

fn snake_case_keys(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(snake_case_keys).collect()),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    let snake_key = key
                        .chars()
                        .flat_map(|character| {
                            if character.is_ascii_uppercase() {
                                vec!['_', character.to_ascii_lowercase()]
                            } else {
                                vec![character]
                            }
                        })
                        .collect();
                    (snake_key, snake_case_keys(value))
                })
                .collect(),
        ),
        value => value,
    }
}

#[derive(Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct SimpleSuggestionSection {
    pub items: Vec<SimpleRom>,
    pub title: String,
    #[serde(flatten)]
    pub kind: SuggestionSectionKind,
}
