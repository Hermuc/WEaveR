/**
 * Central registry of Tauri event channel names.
 *
 * Keeping every channel name in one place avoids typos between the Rust
 * emitter (`app_handle.emit("...", ...)`) and the frontend listener
 * (`listen("...", ...)`) and makes it easy to audit who listens to what.
 *
 * IMPORTANT: the string values must stay byte-for-byte identical to the
 * names emitted by the Rust backend. Do not rename them here alone.
 */
export const EVENTS = {
  // --- dotnet / plugin bootstrap status ---
  DOTNET_STATUS: "dotnet://status",
  PLUGIN_STATUS: "plugin://status",

  // --- download pipeline ---
  DOWNLOAD_STATUS: "download://status",
  DOWNLOAD_REQUIRE_2FA: "download://require_2fa",
  DOWNLOAD_REQUIRE_APP_CONFIRM: "download://require_app_confirm",

  // --- extract pipeline ---
  EXTRACT_STATUS: "extract://status",

  // --- installed library maintenance ---
  /** Emitted after a startup sweep removed residual Workshop folders. */
  RESIDUAL_CLEANUP: "installed://residual-cleanup",

  // --- metadata batch init ---
  METADATA_INIT_PROGRESS: "metadata-init-progress",

  // --- auth (DepotDownloader account flow) ---
  AUTH_REQUIRE_2FA: "auth://require_2fa",
  AUTH_REQUIRE_APP_CONFIRM: "auth://require_app_confirm",
  AUTH_SUCCESS: "auth://success",
  AUTH_FAILED: "auth://failed",
  AUTH_DONE: "auth://done",

  // --- Steam webview session ---
  /** Emitted after startup cookie sync so views can refresh with the session. */
  STEAM_COOKIES_READY: "steam://cookies-ready",
  /** Emitted when a background verify finds the stored session revoked. */
  STEAM_SESSION_EXPIRED: "steam://session-expired",
  STEAM_LOGIN_SUCCESS: "steam-login-success",
  /// Emitted when the OAuth sign-in reached the Steam Guard step that needs a
  /// tap in the Steam mobile app, so the dialog can say so instead of spinning.
  STEAM_LOGIN_AWAITING_MOBILE: "steam-login-awaiting-mobile",
} as const;
