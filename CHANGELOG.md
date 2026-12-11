# Changelog

## [Unreleased]

### Added
- **rebrand:** Renamed the application to WEFT across the UI, package, crate, binary, docs and origin; the previous data directory and browser keys are migrated on first launch.
- **phone sync:** Built-in ADB sync for mp4 video wallpapers: device status, progress, stats, queue and log, plus size filter and auto-start on the Sync page; manual sync, new Steam downloads and launch all feed the same queue.
- **i18n:** Simplified Chinese (zh) interface localization.
- **i18n:** First-launch language detection now prefers the operating system locale (via `tauri-plugin-os`), then browser preferences, falling back to English. Detection logic lives in the pure, unit-tested `src/i18n/system-language.ts`.
- **i18n:** `src/i18n/languages.ts` is the single registry of supported locales — adding a language only requires a locale file, one registry entry, and the matching backend entry in `src-tauri/src/services/i18n.rs`.

### Changed
- **video-stream:** Chunk fetches now go through a per-endpoint health pool: at most 2 hosts per chunk, 10s per request, failed hosts cooling down for 30s. The previous behaviour raced every CDN host for every chunk (44-81 connections per stream, many stuck in SYN_SENT) and could stall a chunk for 60s x 3 retries. Probe fan-out was removed and idle connections are capped at 2 per host.
- **video-stream:** P0/P1 polish: prewarm and the "watch while downloading" button now only apply to video wallpapers (tag-based, no wasted CM logins for scene wallpapers); installed items skip streaming; the button reports preparing/failed states from `video_stream_status`; a "Video" settings tab manages the external player path and the on-disk chunk cache; a post-launch hint points at the Install button.
- **video-stream:** 边下边看 now has a prewarm state machine (pending/ready/failed) and `video_stream_start` waits for an in-flight prewarm instead of resolving the same item twice. The player process is tracked: closing mpv/VLC stops the range server and its prefetcher. mpv/VLC get larger stream caches (256 MiB forward / 64 MiB back; VLC 3 s network cache). Watched chunks are persisted under `%LOCALAPPDATA%\WEFT\video-cache` (4 GiB cap, oldest-first pruning), so replaying an item reuses what was already downloaded.
- **i18n:** Replaced hard-coded `isRu` Russian/English branches in the Workshop search-options popover with real translation keys.
- **video-stream:** 边下边看 now reuses WEFT's own saved Steam session refresh token before falling back to the local Steam-client token or a password login. Accounts with Steam Guard previously hit `STEAM_GUARD_REQUIRED` even though the main app was signed in.
- **steam-session:** Startup no longer waits six seconds for a session cookie that cannot exist, and no longer probes through the reqwest cookie jar. Steam session cookies are now persisted (`max_age` 30 days), window/token preparation runs in parallel, the post-install wait is condition-based, and `steam_probe_account` verifies the session directly against `steamcommunity.com/my/`. Measured on this machine: 12.7s → 2.8s (cold startup, no persistent cookie) and 1.6s (persistent cookie hit). Details in `docs/STEAM-SESSION.md`.
- **docs:** README now defaults to Simplified Chinese (`README.md`); the English version moved to `README.en.md`. All cross-links between the three READMEs updated.

### Fixed
- **shutdown:** Every close path (custom title bar, Alt+F4, taskbar close, watchdog) now goes through one idempotent shutdown coordinator: it stops video streams, kills the external mpv/VLC processes, saves window geometry, destroys every webview (including the hidden steam-webview), and hard-exits after 800 ms. Previously Alt+F4/taskbar close left the hidden webview and the process alive, and video players survived closing the app.
- **i18n:** Added the missing `labels.extract_prefix` key to the Russian bundle (present in English, absent in Russian upstream).
- **steam-session:** Persist and refresh the Steam session so a login survives restarts. The stored `refresh_token` is now used to mint a fresh access token when the old one expires; a three-state probe (`signed_in`/`signed_out`/`unknown`) stops network failures from being reported as a logout; `steam_restore_session` verifies the rebuilt `steamLoginSecure` cookie against `steamcommunity.com/my/` before claiming success; the stale-cookie early return in `auto_login` (which made "auto login" report success while the Workshop stayed anonymous) is gone. Design and P0 measurements live in `docs/STEAM-SESSION.md`.

## [4.13.0](https://github.com/psyattack/WEave/compare/v4.12.0.0...v4.13.0) - 2026-09-18

### Changed
- The filter panel, additional filters, and search settings panel have been completely redesigned
- Smooth animations enabled in the settings have been added to all views, not just the Installed view.

