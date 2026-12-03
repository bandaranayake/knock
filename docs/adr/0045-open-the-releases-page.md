# 0045: `open_releases_page()` for the Check for a newer version link

- **Status:** Approved by user on 2026-12-03
- **Date:** 2026-12-03
- **Spec sections:** §8.5 (commands), §7.3, §9.7, §11 (rules 7 and 8), §13.2
- **VERIFY item:** none

## Context

ADR 0044 drops the auto-updater and gives Settings a **Check for a newer version** link instead, beside the version. That ADR said the link would need no new command "unless the implementation shows otherwise".

It does. The lead checked:

- Knock has no opener or shell plugin: `apps/desktop/src-tauri/Cargo.toml` carries only `tauri-plugin-notification` and `tauri-plugin-single-instance`.
- Nothing in the app opens a URL today.
- A plain `<a href>` in a Tauri webview does not reliably open the user's browser. It either navigates the Settings window itself, which would replace Settings with a web page, or is blocked.

So the webview must ask the core to open the page, and that is a §8.5 command, which needs an approved ADR before any code (CLAUDE.md).

## Decision

Add one row to §8.5:

| Command                | Purpose                                                           |
| ---------------------- | ----------------------------------------------------------------- |
| `open_releases_page()` | Opens Knock's GitHub releases page in the user's default browser |

- The URL is a constant in the core. The UI passes nothing, so no caller can ask Knock to open an arbitrary address.
- Opening it goes through the platform layer (§7.3), like every other Windows call, using `ShellExecuteW` from the `windows` crate already in use. **No new dependency** (§13.2).
- Knock makes no request itself: it hands the URL to Windows, which starts the browser. §11 rule 7 ("No network access") still holds, and ADR 0044 already words it that way.
- The command is added to `build.rs` `COMMANDS` and granted in `capabilities/settings.json`, and only the settings window gets it. The `acl.rs` tests of brief 5.4a enforce all of that.
- A failure is logged by kind only (§11 rule 5) and the UI says so in plain words rather than failing silently.

## Consequences

- SPEC.md §8.5 gains the row. No other contract changes.
- `core-windows` adds the platform method and the command; `ui` adds the link beside the version in Settings and a visual test.
- It ships in **v1.0**, not v0.9.0: v0.9.0 is already built and has passed the §12.2 matrix, and rebuilding it would invalidate that run.
- v0.9 testers therefore have no in-app way to learn about v1.0; the user tells them. Accepted, and the last time it is true, since v1.0 carries the link.
- Rejected, as a cheaper alternative: showing the address as selectable text for the user to copy. It needs no contract change and no platform code, but it is a poor experience for the one thing that tells people Knock has moved on.

## Evidence

`apps/desktop/src-tauri/Cargo.toml` at 2026-12-03 lists `tauri`, `tauri-plugin-notification`, `tauri-plugin-single-instance` and the `windows` crate; no opener or shell plugin. `grep` for `ShellExecute`, `open::` and URL opening across `apps/desktop/src-tauri/src/` finds nothing.
