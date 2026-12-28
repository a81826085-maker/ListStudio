# Roblox session integration (development stage)

ListStudio now contains `src/roblox_session.rs`, a native Rust HTTP session client.

## What is implemented

- Reads a raw `.ROBLOSECURITY` value from the `ROBLOSECURITY` environment variable, or accepts a value from a future secure credential-store UI.
- Marks the Cookie header sensitive.
- Checks the current signed-in user at `https://users.roblox.com/v1/users/authenticated`.
- Provides a JSON POST helper that reads `X-CSRF-TOKEN` from a 403 response and retries once.
- Restricts POST destinations to HTTPS hosts under `roblox.com`.

The module does not scrape browser profiles or send credentials to a ListStudio server.

## Local development

Set the environment variable in your local development shell (do not put the value in source code or commit it):

```sh
export ROBLOSECURITY='your-cookie-value'
```

The app code can then create a session and check the account:

```rust
let session = RobloxSession::from_env()?;
let user = session.current_user().await?;
println!("Signed in as {} (@{})", user.display_name, user.name);
```

Enable the module with Cargo feature `roblox-session`, then import it with `use crate::roblox_session::RobloxSession;`. The default Android APK intentionally excludes this unfinished networking module until secure Android credential storage and UI exist.

## Android status

Android apps do not inherit a developer's shell environment variables. The Android login screen and encrypted Android Keystore-backed credential storage are not implemented yet. Do not paste the cookie into the Rust source, GitHub, issue reports, or chat. The current module is the networking layer, not a finished Android login UI.

## Important scope

The POST helper is a low-level building block. It does not expose every Roblox operation or bypass Roblox permissions, endpoint restrictions, account security checks, or rate limits. Only call documented/appropriate Roblox endpoints.
