//! Built-in ADB sync worker: scan mp4 wallpapers, queue new ones and push
//! them to the phone. No external sync crate or process is involved.

use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::services::sync::adb;
use crate::services::sync::config::SyncConfig;
use crate::services::sync::event::{DeviceDto, SyncEventDto};
use crate::services::sync::model::{self, VideoWallpaper};
use crate::services::sync::state::{self, SyncState};

pub enum Cmd {
    SyncNow,
    SetPaused(bool),
    SetTransferPaused(bool),
    SetConfig(Box<SyncConfig>),
    Quit,
}

pub struct EngineHandle {
    pub tx: Sender<Cmd>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl EngineHandle {
    pub fn quit(mut self) {
        let _ = self.tx.send(Cmd::Quit);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub fn spawn(cfg: SyncConfig, data_dir: PathBuf, events: Sender<SyncEventDto>) -> EngineHandle {
    let (tx, rx) = channel();
    let join = std::thread::Builder::new()
        .name("weft-sync".to_string())
        .spawn(move || Worker::new(cfg, data_dir, events).run(rx))
        .ok();
    EngineHandle { tx, join }
}

struct Transfer {
    name: String,
    size: u64,
    progress: Arc<Mutex<f64>>,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Result<(), String>>,
    join: std::thread::JoinHandle<()>,
    started: Instant,
}

struct Worker {
    cfg: SyncConfig,
    data_dir: PathBuf,
    events: Sender<SyncEventDto>,
    state: SyncState,
    queue: VecDeque<VideoWallpaper>,
    queued: HashSet<String>,
    failed: HashSet<String>,
    current: Option<VideoWallpaper>,
    transfer: Option<Transfer>,
    adb: Option<PathBuf>,
    serial: Option<String>,
    device: Option<DeviceDto>,
    paused: bool,
    transfer_paused: bool,
    stats: crate::services::sync::status::SyncStats,
    last_scan: Option<Instant>,
    last_device: Option<Instant>,
    adb_missing_logged: bool,
}

impl Worker {
    fn new(cfg: SyncConfig, data_dir: PathBuf, events: Sender<SyncEventDto>) -> Self {
        let state = SyncState::load(&state::state_path(&data_dir));
        Self {
            cfg,
            data_dir,
            events,
            state,
            queue: VecDeque::new(),
            queued: HashSet::new(),
            failed: HashSet::new(),
            current: None,
            transfer: None,
            adb: None,
            serial: None,
            device: None,
            paused: false,
            transfer_paused: false,
            stats: Default::default(),
            last_scan: None,
            last_device: None,
            adb_missing_logged: false,
        }
    }

    fn emit(&self, event: SyncEventDto) {
        let _ = self.events.send(event);
    }

    fn log(&self, message: impl Into<String>) {
        let message = message.into();
        log::info!("[sync] {message}");
        self.emit(SyncEventDto::Log { message });
    }

    fn emit_stats(&self) {
        self.emit(SyncEventDto::Stats {
            uploaded: self.stats.uploaded,
            skipped: self.stats.skipped,
            failed: self.stats.failed,
            filtered: self.stats.filtered,
        });
    }

    fn emit_queue(&self) {
        self.emit(SyncEventDto::Queue {
            count: self.queue.len(),
        });
    }

    fn refresh_device(&mut self) {
        let adb = adb::find_adb(&self.cfg.adb_path);
        self.adb = adb.clone();
        let next = adb
            .as_ref()
            .and_then(|path| adb::list_devices(path).ok())
            .and_then(|mut devices| devices.drain(..).next());

        match next {
            Some(device) => {
                self.adb_missing_logged = false;
                let name = device.model.clone();
                let changed = self
                    .device
                    .as_ref()
                    .map(|current| current.name != name)
                    .unwrap_or(true);
                self.serial = Some(device.serial);
                self.device = Some(DeviceDto {
                    channel: "adb".to_string(),
                    name: name.clone(),
                });
                if changed {
                    self.emit(SyncEventDto::Device {
                        device: self.device.clone(),
                    });
                    self.log(format!("已连接 [ADB] {name}"));
                }
            }
            None => {
                self.serial = None;
                if self.device.take().is_some() {
                    self.emit(SyncEventDto::Device { device: None });
                    self.log("手机已断开".to_string());
                } else if !self.adb_missing_logged {
                    self.adb_missing_logged = true;
                    self.log("未找到 adb，请安装 adb 或把它放入 PATH".to_string());
                }
            }
        }
    }

    fn scan(&mut self) {
        let all = model::scan();
        let alive: Vec<String> = all.iter().map(|item| item.id.clone()).collect();
        let min = self.cfg.min_bytes();
        let max = self.cfg.max_bytes();
        let mut filtered = 0u64;
        let mut candidates = Vec::new();

        for item in all {
            if !model::passes_size_filter(item.size, min, max) {
                filtered += 1;
                continue;
            }
            let remote_name = model::remote_name(&item.title, &item.id);
            if !self.state.needs_sync(&item.id, &remote_name, item.size) {
                continue;
            }
            if self.failed.contains(&item.id)
                || self.queued.contains(&item.id)
                || self
                    .current
                    .as_ref()
                    .map(|c| c.id == item.id)
                    .unwrap_or(false)
            {
                continue;
            }
            candidates.push(item);
        }

        self.state.retain_ids(&alive);
        candidates.sort_by_key(|item| item.size);
        let added = candidates.len();
        for item in candidates {
            self.queued.insert(item.id.clone());
            self.queue.push_back(item);
        }
        self.stats.filtered = filtered;
        if added > 0 {
            self.log(format!("发现 {added} 个待同步视频"));
        }
        self.emit_stats();
        self.emit_queue();
    }

    fn pump(&mut self) {
        if self.transfer.is_some() || self.paused || self.transfer_paused || self.queue.is_empty() {
            return;
        }
        let (Some(adb), Some(serial)) = (self.adb.clone(), self.serial.clone()) else {
            return;
        };
        let Some(item) = self.queue.pop_front() else {
            return;
        };
        self.queued.remove(&item.id);

        let name = model::remote_name(&item.title, &item.id);
        let remote = model::remote_path(&self.cfg.remote_dir, &name);
        if let Err(error) = adb::ensure_dir(&adb, &serial, &self.cfg.remote_dir) {
            self.fail(&item, format!("创建手机目录失败: {error}"));
            return;
        }

        if adb::remote_size(&adb, &serial, &remote) == Some(item.size) {
            self.state
                .mark(&item.id, &name, item.size, state::mtime_secs(&item.path));
            self.state.save(&state::state_path(&self.data_dir));
            self.stats.skipped += 1;
            self.log(format!("手机上已有，跳过 {name}"));
            self.emit_stats();
            return;
        }

        let progress = Arc::new(Mutex::new(0.0f64));
        let cancel = Arc::new(AtomicBool::new(false));
        let (result_tx, result_rx) = channel();
        let adb_thread = adb.clone();
        let serial_thread = serial.clone();
        let local = item.path.clone();
        let remote_thread = remote.clone();
        let progress_thread = progress.clone();
        let cancel_thread = cancel.clone();
        let join = std::thread::Builder::new()
            .name("weft-adb-push".to_string())
            .spawn(move || {
                let result = adb::push_file(
                    &adb_thread,
                    &serial_thread,
                    &local,
                    &remote_thread,
                    progress_thread,
                    cancel_thread,
                );
                let _ = result_tx.send(result);
            })
            .map_err(|error| format!("无法启动传输线程: {error}"));
        let join = match join {
            Ok(join) => join,
            Err(error) => {
                self.fail(&item, error);
                return;
            }
        };

        self.current = Some(item.clone());
        self.transfer = Some(Transfer {
            name: name.clone(),
            size: item.size,
            progress,
            cancel,
            rx: result_rx,
            join,
            started: Instant::now(),
        });
        self.log(format!("开始传输 {name}"));
        self.emit(SyncEventDto::Busy { value: true });
        self.emit(SyncEventDto::Progress {
            name,
            done: 0,
            total: item.size,
        });
        self.emit_queue();
    }

    fn fail(&mut self, item: &VideoWallpaper, message: String) {
        self.failed.insert(item.id.clone());
        self.stats.failed += 1;
        self.log(format!("传输失败 {}: {message}", item.title));
        self.emit_stats();
        self.emit(SyncEventDto::Busy { value: false });
    }

    fn tick_transfer(&mut self) {
        let Some(transfer) = self.transfer.take() else {
            return;
        };
        let percent = transfer.progress.lock().map(|value| *value).unwrap_or(0.0);
        let done = (transfer.size as f64 * percent / 100.0) as u64;
        self.emit(SyncEventDto::Progress {
            name: transfer.name.clone(),
            done,
            total: transfer.size,
        });
        let secs = transfer.started.elapsed().as_secs_f64();
        if secs > 0.2 && done > 0 {
            self.emit(SyncEventDto::Speed {
                mbps: done as f64 / 1_048_576.0 / secs,
            });
        }

        match transfer.rx.try_recv() {
            Ok(result) => {
                let _ = transfer.join.join();
                match result {
                    Ok(()) => {
                        if let Some(item) = self.current.take() {
                            self.state.mark(
                                &item.id,
                                &transfer.name,
                                item.size,
                                state::mtime_secs(&item.path),
                            );
                            self.state.save(&state::state_path(&self.data_dir));
                            self.stats.uploaded += 1;
                            self.log(format!("已复制 {}", transfer.name));
                            self.emit_stats();
                        }
                    }
                    Err(error) if error == "CANCELLED" => {
                        self.current = None;
                        self.log("传输已暂停".to_string());
                    }
                    Err(error) => {
                        if let Some(item) = self.current.take() {
                            self.failed.insert(item.id.clone());
                        }
                        self.stats.failed += 1;
                        self.log(format!("传输失败 {}: {error}", transfer.name));
                        self.emit_stats();
                    }
                }
                self.emit(SyncEventDto::Busy { value: false });
                self.emit_queue();
            }
            Err(TryRecvError::Empty) => {
                self.transfer = Some(transfer);
            }
            Err(TryRecvError::Disconnected) => {
                let _ = transfer.join.join();
                self.current = None;
                self.stats.failed += 1;
                self.log(format!("传输线程异常退出: {}", transfer.name));
                self.emit_stats();
                self.emit(SyncEventDto::Busy { value: false });
            }
        }
    }

    fn handle_command(&mut self, cmd: Cmd) -> bool {
        match cmd {
            Cmd::SyncNow => {
                self.queue.clear();
                self.queued.clear();
                self.failed.clear();
                self.last_scan = None;
                self.log("收到手动同步请求".to_string());
            }
            Cmd::SetPaused(value) => {
                self.paused = value;
                self.log(
                    if value {
                        "同步已暂停"
                    } else {
                        "同步已恢复"
                    }
                    .to_string(),
                );
            }
            Cmd::SetTransferPaused(value) => {
                self.transfer_paused = value;
                if value {
                    if let Some(transfer) = self.transfer.as_ref() {
                        transfer.cancel.store(true, Ordering::Relaxed);
                    }
                }
                self.emit(SyncEventDto::TransferPaused { value });
            }
            Cmd::SetConfig(cfg) => {
                self.cfg = *cfg;
                self.last_scan = None;
                self.queue.clear();
                self.queued.clear();
                self.failed.clear();
                self.log("同步配置已更新".to_string());
            }
            Cmd::Quit => {
                if let Some(transfer) = self.transfer.as_ref() {
                    transfer.cancel.store(true, Ordering::Relaxed);
                }
                if let Some(transfer) = self.transfer.take() {
                    let _ = transfer.join.join();
                }
                self.state.save(&state::state_path(&self.data_dir));
                self.log("同步线程退出".to_string());
                return false;
            }
        }
        true
    }

    fn run(mut self, rx: Receiver<Cmd>) {
        self.log("同步引擎已启动（ADB）".to_string());
        self.refresh_device();
        loop {
            loop {
                match rx.try_recv() {
                    Ok(cmd) => {
                        if !self.handle_command(cmd) {
                            return;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.state.save(&state::state_path(&self.data_dir));
                        return;
                    }
                }
            }

            self.tick_transfer();

            let device_due = self
                .last_device
                .map(|last| last.elapsed() >= Duration::from_secs(self.cfg.poll_secs.max(1)))
                .unwrap_or(true);
            if device_due {
                self.last_device = Some(Instant::now());
                self.refresh_device();
            }

            if !self.paused && !self.transfer_paused {
                let scan_due = self
                    .last_scan
                    .map(|last| last.elapsed() >= Duration::from_secs(self.cfg.poll_secs.max(1)))
                    .unwrap_or(true);
                if scan_due {
                    self.last_scan = Some(Instant::now());
                    self.scan();
                }
                self.pump();
            }

            std::thread::sleep(Duration::from_millis(120));
        }
    }
}
