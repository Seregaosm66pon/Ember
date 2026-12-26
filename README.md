# Ember

A native Windows companion for Discord, built with Rust and egui. Open channels in your existing Discord session, keep local notes, and browse your servers. No Nitro subscription is required.

**[Download Ember.exe for Windows x64](https://github.com/Seregaosm66pon/Ember/releases/latest/download/Ember.exe)** · [Releases and checksums](https://github.com/Seregaosm66pon/Ember/releases)

![Ember's sign-in window with a black phoenix on an orange background and a local channels shortcut](docs/sign-in.png)

## Chat from your own account

Press **Ctrl+K** anywhere in Ember, including the sign-in screen. Paste a Discord channel or message link. Press **Enter** to open it in your default browser or **Shift+Enter** to use the Discord desktop app. You can also select **Open Discord** on the welcome screen.

Read and reply in the official Discord client using the account signed in there. Check the active account before sending. This works without an Ember sign-in, a webhook, or server management permissions. Your usual channel permissions still apply.

Once you [connect Discord](#connect-discord), select a server in the sidebar. Leave the field blank to open the server, or paste a link or channel ID to jump to a channel. Give it a name and choose **Save shortcut** to find it by name with **Ctrl+K**. Saving a message link bookmarks the channel only. Removing a shortcut leaves the Discord channel untouched.

![A server with three saved channel shortcuts and separate buttons for the browser and Discord desktop app](docs/channels.png)

## Local channels

Run `Ember.exe` and choose **Local channels**. Create a channel with **+**, type a note, and press **Enter** to save it. Use **Older**, **Newer**, and **Latest** to move through long histories. Search and pinned filters cover the entire channel.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Search local channels, saved Discord channels, and servers, or paste a Discord link |
| Ctrl+F | Search notes or servers |
| Shift+Enter | Insert a line break |
| Esc | Close a dialog |

Ember stores local channels, notes, the public Application ID, and saved shortcuts in plain text at `%LOCALAPPDATA%\Ember\workspace.json`. Shortcuts contain a label and Discord user, server, and channel IDs. The UI filters them by account. Local notes are shared across accounts under the same Windows user. Signing out leaves the workspace in place.

## Connect Discord

Ember is independent of Discord. Connecting an account loads your profile and server list. Ember does not embed a web browser or read your Discord conversations.

1. Open or create your own application in the [Discord Developer Portal](https://discord.com/developers/applications). Copy the **Application ID** from **General Information**.
2. In **OAuth2 → Redirects**, add the following URL and save your changes.

   ```text
   http://127.0.0.1:53682/callback
   ```

3. Paste the Application ID into Ember. Select **Continue in browser** and review the app name and permissions on `discord.com`. Discord displays the name of the application you registered.
4. Approve access within three minutes and return to Ember. Sign in again to refresh the profile and server list.

The browser flow uses OAuth2 authorization code exchange with PKCE. The `identify` and `guilds` scopes provide your profile and basic server information. If you already have an OAuth2 access token with those scopes, select **Use an OAuth2 token**. Keep it private. Never enter your Discord password, session token, bot token, or client secret in Ember.

Ember does not save tokens or webhook URLs to disk. Restarting requires a new sign-in. You can revoke access under **User Settings → Authorized Apps** in Discord.

## Optional webhook publishing

1. If you want to post under a webhook's name, open a server where you have permission to create webhooks and select **Connect webhook** at the bottom.
2. Approve the separate `identify` and `webhook.incoming` request in your browser. Select the same server and a channel. Ember checks the account and server before using the webhook.
3. Review the destination. **Enter** or **Send** publishes immediately under the webhook's name. Automatic mentions are disabled. Ember only shows confirmed posts from the current session.

Choose **Back to server** to return to personal chat shortcuts. The webhook remains on the server after you sign out. Remove it in **Server Settings → Integrations** when you no longer need it.

## Memory budget

Ember targets a peak working set below 200 MB (decimal). At startup it asks [Windows](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-setprocessworkingsetsizeex) to enforce a limit of approximately 192 MB on Ember's resident memory. A stricter existing limit is preserved. Ember can still run if Windows declines the request. Private committed memory, GPU memory, Discord, and your browser have separate accounting.

The interface lays out up to 32 notes or 16 KiB of text at a time. Ember streams workspace JSON during reads and writes, releases the sign-in artwork when you leave that screen, and groups up to 16 server icons per texture. Notes remain available in memory for local search.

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

### Measure memory on Windows

The script builds a preview executable and exercises the native UI with a synthetic profile, 200 servers, 200 icons, and 10,000 notes. It skips your workspace and Discord sign-in. It checks the Windows limit and fails if the peak working set exceeds the budget. The default window sizes are 1130×735 and 1920×1080.

```powershell
.\scripts\measure-memory.ps1
.\scripts\measure-memory.ps1 -LongNotes -Cycles 3
.\scripts\measure-memory.ps1 -LongNotes -Uncapped
```

Use `-LongNotes` for 2,000 characters per note. `-Uncapped` skips the Windows limit in this test build so you can measure the effect of the application optimizations alone. Rebuild with `cargo build --release --locked` for a normal executable.

[Discord OAuth2](https://docs.discord.com/developers/topics/oauth2) · [User API](https://docs.discord.com/developers/resources/user) · [Webhooks](https://docs.discord.com/developers/resources/webhook)
