# Ember

A native Windows companion for Discord, built with Rust and egui. Keep notes in local channels, browse your Discord servers, and publish to a channel you manage using a webhook.

**[Download Ember.exe for Windows x64](https://github.com/Seregaosm66pon/Ember/releases/latest/download/Ember.exe)** · [Releases and checksums](https://github.com/Seregaosm66pon/Ember/releases)

![Ember's sign-in window with a black phoenix on an orange background and a local channels shortcut](docs/sign-in.png)

## Start locally

Run `Ember.exe` and choose **Local channels**. Create a channel with **+**, type a note, and press **Enter** to save it. You can search, pin, and delete notes without a Discord account.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Jump to a channel or server |
| Ctrl+F | Search notes or servers |
| Shift+Enter | Insert a line break |
| Esc | Close a dialog |

Ember stores channel names, notes, and the public Application ID in plain text at `%LOCALAPPDATA%\Ember\workspace.json`. All Discord accounts under the same Windows user share these local notes. Signing out leaves them in place.

## Connect Discord

Ember is independent of Discord. You can use it without Nitro. It does not provide access to Project Phoenix, private messages, channel history, or voice calls.

1. Open or create your own application in the [Discord Developer Portal](https://discord.com/developers/applications). Copy the **Application ID** from **General Information**.
2. In **OAuth2 → Redirects**, add the following URL and save your changes.

   ```text
   http://127.0.0.1:53682/callback
   ```

3. Paste the Application ID into Ember. Select **Continue in browser** and review the app name and permissions on `discord.com`. Discord displays the name of the application you registered.
4. Approve access within three minutes and return to Ember. Sign in again to refresh the profile and server list.

The browser flow uses OAuth2 authorization code exchange with PKCE. The `identify` and `guilds` scopes provide your profile and basic server information. If you already have an OAuth2 access token with those scopes, select **Use an OAuth2 token**. Keep it private. Never enter your Discord password, session token, bot token, or client secret in Ember.

Ember does not save tokens or webhook URLs to disk. Restarting requires a new sign-in. You can revoke access under **User Settings → Authorized Apps** in Discord.

## Publish through a webhook

1. Open a server where you have permission to create webhooks and select **Connect webhook**.
2. Approve the separate `identify` and `webhook.incoming` request in your browser. Select the same server and a channel. Ember checks the account and server before using the webhook.
3. Review the destination. **Enter** or **Send** publishes immediately under the webhook's name. Automatic mentions are disabled. Ember only shows confirmed posts from the current session.

The webhook remains on the server after you sign out. Remove it in **Server Settings → Integrations** when you no longer need it.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Invalid redirect URI | The URL must match the one saved for the same Application ID, including the port and path. Leave off the trailing slash. |
| Port 53682 is busy | Cancel any other pending Ember sign-in or webhook request and retry. |
| Server missing from Discord's picker | Verify the browser account and check permissions with a server admin. Membership alone does not grant webhook access. |
| Webhook setup timed out | Your account stays connected. Start a new webhook request and complete it within five minutes. |
| Browser works but Ember cannot connect | Ember supports a manually configured Windows HTTP proxy for HTTPS requests to Discord and its CDN. PAC scripts and automatic proxy discovery are unsupported. |

## Build from source

Use Windows x64, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK. The build script renders the SVG artwork and embeds it in the executable.

```powershell
git clone https://github.com/Seregaosm66pon/Ember.git
Set-Location Ember
cargo build --release --locked
.\target\release\ember.exe
```

### Checks

```powershell
cargo fmt --check
cargo clippy --release --all-targets --all-features --locked -- -D warnings
cargo test --release --locked
```

The optional network test queries Discord's public gateway endpoint without credentials.

```powershell
cargo test --release --locked live_discord_api -- --ignored
```

[Discord OAuth2](https://docs.discord.com/developers/topics/oauth2) · [User API](https://docs.discord.com/developers/resources/user) · [Webhooks](https://docs.discord.com/developers/resources/webhook)
