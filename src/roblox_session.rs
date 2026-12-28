//! Roblox session client for ListStudio.
//!
//! Reads ROBLOSECURITY from the process environment. Never hard-code it.
//! This module does not scrape browser storage or transmit credentials anywhere
//! except directly to official Roblox API hosts.

use reqwest::{
    header::{HeaderMap, HeaderValue, COOKIE, X_CSRF_TOKEN},
    Client, Method, StatusCode,
};
use serde::Deserialize;
use serde_json::Value;
use std::{env, error::Error, fmt};

const AUTHENTICATED_USER_URL: &str = "https://users.roblox.com/v1/users/authenticated";

#[derive(Debug)]
pub enum RobloxAuthError {
    MissingCookie,
    InvalidCookieHeader,
    Http(reqwest::Error),
    Unauthorized,
    CsrfTokenMissing,
    Api(String),
}

impl fmt::Display for RobloxAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCookie => write!(f, "ROBLOSECURITY is not configured"),
            Self::InvalidCookieHeader => write!(f, "ROBLOSECURITY contains invalid header characters"),
            Self::Http(e) => write!(f, "Roblox request failed: {e}"),
            Self::Unauthorized => write!(f, "Roblox session is invalid or expired"),
            Self::CsrfTokenMissing => write!(f, "Roblox returned 403 without X-CSRF-TOKEN"),
            Self::Api(message) => write!(f, "Roblox API error: {message}"),
        }
    }
}

impl Error for RobloxAuthError {}

impl From<reqwest::Error> for RobloxAuthError {
    fn from(value: reqwest::Error) -> Self { Self::Http(value) }
}

#[derive(Debug, Deserialize, Clone)]
pub struct RobloxUser {
    pub id: u64,
    pub name: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
}

pub struct RobloxSession {
    client: Client,
    cookie_header: HeaderValue,
}

impl RobloxSession {
    /// Load the cookie from ROBLOSECURITY environment variable.
    pub fn from_env() -> Result<Self, RobloxAuthError> {
        let value = env::var("ROBLOSECURITY").map_err(|_| RobloxAuthError::MissingCookie)?;
        Self::from_cookie_value(&value)
    }

    /// Build a session from a raw cookie value supplied by the app's secure
    /// credential store. Pass only the value, without ".ROBLOSECURITY=".
    pub fn from_cookie_value(value: &str) -> Result<Self, RobloxAuthError> {
        if value.trim().is_empty() {
            return Err(RobloxAuthError::MissingCookie);
        }
        let mut cookie = HeaderValue::from_str(&format!(".ROBLOSECURITY={}", value.trim()))
            .map_err(|_| RobloxAuthError::InvalidCookieHeader)?;
        cookie.set_sensitive(true);

        let client = Client::builder()
            .user_agent("ListStudio/0.1 (Roblox account connection)")
            .https_only(true)
            .build()?;

        Ok(Self { client, cookie_header: cookie })
    }

    /// Confirms the session and returns the signed-in Roblox account.
    pub async fn current_user(&self) -> Result<RobloxUser, RobloxAuthError> {
        let response = self.client
            .get(AUTHENTICATED_USER_URL)
            .header(COOKIE, self.cookie_header.clone())
            .send()
            .await?;

        if response.status() == StatusCode::UNAUTHORIZED {
            return Err(RobloxAuthError::Unauthorized);
        }
        if !response.status().is_success() {
            return Err(RobloxAuthError::Api(format!("HTTP {}", response.status())));
        }
        Ok(response.json::<RobloxUser>().await?)
    }

    /// Sends a JSON POST to an official Roblox HTTPS API endpoint.
    /// On a 403 response, retries once using the returned X-CSRF-TOKEN.
    pub async fn post_json(
        &self,
        url: &str,
        body: &Value,
    ) -> Result<Value, RobloxAuthError> {
        if !url.starts_with("https://") || !is_roblox_host(url) {
            return Err(RobloxAuthError::Api("Only official Roblox HTTPS hosts are allowed".into()));
        }

        let first = self.send_post(url, body, None).await?;
        if first.status() != StatusCode::FORBIDDEN {
            return parse_response(first).await;
        }

        let csrf = first.headers().get(X_CSRF_TOKEN)
            .and_then(|v| v.to_str().ok())
            .ok_or(RobloxAuthError::CsrfTokenMissing)?
            .to_owned();

        let retry = self.send_post(url, body, Some(&csrf)).await?;
        parse_response(retry).await
    }

    async fn send_post(
        &self,
        url: &str,
        body: &Value,
        csrf: Option<&str>,
    ) -> Result<reqwest::Response, RobloxAuthError> {
        let mut request = self.client.request(Method::POST, url)
            .header(COOKIE, self.cookie_header.clone())
            .json(body);
        if let Some(token) = csrf {
            request = request.header(X_CSRF_TOKEN, token);
        }
        Ok(request.send().await?)
    }
}

fn is_roblox_host(url: &str) -> bool {
    reqwest::Url::parse(url).ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .map(|host| host == "roblox.com" || host.ends_with(".roblox.com"))
        .unwrap_or(false)
}

async fn parse_response(response: reqwest::Response) -> Result<Value, RobloxAuthError> {
    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
        return Err(RobloxAuthError::Api(format!("HTTP {status}: {body}")));
    }
    serde_json::from_str(&body).map_err(|e| RobloxAuthError::Api(format!("Invalid JSON: {e}")))
}