### Fixed
- Fixed an issue where the pagination bar would overlap the cards when scrolling to the bottom
- Other changes and improvements

<details><summary>Detailed Changelog</summary>

### Added
- **installed:** Add filter sidebar to installed view (by @psyattack in 958604c)

</details>

## [4.12.0](https://github.com/psyattack/WEave/compare/v4.11.1...v4.12.0) - 2026-09-16

### Added
- Advanced search options in the Steam Workshop, including exact match, all-words search, any-word search, and support for Boolean search syntax.
- Filter Workshop items by creation date or last update.
- Dedicated controls in the drop-down menu and on the toolbar to view and clear active filters.
- Advanced filters.
- An option in General Settings to enable or disable the display of the active filters panel.

<details><summary>Detailed Changelog</summary>

### Added
- **workshop:** Add advanced search filters and date range parameters (by @psyattack in 9a5b96d)

### Changed
- **release:** Use short hashes and issue references for commit links in bump script (by @psyattack in b92c958)
- **release:** Add comprehensive technical commit filters to bump script (by @psyattack in e4350ce)

</details>

## [4.11.1](https://github.com/psyattack/WEave/compare/v4.11.0...v4.11.1) - 2026-07-25

### Fixed
- Fixed an issue where selecting an option from a dropdown menu in Settings would unexpectedly close the entire dialog.

<details><summary>Detailed Changelog</summary>

### Changed
- **release:** Switch release workflow to tag-based GitHub releases (by @psyattack in 830e16c)
- **ci:** Integrate semantic-release and refactor bump script (by @psyattack in c4bde98)
- **release:** Extract release notes directly from CHANGELOG.md (by @psyattack in ac0d1ed)

### Fixed
- **settings:** Prevent select dropdown from closing parent dialog (by @psyattack in 62b4c1e)

</details>

## [4.11.0] - 2026-07-24

### Added
- Direct button to download updates and view release notes on GitHub from the update dialog.

### Fixed
- Prevented a brief blank window flash when launching the application.
- Fixed update detection on startup to reliably display the update dialog whenever a new version is available.

### Improved
- Polished UI elements including cleaner dropdown outlines, improved pagination spacing, and simplified hotkey tooltips.
- Updated Legal and Info dialogs to include comprehensive third-party software licensing details.

<details><summary>Detailed Changelog</summary>

### Added
- feat(updater): Improve update dialog, auto-check flow and focus handling ([edc286c](https://github.com/psyattack/WEave/commit/edc286c)) by @psyattack

### Changed
- chore(release): bump version to 4.11.0 ([3ec8041](https://github.com/psyattack/WEave/commit/3ec8041)) by @psyattack
- style(pagination): Improve spacing around page slash separator ([1ca2259](https://github.com/psyattack/WEave/commit/1ca2259)) by @psyattack
- style(ui): Remove focus outline from selects and tooltip from hotkeys ([2fb28dd](https://github.com/psyattack/WEave/commit/2fb28dd)) by @psyattack
- refactor(dialogs): Update Legal and Info dialogs and add NOTICE.md ([73607bc](https://github.com/psyattack/WEave/commit/73607bc)) by @psyattack
- chore: remove knip from repository ([1189551](https://github.com/psyattack/WEave/commit/1189551)) by @psyattack

### Fixed
- fix(window): Prevent blank window flash on app startup ([406ff22](https://github.com/psyattack/WEave/commit/406ff22)) by @psyattack

</details>

## [4.10.3] - 2026-07-23

### Changed
- Filtered `cookie_store` logs from logger output to reduce log noise.
- Updated documentation structure and feature descriptions in README files.

### CI/CD
- Added GitHub Actions workflows for CI and automated releases.

<details><summary>Detailed Changelog</summary>

### Changed
- chore(release): bump version to 4.10.3 ([78219c8](https://github.com/psyattack/WEave/commit/78219c8)) by @psyattack
- ci(release): skip version header in generated release body ([eac2d0a](https://github.com/psyattack/WEave/commit/eac2d0a)) by @psyattack
- chore(release): bump version to 4.10.2 ([bfa471d](https://github.com/psyattack/WEave/commit/bfa471d)) by @psyattack
- ci: add GitHub Actions workflows for CI and release ([ed6ce39](https://github.com/psyattack/WEave/commit/ed6ce39)) by @psyattack
- docs(readme): Update features description and formatting ([9b68fb1](https://github.com/psyattack/WEave/commit/9b68fb1)) by @psyattack
- chore: Update documentation structure and filter cookie store logs ([dde6819](https://github.com/psyattack/WEave/commit/dde6819)) by @psyattack

</details>