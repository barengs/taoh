use serde::Serialize;
use taoh::model::{create, model};
use taoh::time::Timestamp;

#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub abilities: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssuedToken {
    pub id: u64,
    pub name: String,
    pub abilities: Vec<String>,
    pub plain_text_token: String,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenSummary {
    pub id: u64,
    pub name: String,
    pub abilities: Vec<String>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl From<&PersonalAccessToken> for TokenSummary {
    fn from(token: &PersonalAccessToken) -> Self {
        Self {
            id: token.id,
            name: token.name.clone(),
            abilities: token
                .abilities
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect(),
            last_used_at: token.last_used_at,
            created_at: token.created_at,
        }
    }
}

impl PersonalAccessToken {
    /// Generates a new random personal access token, persists only its SHA-256 hash,
    /// and returns the plaintext token once.
    pub async fn issue(user_id: u64, name: &str, abilities: &[String]) -> taoh::Result<IssuedToken> {
        let secret = taoh::str::random(40);
        let token_hash = taoh::hash::sha256_hex(&secret);
        let abilities_csv = if abilities.is_empty() {
            "*".to_owned()
        } else {
            abilities.join(",")
        };

        let record = create!(PersonalAccessToken {
            user_id,
            name: name.to_owned(),
            token_hash,
            abilities: abilities_csv.clone(),
        })
        .await?;

        Ok(IssuedToken {
            id: record.id,
            name: record.name,
            abilities: abilities_csv
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect(),
            plain_text_token: format!("{}|{secret}", record.id),
            created_at: record.created_at,
        })
    }

    /// Finds a token record matching a `"{id}|{secret}"` bearer token.
    pub async fn find_by_plain_text(plain: &str) -> taoh::Result<Option<Self>> {
        let Some((id_str, secret)) = plain.split_once('|') else {
            return Ok(None);
        };
        let Ok(id) = id_str.parse::<u64>() else {
            return Ok(None);
        };
        let expected_hash = taoh::hash::sha256_hex(secret);
        Self::query()
            .filter(Self::id.eq(id))
            .filter(Self::token_hash.eq(expected_hash))
            .first()
            .await
    }
}
