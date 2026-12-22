use crate::pmcore::data::*;
use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use std::path::Path;

pub fn read_json<T>(path: impl AsRef<Path>) -> Result<T, Box<dyn std::error::Error>>
where
    T: DeserializeOwned,
{
    let raw = fs::read_to_string(path)?;
    let value = serde_json::from_str::<T>(&raw)?;
    Ok(value)
}

pub fn write_json<T>(data: &T, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>>
where
    T: Serialize,
{
    let json = serde_json::to_string(&data)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn save_card_json(card: &Card, path: impl AsRef<Path>) {
    if let Some(_faces) = &card.card_faces {
        let save_path = path.as_ref().join(format!("{}.json", card.id));
        write_json::<Card>(card, save_path).expect("Could not save json. Returning.");
    } else {
        println!("Error. Card holds no values. Returning.")
    }
}

pub fn load_scryfall_json(raw: &String) -> Card {
    let card: Card =
        serde_json::from_str::<Card>(&raw).expect("Raw file was not parsed correctly.");
    match &card.card_faces {
        Some(_face) => card,
        None => Card {
            layout: card.layout,
            id: card.id,
            card_faces: Some(vec![
                serde_json::from_str::<Face>(&raw).expect("Raw file was not parsed correctly."),
            ]),
        },
    }
}
