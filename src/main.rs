mod pmcore;
mod scryfall;
mod stockage;

use stockage::cserde::*;
use scryfall::api::*;
use pmcore::data::*;

fn main() {
    let name: String = "esper_sentinel".to_string();
    if let Ok(raw) = fetch_raw(&name) {
        let card: Card = load_scryfall_json(&raw);
        save_card_json(&card, "newcards/");
    }
}


