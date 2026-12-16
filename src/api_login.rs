use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

#[derive(Deserialize)]
struct Claims {
    #[serde(rename = "user_id")]
    _user_id: u64,
}

#[derive(Clone)]
pub(crate) struct ApiLogin {
    required: bool,
    secret: String,
}

impl ApiLogin {
    pub(crate) fn new(required: bool, secret: String) -> Self {
        Self { required, secret }
    }

    pub(crate) fn failure(&self, token: &str) -> Option<&'static str> {
        if !self.required {
            return None;
        }
        if self.secret.is_empty() {
            return Some("JWT secret is not configured");
        }
        if token.is_empty() {
            return Some("Connection failed, please login!");
        }
        let key = DecodingKey::from_secret(self.secret.as_bytes());
        decode::<Claims>(token, &key, &Validation::new(Algorithm::HS256))
            .err()
            .map(|_| "Token error, please log out and log back in!")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use serde_json::json;

    fn api_token(secret: &str, expiration: u64) -> String {
        encode(
            &Header::new(Algorithm::HS256),
            &json!({ "user_id": 42, "exp": expiration }),
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap()
    }

    #[test]
    fn optional_login_accepts_upstream_clients_without_a_token() {
        assert_eq!(ApiLogin::new(false, String::new()).failure(""), None);
    }

    #[test]
    fn required_login_validates_the_api_claims_and_fails_closed() {
        let auth = ApiLogin::new(true, "test-key".into());
        assert!(auth.failure("").is_some());
        assert!(auth.failure("invalid").is_some());
        assert!(auth.failure(&api_token("other-key", 4_102_444_800)).is_some());
        assert!(auth.failure(&api_token("test-key", 1)).is_some());
        assert_eq!(auth.failure(&api_token("test-key", 4_102_444_800)), None);
        assert!(ApiLogin::new(true, String::new())
            .failure(&api_token("test-key", 4_102_444_800))
            .is_some());
    }
}
