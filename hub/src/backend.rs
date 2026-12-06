//! Cihaz arka ucu: fareye yazma, cihaz izleyici ve otomatik profil geçişi.
//! Tüm protokol işi `hm220` kütüphanesinde; burada yalnızca thread'ler ve durum var.
//! Arka plan thread'leri arayüze `Event` kanalıyla haber verir.

use std::collections::VecDeque;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hm220::{
    bluetooth_status, find_devices, Battery, Config, Device, DeviceInfo, Event as DevEvent, Report, Session, Settings,
};

use crate::apps;

const LOG_LIMIT: usize = 200;

#[derive(Clone, PartialEq, Debug)]
pub struct DeviceView {
    pub path: String,
    pub pid: u16,
    pub wireless: bool,
}

impl From<&DeviceInfo> for DeviceView {
    fn from(d: &DeviceInfo) -> Self {
        DeviceView { path: d.path.display().to_string(), pid: d.pid, wireless: d.wireless() }
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
pub struct DeviceStatus {
    /// Yapılandırılabilir bağlantı (kablo veya 2.4 GHz alıcı).
    pub device: Option<DeviceView>,
    pub battery: Option<Battery>,
    /// Fare yalnızca Bluetooth LE ile bağlı: durum ve pil var, ayar yazılamaz.
    pub bluetooth: bool,
}

impl DeviceStatus {
    fn bluetooth_only() -> Self {
        match bluetooth_status() {
            Some(bt) => DeviceStatus {
                device: None,
                battery: bt.battery.map(|level| Battery { level: Some(level), charging: false }),
                bluetooth: true,
            },
            None => DeviceStatus::default(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub at: u64,
    pub report: Report,
    pub bytes: Vec<u8>,
    pub ok: bool,
    pub error: Option<String>,
}

pub fn report_name(r: Report) -> &'static str {
    match r {
        Report::Dpi => "DPI / sensör",
        Report::Led => "LED + tepki",
        Report::Polling => "Polling",
        Report::Remap => "Tuş atama",
        Report::Macro => "Makro",
    }
}

/// Arka plandan arayüze giden olaylar.
pub enum Event {
    Status(DeviceStatus),
    /// Farenin DPI tuşuna basıldı (kayıtlı ayarlar güncellendi).
    DpiStage(u8),
    /// Fare üzerinde profil değişti: ayarlar fareden yeniden okunmalı.
    ProfileChanged,
    /// Bağlı programa göre profil otomatik uygulandı.
    AutoApplied { profile: String, app: Option<String>, result: Result<Settings, String> },
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[derive(Clone)]
pub struct Backend {
    write_lock: Arc<Mutex<()>>,
    log: Arc<Mutex<VecDeque<LogEntry>>>,
    /// Demo modu: fare yok, frame'ler yalnızca kaydedilir ve günlüğe yazılır.
    pub demo: bool,
}

impl Backend {
    pub fn new(demo: bool) -> (Self, Receiver<Event>) {
        let (tx, rx) = channel();
        let b = Backend { write_lock: Arc::default(), log: Arc::default(), demo };
        if demo {
            let _ = tx.send(Event::Status(DeviceStatus {
                device: Some(DeviceView { path: "demo".into(), pid: hm220::PID_RECEIVER, wireless: true }),
                battery: Some(Battery { level: Some(82), charging: false }),
                bluetooth: false,
            }));
        } else {
            spawn_device_watcher(tx.clone(), b.write_lock.clone());
        }
        spawn_auto_switcher(tx, b.clone());
        (b, rx)
    }

    pub fn log(&self) -> Vec<LogEntry> {
        lock(&self.log).iter().cloned().collect()
    }

    /// Cihazı açar, `f` ile ayarı değiştirip gönderir, başarılıysa kaydeder. Bloklar; arka planda çağrılmalı.
    pub fn run<F>(&self, f: F) -> Result<Settings, String>
    where
        F: FnOnce(&mut Session) -> hm220::Result<()>,
    {
        let _guard = lock(&self.write_lock);
        let mut s = if self.demo { Session::dry_run() } else { Session::open(None).map_err(|e| e.to_string())? };
        let result = f(&mut s).and_then(|()| if self.demo { s.cfg.save() } else { s.save() });

        let at = now_ms();
        let n = s.sent.len();
        let mut log = lock(&self.log);
        for (i, (report, bytes)) in s.sent.drain(..).enumerate() {
            let failed = result.is_err() && i + 1 == n;
            log.push_front(LogEntry {
                at,
                report,
                bytes,
                ok: !failed,
                error: failed.then(|| result.as_ref().unwrap_err().to_string()),
            });
        }
        log.truncate(LOG_LIMIT);
        drop(log);

        result.map(|()| s.cfg.settings()).map_err(|e| e.to_string())
    }
}

/// Bağlı program öne gelince profilini uygular; başka programa geçilince varsayılan profile döner.
/// Öndeki pencere bilinemiyorsa (saf Wayland) bağlı programın çalışıyor olması yeterli sayılır.
fn spawn_auto_switcher(tx: Sender<Event>, backend: Backend) {
    let own = std::env::current_exe().ok().map(|p| apps::normalize(&p.to_string_lossy()));
    thread::spawn(move || {
        let mut active: Option<String> = None;
        loop {
            thread::sleep(Duration::from_millis(1000));
            let auto = hm220::auto_switch();
            if !auto.enabled {
                active = None;
                continue;
            }
            let links = hm220::linked_profiles();
            if links.is_empty() && active.is_none() {
                continue;
            }
            let matched = match apps::foreground_exe() {
                Some(fg) => {
                    let fg = apps::normalize(&fg.to_string_lossy());
                    if own.as_deref() == Some(fg.as_str()) {
                        continue;
                    }
                    links.into_iter().find(|(_, l)| apps::normalize(&l.path) == fg)
                }
                None => {
                    let running = apps::running_paths();
                    links.into_iter().find(|(_, l)| running.contains(&apps::normalize(&l.path)))
                }
            };
            let (target, app_name) = match matched {
                Some((name, _)) if active.as_deref() == Some(name.as_str()) => continue,
                Some((name, link)) => {
                    active = Some(name.clone());
                    (name, Some(link.name))
                }
                None if active.is_some() => {
                    active = None;
                    match auto.default_profile {
                        Some(d) => (d, None),
                        None => continue,
                    }
                }
                None => continue,
            };
            let result = hm220::load_profile(&target)
                .map_err(|e| e.to_string())
                .and_then(|cfg| backend.run(move |s| s.apply_config(cfg)));
            if tx.send(Event::AutoApplied { profile: target, app: app_name, result }).is_err() {
                return;
            }
        }
    });
}

/// Cihazı takar/çıkarır ve pil raporlarını dinler. USB ve alıcı yokken Bluetooth LE yoklanır.
fn spawn_device_watcher(tx: Sender<Event>, write_lock: Arc<Mutex<()>>) {
    thread::spawn(move || {
        let mut current = DeviceStatus { device: None, battery: None, bluetooth: false };
        let mut first = true;
        let mut publish = |next: DeviceStatus, tx: &Sender<Event>| {
            if first || current != next {
                first = false;
                current = next.clone();
                let _ = tx.send(Event::Status(next));
            }
        };
        loop {
            let Some(info) = find_devices().into_iter().next() else {
                publish(DeviceStatus::bluetooth_only(), &tx);
                thread::sleep(Duration::from_secs(2));
                continue;
            };
            let view = DeviceView::from(&info);
            let dev = match Device::open(info) {
                Ok(d) => d,
                Err(_) => {
                    publish(DeviceStatus { device: Some(view), battery: None, bluetooth: false }, &tx);
                    thread::sleep(Duration::from_secs(3));
                    continue;
                }
            };
            let mut battery = None;
            publish(DeviceStatus { device: Some(view.clone()), battery, bluetooth: false }, &tx);
            loop {
                match dev.read_event(Duration::from_secs(5)) {
                    Ok(Some(DevEvent::Battery(b))) => {
                        battery = Some(b);
                        publish(DeviceStatus { device: Some(view.clone()), battery, bluetooth: false }, &tx);
                    }
                    Ok(Some(DevEvent::DpiStage(stage))) => {
                        {
                            let _guard = lock(&write_lock);
                            let mut cfg = Config::load();
                            if cfg.set_dpi_stage(stage).is_ok() {
                                let _ = cfg.save();
                            }
                        }
                        let _ = tx.send(Event::DpiStage(stage));
                    }
                    Ok(Some(DevEvent::Profile(_))) => {
                        let _ = tx.send(Event::ProfileChanged);
                    }
                    Ok(Some(DevEvent::Ack { .. })) => {}
                    Ok(None) if find_devices().iter().any(|d| d.path == dev.info.path) => {}
                    _ => break,
                }
            }
            publish(DeviceStatus::default(), &tx);
            thread::sleep(Duration::from_secs(1));
        }
    });
}

/// Demo modu için örnek profiller ve ayarlar (yalnızca geçici demo dizininde).
pub fn seed_demo() {
    use hm220::{AppLink, ProfileMeta};
    let mut cfg = Config::default();
    let _ = cfg.set_dpi_value(1, 400);
    let _ = cfg.set_dpi_value(2, 800);
    let _ = cfg.set_dpi_value(3, 1600);
    let _ = cfg.set_dpi_value(4, 3200);
    let _ = cfg.set_dpi_value(5, 6400);
    let _ = cfg.set_dpi_stage(2);
    cfg.set_led_mode(hm220::LedMode::Breathing);
    cfg.set_led_color([0x8f, 0x0e, 0xff]);
    let _ = cfg.set_led_brightness(7);
    let _ = cfg.set_led_speed(3);
    let _ = cfg.set_response_ms(2);
    cfg.set_ripple(true);
    let _ = cfg.set_button(hm220::Button::Forward, 13);
    let m = hm220::Macro {
        id: 1,
        name: "Hızlı selam".into(),
        repeat: 1,
        mode: 0,
        steps: ["h", "i", "enter"]
            .iter()
            .map(|k| hm220::MacroStep { key: hm220::key_code(k).unwrap_or(4), delay: 40 })
            .collect(),
    };
    cfg.macros.insert(1, m.clone());
    cfg.bind_macro(hm220::Button::Back, &m);
    let _ = cfg.save();

    let mut fps = cfg.clone();
    let _ = fps.set_dpi_value(1, 400);
    let _ = fps.set_dpi_stage(1);
    fps.set_led_mode(hm220::LedMode::Static);
    fps.set_led_color([0xf2, 0x4a, 0x4a]);
    let mut work = Config::default();
    work.set_led_mode(hm220::LedMode::Off);
    let mut moba = Config::default();
    moba.set_led_mode(hm220::LedMode::Neon);
    for (name, c, color, icon, app) in [
        ("Rekabetçi FPS", &fps, "#f24a4a", "crosshair", Some(("/usr/bin/cs2", "Counter-Strike 2"))),
        ("Ofis", &work, "#7aa2f7", "briefcase", None),
        ("MOBA", &moba, "#b27cf2", "sword", Some(("/opt/games/league", "League"))),
    ] {
        let _ = hm220::save_profile(name, c);
        let _ = hm220::set_profile_meta(
            name,
            ProfileMeta {
                color: Some(color.into()),
                icon: Some(icon.into()),
                app: app.map(|(path, n)| AppLink { path: path.into(), name: n.into() }),
            },
        );
    }
    let _ = hm220::set_auto_switch(hm220::AutoSwitch { enabled: true, default_profile: Some("Ofis".into()) });
}
