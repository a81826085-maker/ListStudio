# Roblox account connection (OAuth 2.0)

ListStudio uses the official Roblox OAuth 2.0 Authorization Code flow with PKCE for a public/mobile client. The user enters their password only on an official Roblox page. ListStudio must never display a password field, collect Roblox cookies, or ask users to paste session tokens.

## Roblox-side setup

1. Open the Creator Dashboard and create an OAuth 2.0 app.
2. Choose the creation/productivity category where available.
3. Add the identity scopes `openid` and `profile` (profile requires openid).
4. Register this redirect URI exactly: `liststudio://oauth/callback`.
5. Copy the OAuth Client ID. Do not put a Client Secret in the Android app; public mobile clients use PKCE and cannot keep secrets confidential.
6. During private testing, Roblox limits the app to 10 unique users until it is reviewed and published.

Official registration guide: https://create.roblox.com/docs/cloud/auth/oauth2-registration

## Implementation status

- `src/roblox_oauth.rs` builds the official Roblox authorization URL.
- It creates a cryptographically random PKCE verifier and state, and uses SHA-256 S256 challenge.
- Requested initial scopes are only `openid profile`.
- The Android browser launch, deep-link callback receiver, state verification, token exchange, secure refresh-token storage, user profile display, and disconnect flow still need to be connected before login is usable.
- Publishing experiences is a separate permission/API workflow and is not enabled by account login alone.

Do not share your Roblox password, cookies, API keys, client secret, or access/refresh tokens in chat or commit them to GitHub.
