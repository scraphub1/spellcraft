//! Skins: looks up a player's skin from Mojang by username, through curl.
//!
//! The skin is the `textures` profile property. It is sent with the player's
//! tab-list entry, so every client that shows the player can draw the skin.

/// A player's skin texture, as Mojang sends it: the base64 `textures` value and its signature.
#[derive(Clone, Debug, PartialEq)]
pub struct Textures {
    pub value: String,
    pub signature: Option<String>,
}

use tokio::process::Command;

/// Looks a name up on Mojang. Returns whether a Mojang account was found for
/// the name, and its skin data if it has one. A name that isn't an account, an
/// invalid name, or a failed or timed-out lookup gives `(false, None)`.
pub async fn fetch(name: &str) -> (bool, Option<Textures>) {
    if !valid_name(name) {
        return (false, None);
    }
    lookup(name).await
}

/// Java usernames are 1 to 16 letters, digits, or underscores.
fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

async fn lookup(name: &str) -> (bool, Option<Textures>) {
    let Some(profile) = get(&format!("https://api.mojang.com/users/profiles/minecraft/{name}")).await else {
        return (false, None);
    };
    let Some(id) = profile.get("id").and_then(|i| i.as_str()) else {
        return (false, None);
    };
    let session = get(&format!("https://sessionserver.mojang.com/session/minecraft/profile/{id}?unsigned=false")).await;
    (true, session.as_ref().and_then(textures_of))
}

/// The `textures` property of a session profile, if it has one.
fn textures_of(session: &serde_json::Value) -> Option<Textures> {
    let prop = session
        .get("properties")?
        .as_array()?
        .iter()
        .find(|p| p.get("name").and_then(|n| n.as_str()) == Some("textures"))?;
    Some(Textures {
        value: prop.get("value")?.as_str()?.to_string(),
        signature: prop.get("signature").and_then(|s| s.as_str()).map(str::to_string),
    })
}

/// Fetches a URL with curl and parses its JSON. The arguments go straight to
/// curl, with no shell, so a name can't change the command.
async fn get(url: &str) -> Option<serde_json::Value> {
    let out = Command::new("curl").args(["-fsS", url]).output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_valid_usernames_are_looked_up() {
        assert!(valid_name("AnoPhox"));
        assert!(valid_name("a_b_3"));
        assert!(!valid_name(""));
        assert!(!valid_name("this_name_is_too_long"));
        assert!(!valid_name("bad/name"));
        assert!(!valid_name("sp ace"));
    }
}
