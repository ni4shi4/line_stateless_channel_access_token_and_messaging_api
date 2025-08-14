use chrono::{Duration, Utc};
use jsonwebkey::JsonWebKey;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use line_bot_messaging_api::LineClient;
use line_bot_messaging_api::message::{LineMessageText, LineMessagesBuilder};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::File;
use std::io::prelude::*;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Claims {
    iss: String,
    sub: String,
    aud: String,
    exp: usize,
}

impl Claims {
    pub fn new(line_channel_id: &str) -> Self {
        let exp = Utc::now() + Duration::minutes(1);
        Self {
            iss: line_channel_id.to_string(),
            sub: line_channel_id.to_string(),
            exp: exp.timestamp() as usize,
            aud: "https://api.line.me/".to_string(),
        }
    }
}

#[tokio::main]
async fn main() {
    // Get environment variables
    let line_private_jwk_path = env::var("LINE_PRIVATE_JWK_PATH")
        .expect("environment variable LINE_PRIVATE_JWK_PATH is not set");
    let line_kid = env::var("LINE_KID").expect("environment variable LINE_KID is not set");
    let line_channel_id =
        env::var("LINE_CHANNEL_ID").expect("environment variable LINE_CHANNEL_ID is not set");
    let line_user_id =
        env::var("LINE_USER_ID").expect("environment variable LINE_USER_ID is not set");

    // Read private JWK
    let mut f = File::open(&line_private_jwk_path)
        .expect(format!("file not found: {}", line_private_jwk_path).as_str());
    let mut contents = String::new();
    f.read_to_string(&mut contents)
        .expect("failed to read file");
    let jwk: JsonWebKey = contents.parse().expect("failed to parse JWK");
    let key = EncodingKey::from_rsa_pem(jwk.key.to_pem().as_bytes()).expect("failed to create key");

    // Create JWT header
    let header = Header {
        alg: Algorithm::RS256,
        kid: Some(line_kid.to_string()),
        ..Default::default()
    };

    // Create JWT payload (claims)
    let claims = Claims::new(&line_channel_id);

    // Generate JWT
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("failed to encode JWT");

    // Get line channel access token
    let access_token_client = Client::new();
    let response = access_token_client
        .post("https://api.line.me/oauth2/v3/token")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .query(&[
            ("grant_type", "client_credentials"),
            (
                "client_assertion_type",
                "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
            ),
            ("client_assertion", &token),
        ])
        .send()
        .await
        .expect("failed to request for line channel access token");
    let line_channel_access_token = response
        .json::<serde_json::Value>()
        .await
        .expect("failed to parse line channel access token to json");
    let line_channel_access_token = line_channel_access_token["access_token"]
        .as_str()
        .expect("failed to get line channel access token from json");

    // Send message request
    let message_client = LineClient::new(&line_channel_access_token);
    let message = LineMessageText::new("Hello, world!");
    let mut builder = LineMessagesBuilder::new();
    builder.append(message);

    message_client
        .message_send_push(&builder.to_push_request(&line_user_id))
        .await
        .expect("failed to send message");

    println!("message sent");
}
