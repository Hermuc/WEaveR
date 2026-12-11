//! Built-in phone sync service: lifecycle, config persistence and UI events.

pub mod adb;
pub mod config;
pub mod engine;
pub mod event;
pub mod model;
pub mod state;
pub mod status;

use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};

use crate::config::SettingsService;
use crate::errors::{AppError, ErrorCode};
use engine::{Cmd, EngineHandle};
use status::{SyncStatus, SyncStatusCache};

pub struct SyncService {
    app: AppHandle,
    settings: Arc<parking_lot::RwLock<SettingsService>>,
    sync_dir: PathBuf,
    handle: Mutex<Option<EngineHandle>>,
    cache: Arc<Mutex<SyncStatusCache>>,
}

impl SyncService {
    pub fn new(
        app: AppHandle,
        settings: Arc<parking_lot::RwLock<SettingsService>>,
        data_dir: PathBuf,
    ) -> Self {
        let sync_dir = data_dir.join("sync");
        let _ = std::fs::create_dir_all(&sync_dir);
        Self {
            app,
            settings,
            sync_dir,
            handle: Mutex::new(None),
            cache: Arc::new(Mutex::new(SyncStatusCache::default())),
        }
    }

    pub fn start(&self) -> Result<(), AppError> {
        let mut guard = self.handle.lock();
        if guard.is_some() {
            return Ok(());
        }
        let cfg = config::load(&self.settings.read());
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = engine::spawn(cfg, self.sync_dir.clone(), tx);
        let app = self.app.clone();
        let cache = self.cache.clone();
        std::thread::Builder::new()
            .name("weft-sync-events".to_string())
            .spawn(move || {
                while let Ok(event) = rx.recv() {
                    let _ = app.emit("sync://event", &event);
                    cache.lock().apply(event);
                }
            })
            .map_err(|error| AppError::internal(format!("spawn sync event thread: {error}")))?;
        *guard = Some(handle);
        self.cache.lock().set_running(true);
        Ok(())
    }

    pub fn stop(&self) {
        if let Some(handle) = self.handle.lock().take() {
            handle.quit();
        }
        self.cache.lock().set_running(false);
    }

    pub fn status(&self) -> SyncStatus {
        let mut status = self.cache.lock().snapshot();
        status.running = self.handle.lock().is_some();
        status
    }

    pub fn now(&self) -> Result<(), AppError> {
        self.send(Cmd::SyncNow)
    }

    pub fn set_paused(&self, paused: bool) -> Result<(), AppError> {
        self.send(Cmd::SetPaused(paused))?;
        self.cache.lock().set_paused(paused);
        Ok(())
    }

    pub fn set_transfer_paused(&self, paused: bool) -> Result<(), AppError> {
        self.send(Cmd::SetTransferPaused(paused))?;
        self.cache.lock().set_transfer_paused(paused);
        Ok(())
    }

    pub fn get_config(&self) -> serde_json::Value {
        let cfg = config::load(&self.settings.read());
        serde_json::to_value(cfg).unwrap_or_default()
    }

    pub fn save_config(&self, value: serde_json::Value) -> Result<(), AppError> {
        let cfg: config::SyncConfig = serde_json::from_value(value).map_err(|error| {
            AppError::new(ErrorCode::Config, format!("invalid sync config: {error}"))
        })?;
        config::save(&self.settings.read(), &cfg)
            .map_err(|error| AppError::internal(error.to_string()))?;
        // Persisting must succeed even when the engine is not running; only
        // forward the change to a live worker.
        if self.handle.lock().is_some() {
            self.send(Cmd::SetConfig(Box::new(cfg)))?;
        }
        Ok(())
    }

    pub fn auto_start(&self) {
        let cfg = config::load(&self.settings.read());
        if cfg.auto_start {
            if let Err(error) = self.start() {
                log::warn!("[sync] auto start failed: {error}");
            }
        }
    }

    fn send(&self, cmd: Cmd) -> Result<(), AppError> {
        let guard = self.handle.lock();
        let handle = guard
            .as_ref()
            .ok_or_else(|| AppError::not_found("sync engine is not running"))?;
        handle
            .tx
            .send(cmd)
            .map_err(|error| AppError::internal(error.to_string()))
    }
}
