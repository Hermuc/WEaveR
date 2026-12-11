//! UI snapshot of the sync engine: device, progress, stats, queue and log.

use serde::Serialize;

use super::event::{DeviceDto, SyncEventDto};

#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncStats {
    pub uploaded: u64,
    pub skipped: u64,
    pub failed: u64,
    pub filtered: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncProgress {
    pub name: String,
    pub done: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncStatus {
    pub running: bool,
    pub paused: bool,
    pub transfer_paused: bool,
    pub busy: bool,
    pub device: Option<DeviceDto>,
    pub progress: Option<SyncProgress>,
    pub stats: SyncStats,
    pub speed_mbps: f64,
    pub queue: usize,
    pub logs: Vec<String>,
}

#[derive(Default)]
pub struct SyncStatusCache {
    inner: SyncStatus,
}

impl SyncStatusCache {
    pub fn snapshot(&self) -> SyncStatus {
        self.inner.clone()
    }

    pub fn set_running(&mut self, running: bool) {
        self.inner.running = running;
        if !running {
            self.inner.busy = false;
            self.inner.progress = None;
            self.inner.paused = false;
            self.inner.transfer_paused = false;
        }
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.inner.paused = paused;
    }

    pub fn set_transfer_paused(&mut self, paused: bool) {
        self.inner.transfer_paused = paused;
    }

    pub fn apply(&mut self, event: SyncEventDto) {
        match event {
            SyncEventDto::Log { message } => {
                self.inner.logs.push(message);
                if self.inner.logs.len() > 200 {
                    let drain = self.inner.logs.len() - 200;
                    self.inner.logs.drain(0..drain);
                }
            }
            SyncEventDto::Device { device } => {
                self.inner.device = device;
                if self.inner.device.is_none() {
                    self.inner.busy = false;
                    self.inner.progress = None;
                }
            }
            SyncEventDto::Busy { value } => {
                self.inner.busy = value;
                if !value {
                    self.inner.progress = None;
                    self.inner.speed_mbps = 0.0;
                }
            }
            SyncEventDto::Progress { name, done, total } => {
                self.inner.progress = Some(SyncProgress { name, done, total });
            }
            SyncEventDto::Speed { mbps } => {
                self.inner.speed_mbps = mbps;
            }
            SyncEventDto::Stats {
                uploaded,
                skipped,
                failed,
                filtered,
            } => {
                self.inner.stats = SyncStats {
                    uploaded,
                    skipped,
                    failed,
                    filtered,
                };
            }
            SyncEventDto::Queue { count } => {
                self.inner.queue = count;
            }
            SyncEventDto::TransferPaused { value } => {
                self.inner.transfer_paused = value;
            }
        }
    }
}
