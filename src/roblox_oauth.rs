//! Roblox OAuth 2.0 Authorization Code + PKCE helpers for the Android app.
//! This module never asks for or handles a Roblox password.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use url::Url;

#[derive(Clone, Debug)]
pub struct PendingRobloxLogin {
    /// Keep this value locally until the callback is received and token exchange completes.
    pub code_verifier: String,
    /// Compare the callback's state against this value before accepting its code.
    pub state: String,
}

#[derive(Debug)]
pub enum OAuthConfigError {
    InvalidRedirectUrl,
    InvalidClientId,
}

/// Build the official Roblox authorization URL using PKCE (required for public/mobile clients).
/// Register the exact redirect URI in the Roblox Creator Dashboard before using this.
pub fn authorization_url(
    client_id: &str,
    redirect_uri: &str,
    scopes: &[&str],
) -> Result<(Url, PendingRobloxLogin), OAuthConfigError> {
    if client_id.trim().is_empty() {
        return Err(OAuthConfigError::InvalidClientId);
    }
    let redirect = Url::parse(redirect_uri).map_err(|_| OAuthConfigError::InvalidRedirectUrl)?;
    if !matches!(redirect.scheme(), "https" | "http" | "liststudio") {
        return Err(OAuthConfigError::InvalidRedirectUrl);
    }

    let mut verifier_bytes = [0u8; 32];
    let mut state_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut verifier_bytes);
    OsRng.fill_bytes(&mut state_bytes);

    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let state = URL_SAFE_NO_PAD.encode(state_bytes);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = Url::parse("https://apis.roblox.com/oauth/v1/authorize")
        .expect("static Roblox OAuth URL is valid");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect.as_str())
        .append_pair("scope", &scopes.join(" "))
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state);
    Ok((url, PendingRobloxLogin { code_verifier: verifier, state }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_official_pkce_authorize_url() {
        let (url, pending) = authorization_url(
            "test-client",
            "liststudio://oauth/callback",
            &["openid", "profile"],
        ).unwrap();
        assert_eq!(url.host_str(), Some("apis.roblox.com"));
        assert_eq!(url.path(), "/oauth/v1/authorize");
        assert_eq!(url.query_pairs().find(|(k, _)| k == "response_type").unwrap().1, "code");
        assert_eq!(url.query_pairs().find(|(k, _)| k == "code_challenge_method").unwrap().1, "S256");
        assert_eq!(pending.state.len(), 43);
        assert_eq!(pending.code_verifier.len(), 43);
    }
}
