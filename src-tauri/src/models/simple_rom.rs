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
        let mut value = snake_case_keys(value);
        add_playback_flags(&mut value, self.0.has_file_on_disk());
        value.serialize(serializer)
    }
}

fn add_playback_flags(value: &mut Value, has_file_on_disk: bool) {
    let Some(rom) = value.as_object_mut() else {
        return;
    };
    let has_multiple_files = rom
        .get("files")
        .and_then(Value::as_array)
        .is_some_and(|files| files.len() > 1);
    rom.insert("has_file_on_disk".into(), Value::Bool(has_file_on_disk));
    rom.insert("has_multiple_files".into(), Value::Bool(has_multiple_files));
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::add_playback_flags;

    #[test]
    fn derives_playback_flags_from_rom_file_state() {
        let mut rom = json!({
            "missing_from_fs": false,
            "files": [{"id": 1}, {"id": 2}]
        });
        add_playback_flags(&mut rom, true);
        assert_eq!(rom["has_file_on_disk"], true);
        assert_eq!(rom["has_multiple_files"], true);
    }

    #[test]
    fn missing_rom_has_no_playback_file() {
        let mut rom = json!({ "missing_from_fs": true, "files": [{"id": 1}] });
        add_playback_flags(&mut rom, false);
        assert_eq!(rom["has_file_on_disk"], false);
        assert_eq!(rom["has_multiple_files"], false);
    }

    #[test]
    fn physical_and_metadata_only_roms_have_no_playback_file() {
        let mut physical = json!({
            "missing_from_fs": false,
            "is_physical": true,
            "is_metadata_only": false
        });
        add_playback_flags(&mut physical, false);
        assert_eq!(physical["has_file_on_disk"], false);

        let mut metadata_only = json!({
            "missing_from_fs": false,
            "is_physical": false,
            "is_metadata_only": true
        });
        add_playback_flags(&mut metadata_only, false);
        assert_eq!(metadata_only["has_file_on_disk"], false);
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
