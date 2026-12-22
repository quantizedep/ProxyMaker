use ureq::{Agent};
use std::time::Duration;
use std::sync::OnceLock;

static AGENT: OnceLock<Agent> = OnceLock::new();

fn create_agent() -> Agent {
    let config = Agent::config_builder()
    .timeout_global(Some(Duration::from_secs(5)))
    .build();
    config.into()
}

pub fn fetch_raw(card_name: &String) -> Result<String, Box<dyn std::error::Error>> {
    let uri = format!("https://api.scryfall.com/cards/named?exact={}", card_name);
    let ag = AGENT.get_or_init(create_agent);
    let body = ag.get(uri)
        .call()?
        .body_mut()
        .read_to_string()?;
    Ok(body)
}