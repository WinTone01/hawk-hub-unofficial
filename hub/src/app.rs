//! Kök görünüm: durum, kenar çubuğu, araç çubuğu, bildirimler ve onay penceresi.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use gpui_kit::{
    div, prelude::*, px, Animation, AnimationExt, AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, Rgba,
    SharedString, Subscription, Transformation, Window,
};
use hm220::{AutoSwitch, Button, Config, ProfileInfo, Session, Settings};
use mouse3d::Variant;

use crate::apps::AppEntry;
use crate::backend::{Backend, DeviceStatus, Event};
use crate::icons::icon;
use crate::stage::Stage;
use crate::text_field::{FieldEvent, TextField};
use crate::theme::{alpha, theme, tile, Mode, Theme, SANS};
use crate::ui::{self, Handler, Variant as BtnVariant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Performance,
    Lighting,
    Buttons,
    Macros,
    Profiles,
    Developer,
    Settings,
}

impl Page {
    /// Kenar çubuğunun üstündeki gezinme.
    pub const NAV: [Page; 3] = [Page::Overview, Page::Profiles, Page::Macros];
    /// Cihaz sayfasının sekmeleri.
    pub const TABS: [Page; 3] = [Page::Performance, Page::Lighting, Page::Buttons];

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "overview" | "genel" => Page::Overview,
            "performance" | "performans" => Page::Performance,
            "lighting" | "isik" => Page::Lighting,
            "buttons" | "tuslar" => Page::Buttons,
            "macros" | "makro" => Page::Macros,
            "profiles" | "profiller" => Page::Profiles,
            "developer" | "dev" => Page::Developer,
            "settings" | "ayarlar" => Page::Settings,
            _ => return None,
        })
    }

    /// İkon ve başlık.
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Page::Overview => ("grid", "Genel Bakış"),
            Page::Performance => ("gauge", "Performans"),
            Page::Lighting => ("sparkle", "Aydınlatma"),
            Page::Buttons => ("buttons", "Tuşlar"),
            Page::Macros => ("macro", "Makrolar"),
            Page::Profiles => ("layers", "Profiller"),
            Page::Developer => ("terminal", "Geliştirici"),
            Page::Settings => ("gear", "Ayarlar"),
        }
    }

    /// Cihaz sayfasının bir sekmesi mi.
    pub fn is_device(self) -> bool {
        Page::TABS.contains(&self)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Ok,
    Err,
    Info,
}

struct Toast {
    id: u64,
    text: SharedString,
    kind: ToastKind,
}

pub struct Confirm {
    pub title: String,
    pub body: String,
    pub action_label: String,
    pub danger: bool,
    pub action: Box<dyn Fn(&mut Hub, &mut Window, &mut Context<Hub>)>,
}

/// Makro düzenleyici taslağı.
pub struct MacroDraft {
    pub editing: Option<u8>,
    pub slot: u8,
    pub repeat: u8,
    pub target: Button,
    pub steps: Vec<hm220::MacroStep>,
    pub recording: bool,
    pub last_key: Option<Instant>,
    pub add_key: usize,
}

pub struct Hub {
    pub backend: Backend,
    events: Receiver<Event>,
    pub status: DeviceStatus,
    pub settings: Settings,
    pub page: Page,
    pub busy: usize,
    toasts: Vec<Toast>,
    toast_seq: u64,
    pub confirm: Option<Confirm>,
    _subs: Vec<Subscription>,
    pub stage: Stage,
    /// Arka plan dokusu (ızgara boyutu değişince yenilenir).
    ascii: Option<crate::ascii::Field>,

    // Performans ve aydınlatma
    pub dpi_fields: Vec<Entity<TextField>>,
    pub hex_field: Entity<TextField>,
    // Tuşlar
    pub sel_button: Button,
    pub hover_part: mouse3d::Part,
    pub fn_search: Entity<TextField>,
    // Makrolar
    pub macro_name: Entity<TextField>,
    pub draft: MacroDraft,
    pub rec_focus: FocusHandle,
    // Profiller
    pub profiles: Vec<ProfileInfo>,
    pub auto: AutoSwitch,
    pub profile_name: Entity<TextField>,
    pub editing_profile: Option<String>,
    pub running: Option<Vec<AppEntry>>,
    pub app_icons: HashMap<String, bool>,
    /// Fare bulundu ama açılamadı (Linux'ta udev kuralı eksik ya da eski).
    pub need_access: bool,
    /// İzin düzeltiliyor (pkexec penceresi açık).
    pub fixing_access: bool,
    // Geliştirici
    pub sys: sysinfo::System,
    pub usage: (f32, u64, u64),
}

impl Hub {
    pub fn new(
        backend: Backend,
        events: Receiver<Event>,
        page: Page,
        variant: Variant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dpi_fields: Vec<_> = (0..5).map(|_| cx.new(|cx| TextField::new(window, cx, "DPI").numeric(5))).collect();
        let hex_field = cx.new(|cx| TextField::new(window, cx, "#rrggbb").hex());
        let fn_search = cx.new(|cx| TextField::new(window, cx, "Fonksiyon ara"));
        let macro_name = cx.new(|cx| TextField::new(window, cx, "ör. Selamlama").max_chars(30));
        let profile_name = cx.new(|cx| TextField::new(window, cx, "Yeni profil adı").max_chars(40));

        let mut subs = Vec::new();
        for (i, f) in dpi_fields.iter().enumerate() {
            subs.push(cx.subscribe_in(f, window, move |hub, field, ev: &FieldEvent, _w, cx| {
                if matches!(ev, FieldEvent::Submit | FieldEvent::Blur) {
                    let v: u32 = field.read(cx).text().parse().unwrap_or(0);
                    hub.commit_dpi(i as u8 + 1, v, cx);
                }
            }));
        }
        subs.push(cx.subscribe_in(&hex_field, window, |hub, field, ev: &FieldEvent, _w, cx| {
            if matches!(ev, FieldEvent::Submit | FieldEvent::Blur) {
                let mut s = field.read(cx).text().trim_start_matches('#').to_lowercase();
                if s.len() == 3 {
                    s = s.chars().flat_map(|c| [c, c]).collect();
                }
                if s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit()) {
                    hub.set_led_color(&format!("#{s}"), cx);
                }
            }
        }));
        subs.push(cx.subscribe_in(&fn_search, window, |_, _, _ev: &FieldEvent, _w, cx| cx.notify()));
        subs.push(cx.subscribe_in(&profile_name, window, |hub, _, ev: &FieldEvent, _w, cx| {
            if matches!(ev, FieldEvent::Submit) {
                hub.save_profile(cx);
            }
        }));

        let settings = Config::load().settings();
        let draft = MacroDraft {
            editing: None,
            slot: free_slot(&settings),
            repeat: 1,
            target: Button::Back,
            steps: Vec::new(),
            recording: false,
            last_key: None,
            add_key: 0,
        };
        let mut hub = Hub {
            backend,
            events,
            status: DeviceStatus::default(),
            settings,
            page,
            busy: 0,
            toasts: Vec::new(),
            toast_seq: 0,
            confirm: None,
            _subs: subs,
            stage: Stage::new(variant),
            ascii: None,
            dpi_fields,
            hex_field,
            sel_button: Button::Left,
            hover_part: mouse3d::Part::None,
            fn_search,
            macro_name,
            draft,
            rec_focus: cx.focus_handle(),
            profiles: hm220::list_profiles(),
            auto: hm220::auto_switch(),
            profile_name,
            editing_profile: None,
            running: None,
            app_icons: HashMap::new(),
            need_access: false,
            fixing_access: false,
            sys: sysinfo::System::new(),
            usage: (0., 0, 0),
        };
        hub.refresh_usage();
        hub.drain_events(cx);
        if hub.backend.demo {
            // Demo: günlükte örnek gönderimler ve düzenleyicide örnek makro olsun.
            hub.write(None, cx, |s| s.apply_all());
            if let Some(m) = hub.settings.macros.first().cloned() {
                hub.edit_macro(&m, window, cx);
            }
        }

        // Arka plan olayları, sistem kullanımı ve LED animasyonu.
        cx.spawn(async move |this, cx| {
            let mut tick = 0u32;
            loop {
                cx.background_executor().timer(Duration::from_millis(40)).await;
                tick += 1;
                let alive = this.update(cx, |hub, cx| {
                    if tick % 3 == 0 {
                        hub.drain_events(cx);
                    }
                    if tick % 36 == 0 && hub.page == Page::Developer {
                        hub.refresh_usage();
                        cx.notify();
                    }
                    if crate::stage::animated(&hub.settings) && hub.shows_mouse() {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        hub
    }

    // ── Yardımcılar ────────────────────────────────────────────────────────

    /// Bileşen işleyicisi: değer + pencere ile `Hub` üzerinde `f`'i çalıştırır.
    pub fn handler<T: 'static>(
        &self,
        cx: &Context<Self>,
        f: impl Fn(&mut Hub, T, &mut Window, &mut Context<Hub>) + 'static,
    ) -> Handler<T> {
        let weak = cx.entity().downgrade();
        Rc::new(move |v, w, cx: &mut App| {
            let _ = weak.update(cx, |hub, cx| f(hub, v, w, cx));
        })
    }

    /// Bu sayfada 3D fare görünüyor mu (LED animasyonu için).
    fn shows_mouse(&self) -> bool {
        self.page == Page::Overview || self.page.is_device()
    }

    pub fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        if page == Page::Profiles {
            self.profiles = hm220::list_profiles();
            self.auto = hm220::auto_switch();
        }
        cx.notify();
    }

    pub fn toast(&mut self, text: impl Into<SharedString>, kind: ToastKind, cx: &mut Context<Self>) {
        self.toast_seq += 1;
        let id = self.toast_seq;
        self.toasts.push(Toast { id, text: text.into(), kind });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(3600)).await;
            let _ = this.update(cx, |hub, cx| {
                hub.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn ask(&mut self, c: Confirm, cx: &mut Context<Self>) {
        self.confirm = Some(c);
        cx.notify();
    }

    pub fn connected(&self) -> bool {
        self.status.device.is_some()
    }

    fn refresh_usage(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.usage = (self.sys.global_cpu_usage(), self.sys.used_memory(), self.sys.total_memory());
    }

    fn drain_events(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        while let Ok(ev) = self.events.try_recv() {
            changed = true;
            match ev {
                Event::Status(s) => {
                    let was = self.status.device.is_some();
                    let now = s.device.is_some();
                    self.status = s;
                    if now && !was && !self.backend.demo {
                        // Fare kendi ayarlarını saklar: bağlanınca gerçek değerleri oku.
                        self.write(None, cx, |s| s.sync_from_device());
                    }
                }
                Event::DpiStage(stage) => self.settings.dpi_stage = stage,
                Event::ProfileChanged => self.write(None, cx, |s| s.sync_from_device()),
                Event::AutoApplied { profile, app, result } => match result {
                    Ok(s) => {
                        self.settings = s;
                        let msg = match app {
                            Some(a) => format!("{a} öne geldi: \"{profile}\" uygulandı"),
                            None => format!("Varsayılan profile dönüldü: \"{profile}\""),
                        };
                        self.toast(msg, ToastKind::Info, cx);
                    }
                    Err(e) => self.toast(format!("\"{profile}\" uygulanamadı: {e}"), ToastKind::Err, cx),
                },
            }
        }
        if changed {
            cx.notify();
        }
    }

    /// Fareye yazar (arka planda). `ok`: başarı mesajı.
    pub fn write<F>(&mut self, ok: Option<String>, cx: &mut Context<Self>, f: F)
    where
        F: FnOnce(&mut Session) -> hm220::Result<()> + Send + 'static,
    {
        let backend = self.backend.clone();
        self.busy += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { backend.run(f) }).await;
            let _ = this.update(cx, |hub, cx| {
                hub.busy -= 1;
                match result {
                    Ok(s) => {
                        hub.settings = s;
                        hub.need_access = false;
                        if let Some(m) = ok {
                            hub.toast(m, ToastKind::Ok, cx);
                        }
                    }
                    // İzin hatası araç çubuğunun altındaki uyarıda, düzeltme düğmesiyle gösterilir.
                    Err(e) if e.contains("erişim izni yok") => {
                        if !hub.need_access {
                            hub.toast("Fareye erişim izni yok", ToastKind::Err, cx);
                        }
                        hub.need_access = true;
                    }
                    Err(e) => hub.toast(e, ToastKind::Err, cx),
                }
                hub.profiles = hm220::list_profiles();
                cx.notify();
            });
        })
        .detach();
    }

    // ── Ortak işlemler ─────────────────────────────────────────────────────

    pub fn commit_dpi(&mut self, stage: u8, dpi: u32, cx: &mut Context<Self>) {
        let dpi = (dpi.clamp(hm220::DPI_MIN, hm220::DPI_MAX) / 50) * 50;
        if self.settings.dpi_values[stage as usize - 1] == dpi {
            return;
        }
        self.settings.dpi_values[stage as usize - 1] = dpi;
        self.write(None, cx, move |s| {
            s.cfg.set_dpi_value(stage, dpi)?;
            s.push(hm220::Report::Dpi)
        });
    }

    pub fn set_dpi_stage(&mut self, stage: u8, cx: &mut Context<Self>) {
        self.settings.dpi_stage = stage;
        self.write(None, cx, move |s| {
            s.cfg.set_dpi_stage(stage)?;
            s.push(hm220::Report::Dpi)
        });
    }

    pub fn set_led_color(&mut self, screen_hex: &str, cx: &mut Context<Self>) {
        let dev = crate::keys::to_device(screen_hex);
        let rgb = match hm220::parse_hex_color(&dev) {
            Ok(c) => c,
            Err(e) => return self.toast(e.to_string(), ToastKind::Err, cx),
        };
        for c in self.settings.dpi_colors.iter_mut() {
            *c = dev.clone();
        }
        self.settings.led_color = dev;
        self.write(None, cx, move |s| {
            s.cfg.set_led_color(rgb);
            s.push(hm220::Report::Dpi)?;
            s.push(hm220::Report::Led)
        });
    }

    pub fn save_profile(&mut self, cx: &mut Context<Self>) {
        let name = self.profile_name.read(cx).text().trim().to_string();
        if name.is_empty() {
            return self.toast("Profil için bir ad yazın", ToastKind::Err, cx);
        }
        match hm220::save_profile(&name, &Config::load()) {
            Ok(()) => {
                self.profiles = hm220::list_profiles();
                self.profile_name.update(cx, |f, cx| f.clear(cx));
                self.toast(format!("\"{name}\" kaydedildi"), ToastKind::Ok, cx);
            }
            Err(e) => self.toast(e.to_string(), ToastKind::Err, cx),
        }
    }

    pub fn set_theme(&mut self, mode: Mode, cx: &mut Context<Self>) {
        cx.set_global(Theme::of(mode));
        crate::prefs::save(mode, self.stage.variant);
        cx.notify();
    }

    pub fn set_variant(&mut self, v: Variant, cx: &mut Context<Self>) {
        self.stage.variant = v;
        crate::prefs::save(theme(cx).mode, v);
        cx.notify();
    }

    // ── Görünüm ────────────────────────────────────────────────────────────

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let current = if self.page.is_device() { Page::Overview } else { self.page };

        let mut nav = div().flex().flex_col().gap(px(4.)).px(px(12.));
        for page in Page::NAV {
            let (ic, title) = page.info();
            let active = current == page;
            let go = self.handler(cx, move |hub, (), _w, cx| hub.go(page, cx));
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("nav-{title}")))
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .h(px(38.))
                    .px(px(12.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .text_size(px(13.5))
                    .when(active, |d| d.bg(t.selection).text_color(t.text).font_weight(FontWeight::SEMIBOLD))
                    .when(!active, |d| d.text_color(t.text_2).hover(|s| s.bg(t.hover).text_color(t.text)))
                    .on_click(move |_, w, cx| go((), w, cx))
                    .when(active, |d| d.child(div().absolute().left(px(-12.)).top(px(9.)).w(px(3.)).h(px(20.)).rounded_r(px(2.)).bg(t.accent)))
                    .child(icon(ic, px(17.), if active { t.accent } else { t.text_2 }))
                    .child(title),
            );
        }

        // Alttaki kart yığını: geliştirici, kaynak kodu ve ayarlar.
        let item = |hub: &Hub, id: &'static str, ic: &'static str, title: &'static str, sub: Option<String>, active: bool, f: Handler<()>| {
            let _ = hub;
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(14.))
                .py(px(if sub.is_some() { 10. } else { 12. }))
                .cursor_pointer()
                .when(active, |d| d.bg(t.selection))
                .when(!active, |d| d.hover(|s| s.bg(t.hover)))
                .on_click(move |_, w, cx| f((), w, cx))
                .child(icon(ic, px(18.), if active { t.accent } else { t.text_2 }))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(t.text).child(title))
                        .when_some(sub, |d, s| d.child(div().text_size(px(11.5)).text_color(t.text_2).child(s))),
                )
                .child(ui::chevron(&t))
                .into_any_element()
        };
        let go_dev = self.handler(cx, |hub, (), _w, cx| hub.go(Page::Developer, cx));
        let go_settings = self.handler(cx, |hub, (), _w, cx| hub.go(Page::Settings, cx));
        let open_repo = self.handler(cx, |_hub, (), _w, cx| cx.open_url(crate::pages::settings::REPO));
        let items = [
            item(self, "side-dev", "terminal", "Geliştirici", Some("HID kareleri ve günlük".into()), current == Page::Developer, go_dev),
            item(self, "side-repo", "github", "Kaynak kodu", Some(format!("v{} · GitHub", env!("CARGO_PKG_VERSION"))), false, open_repo),
            item(self, "side-settings", "gear", "Ayarlar", None, current == Page::Settings, go_settings),
        ];
        let mut stack = div().mx(px(12.)).flex().flex_col().rounded(px(10.)).border_1().border_color(t.line).bg(t.group).overflow_hidden();
        for (i, it) in items.into_iter().enumerate() {
            if i > 0 {
                stack = stack.child(div().h(px(1.)).bg(t.separator));
            }
            stack = stack.child(it);
        }

        div()
            .w(px(SIDEBAR_W))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(t.sidebar)
            .border_r_1()
            .border_color(t.line)
            .pb(px(12.))
            .child(
                div()
                    .h(px(52.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(20.))
                    .child(logo(&t, 22.))
                    .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Hawk Hub"))
                    .child(div().text_size(px(11.)).text_color(t.text_3).child("Unofficial")),
            )
            .child(div().id("nav").flex_1().min_h_0().pt(px(6.)).overflow_y_scroll().child(nav))
            .when(self.backend.demo, |d| {
                d.child(
                    div()
                        .mx(px(12.))
                        .mb(px(10.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(alpha(t.warn, 0.08))
                        .border_1()
                        .border_color(alpha(t.warn, 0.2))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(11.5))
                        .text_color(t.text_2)
                        .child(icon("info", px(14.), t.warn))
                        .child("Demo modu: fare gerekmez"),
                )
            })
            .child(stack)
    }

    /// Bağlantı özeti ve durum rengi.
    pub fn connection_text(&self, t: &Theme) -> (String, Rgba) {
        let bat = self.status.battery.and_then(|b| b.level).map(|l| format!(" · %{l}")).unwrap_or_default();
        match (&self.status.device, self.status.bluetooth) {
            (Some(d), _) if d.wireless => (format!("2.4 GHz{bat}"), t.ok),
            (Some(_), _) => (format!("USB kablo{bat}"), t.ok),
            (None, true) => (format!("Bluetooth{bat}"), t.warn),
            (None, false) => ("Bağlı değil".into(), t.text_3),
        }
    }

    /// Bağlantı durumu etiketi.
    pub fn status_pill(&self, t: &Theme) -> Div {
        if self.busy > 0 {
            return div()
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(24.))
                .px(px(9.))
                .rounded(px(6.))
                .bg(alpha(t.accent, 0.12))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.accent)
                .child(
                    icon("refresh", px(12.), t.accent).with_animation(
                        "spin",
                        Animation::new(Duration::from_millis(900)).repeat(),
                        |s, d| s.with_transformation(Transformation::rotate(gpui_kit::percentage(d))),
                    ),
                )
                .child("Yazılıyor");
        }
        if self.connected() {
            ui::pill("Bağlı", t.ok)
        } else if self.status.bluetooth {
            ui::pill("Bluetooth", t.warn)
        } else {
            ui::pill("Bağlı değil", t.text_2)
        }
    }

    /// Sayfa başlığı ve alt başlık (cihaz sayfaları kendi başlığını çizer).
    fn page_title(&self) -> (&'static str, String) {
        let (_, title) = self.page.info();
        let sub = match self.page {
            Page::Overview => {
                if self.connected() || self.status.bluetooth {
                    "1 desteklenen cihaz bulundu".into()
                } else {
                    "Desteklenen cihaz bulunamadı".into()
                }
            }
            Page::Profiles => format!(
                "{} profil · otomatik geçiş {}",
                self.profiles.len(),
                if self.auto.enabled { "açık" } else { "kapalı" }
            ),
            Page::Macros => format!("{} / 32 yuva kullanılıyor", self.settings.macros.len()),
            Page::Developer => "Farenin aldığı her HID karesi ve gönderim günlüğü".into(),
            Page::Settings => "Görünüm, fare, dosyalar ve hakkında".into(),
            _ => String::new(),
        };
        (title, sub)
    }

    fn render_toasts(&self, t: &Theme) -> impl IntoElement {
        div()
            .absolute()
            .bottom(px(20.))
            .right(px(20.))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(8.))
            .children(self.toasts.iter().map(|toast| {
                let (ic, c) = match toast.kind {
                    ToastKind::Ok => ("check-circle", t.ok),
                    ToastKind::Err => ("alert", t.danger),
                    ToastKind::Info => ("info", t.text_2),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .max_w(px(380.))
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .bg(t.group)
                    .border_1()
                    .border_color(t.line)
                    .shadow(ui::shadow(t, 8., 24.))
                    .text_size(px(12.5))
                    .text_color(t.text)
                    .child(icon(ic, px(16.), c))
                    .child(div().flex_1().min_w_0().child(toast.text.clone()))
            }))
    }

    fn render_confirm(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = theme(cx);
        let c = self.confirm.as_ref()?;
        let cancel = self.handler(cx, |hub, (), _w, cx| {
            hub.confirm = None;
            cx.notify();
        });
        let accept = self.handler(cx, |hub, (), w, cx| {
            if let Some(c) = hub.confirm.take() {
                (c.action)(hub, w, cx);
            }
            cx.notify();
        });
        let cancel2 = cancel.clone();
        Some(
            div()
                .id("confirm-backdrop")
                .absolute()
                .inset_0()
                .bg(t.backdrop)
                .flex()
                .items_center()
                .justify_center()
                .on_click(move |_, w, cx| cancel2((), w, cx))
                .child(
                    ui::card(&t)
                        .id("confirm")
                        .w(px(380.))
                        .p(px(20.))
                        .gap(px(10.))
                        .shadow(ui::shadow(&t, 16., 48.))
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(ui::tile(if c.danger { "alert" } else { "info" }, if c.danger { tile::RED } else { tile::PURPLE }, 30.))
                                .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(c.title.clone())),
                        )
                        .child(div().text_size(px(13.)).text_color(t.text_2).child(c.body.clone()))
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap(px(8.))
                                .mt(px(8.))
                                .child(ui::button(&t, "c-cancel", None, "Vazgeç", BtnVariant::Secondary).on_click(move |_, w, cx| cancel((), w, cx)))
                                .child(
                                    ui::button(&t, "c-ok", None, &c.action_label, if c.danger { BtnVariant::Danger } else { BtnVariant::Primary })
                                        .on_click(move |_, w, cx| accept((), w, cx)),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Cihaz sayfalarında fare bağlı değilse uyarı.
    pub fn render_device_banner(&self, t: &Theme, cx: &Context<Self>) -> Option<AnyElement> {
        if self.need_access {
            return Some(self.render_access_banner(t, cx));
        }
        if self.connected() {
            return None;
        }
        let (ic, color, title, body) = if self.status.bluetooth {
            (
                "bluetooth",
                tile::BLUE,
                "HM220 Bluetooth ile bağlı",
                "Bluetooth'ta yalnızca bağlantı ve pil okunabiliyor. Ayarları yazmak için kabloyu veya 2.4 GHz alıcısını kullanın.",
            )
        } else {
            (
                "plug",
                tile::ORANGE,
                "HM220 bulunamadı",
                "Fareyi kabloyla veya 2.4 GHz alıcısıyla takın.",
            )
        };
        Some(
            ui::card(t)
                .flex_row()
                .items_center()
                .gap(px(12.))
                .p(px(14.))
                .child(ui::tile(ic, color, 32.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(title))
                        .child(div().text_size(px(12.)).text_color(t.text_2).child(body)),
                )
                .into_any_element(),
        )
    }

    /// Fare görünüyor ama açılamıyor: Linux'ta udev kuralını kurup yeniden deneyen düğmeyle uyarı.
    fn render_access_banner(&self, t: &Theme, cx: &Context<Self>) -> AnyElement {
        let fix = self.handler(cx, |hub, (), _w, cx| hub.fix_access(cx));
        let linux = cfg!(target_os = "linux");
        ui::card(t)
            .flex_row()
            .items_center()
            .gap(px(12.))
            .p(px(14.))
            .border_color(alpha(t.danger, 0.45))
            .child(ui::tile("alert", tile::RED, 32.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child("Fareye erişim izni yok"))
                    .child(div().text_size(px(12.)).text_color(t.text_2).child(if linux {
                        "HM220 bulundu ama açılamadı. Sistem, fareye erişim için bir udev kuralı istiyor; düğme kuralı kurar ve yeniden dener (yönetici parolası sorulur)."
                    } else {
                        "HM220 bulundu ama açılamadı. Fareyi kullanan başka bir program (resmi Hawk Hub gibi) varsa kapatıp yeniden deneyin."
                    })),
            )
            .when(linux, |d| {
                d.child(
                    ui::button(t, "fix-access", Some(if self.fixing_access { "refresh" } else { "shield" }), if self.fixing_access { "Bekleniyor" } else { "İzni düzelt" }, BtnVariant::Primary)
                        .when(!self.fixing_access, |b| b.on_click(move |_, w, cx| fix((), w, cx))),
                )
            })
            .into_any_element()
    }

    /// udev kuralını pkexec ile kurar, cihazları yeniden tetikler ve ayarları yeniden okur.
    pub fn fix_access(&mut self, cx: &mut Context<Self>) {
        self.fixing_access = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { install_udev_rule() }).await;
            let _ = this.update(cx, |hub, cx| {
                hub.fixing_access = false;
                match result {
                    Ok(()) => {
                        hub.need_access = false;
                        hub.write(Some("Erişim izni verildi, ayarlar fareden okundu".into()), cx, |s| s.sync_from_device());
                    }
                    Err(e) => hub.toast(e, ToastKind::Err, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_background(&mut self, window: &mut Window, t: &Theme) -> AnyElement {
        let size = window.viewport_size();
        let w = (f32::from(size.width) - SIDEBAR_W).max(0.);
        let dims = crate::ascii::Field::dims_for(w, f32::from(size.height));
        if self.ascii.as_ref().map(|f| f.dims) != Some(dims) {
            self.ascii = Some(crate::ascii::Field::new(dims.0, dims.1));
        }
        self.ascii.as_ref().map(|f| f.render(t)).unwrap_or_else(|| div().into_any_element())
    }
}

pub const SIDEBAR_W: f32 = 248.;

/// Linux udev kuralı (uygulamaya gömülü; "İzni düzelt" düğmesi bunu kurar).
pub const UDEV_RULE: &str = include_str!("../../60-hawk-hub.rules");

/// Kuralı /etc/udev/rules.d altına pkexec ile kurar, eski 99- adlı kuralı siler ve hidraw cihazlarını yeniden tetikler.
fn install_udev_rule() -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("Bu düzeltme yalnızca Linux içindir".into());
    }
    let tmp = std::env::temp_dir().join(format!("hawk-hub-{}.rules", std::process::id()));
    std::fs::write(&tmp, UDEV_RULE).map_err(|e| format!("Geçici dosya yazılamadı: {e}"))?;
    let script = "install -m 644 \"$1\" /etc/udev/rules.d/60-hawk-hub.rules \
        && rm -f /etc/udev/rules.d/99-hawk-hub.rules \
        && udevadm control --reload \
        && udevadm trigger --subsystem-match=hidraw --action=change \
        && udevadm settle";
    let status = std::process::Command::new("pkexec")
        .args(["sh", "-c", script, "sh"])
        .arg(&tmp)
        .status();
    let _ = std::fs::remove_file(&tmp);
    match status {
        Ok(s) if s.success() => {
            // ACL'nin uygulanması için kısa bir bekleme.
            std::thread::sleep(Duration::from_millis(600));
            Ok(())
        }
        Ok(s) if s.code() == Some(126) || s.code() == Some(127) => Err("Yetki verilmedi; kural kurulmadı".into()),
        Ok(_) => Err("udev kuralı kurulamadı".into()),
        Err(_) => Err("pkexec bulunamadı. Kuralı elle kurun: sudo cp 60-hawk-hub.rules /etc/udev/rules.d/".into()),
    }
}

/// Uygulama simgesi: mor zeminde fare.
/// Uygulama simgesi (packaging/hawk-hub-256.png). Simgenin kendi kenar boşluğu kırpılarak çizilir.
pub fn logo(_t: &Theme, size: f32) -> Div {
    // Simge 1024'lük tuvalde 92 px boşlukla çizildi; görünür kare boyuta otursun diye büyütülüp kırpılır.
    let full = size * 1024. / 840.;
    div()
        .size(px(size))
        .flex_none()
        .overflow_hidden()
        .rounded(px(size * 0.225))
        .child(
            gpui_kit::img("logo.png")
                .absolute()
                .size(px(full))
                .left(px(-(full - size) / 2.))
                .top(px(-(full - size) / 2. - full * 0.008)),
        )
}

pub fn free_slot(s: &Settings) -> u8 {
    (1..=32).find(|i| !s.macros.iter().any(|m| m.id == *i)).unwrap_or(1)
}

/// Sayfa içeriği için sütun (sola dayalı).
pub fn column(width: f32) -> Div {
    div().w_full().max_w(px(width)).flex().flex_col().gap(px(16.))
}

/// Sayfa başlığı: büyük başlık, gri alt başlık ve sağda isteğe bağlı öğe.
pub fn header(t: &Theme, title: &str, sub: &str, trailing: Option<AnyElement>) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.))
        .mb(px(20.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(div().text_size(px(21.)).font_weight(FontWeight::SEMIBOLD).text_color(t.text).child(title.to_string()))
                .when(!sub.is_empty(), |d| d.child(div().text_size(px(13.)).text_color(t.text_2).child(sub.to_string()))),
        )
        .children(trailing)
}

impl Render for Hub {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let page: AnyElement = match self.page {
            Page::Overview => self.render_overview(window, cx).into_any_element(),
            Page::Performance | Page::Lighting | Page::Buttons => self.render_device(window, cx).into_any_element(),
            Page::Macros => self.render_macros(window, cx).into_any_element(),
            Page::Profiles => self.render_profiles(window, cx).into_any_element(),
            Page::Developer => self.render_developer(window, cx).into_any_element(),
            Page::Settings => self.render_settings(window, cx).into_any_element(),
        };
        let head = (!self.page.is_device()).then(|| {
            let (title, sub) = self.page_title();
            header(&t, title, &sub, None)
        });
        let editor = self.render_profile_editor(cx);
        let confirm = self.render_confirm(cx);
        let sidebar = self.render_sidebar(cx);
        let background = self.render_background(window, &t);
        div()
            .size_full()
            .relative()
            .flex()
            .bg(t.bg)
            .font_family(SANS)
            .text_color(t.text)
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .relative()
                    .child(background)
                    .child(
                        div()
                            .id(SharedString::from(format!("content-{:?}", self.page)))
                            .absolute()
                            .inset_0()
                            .overflow_y_scroll()
                            .px(px(32.))
                            .pt(px(26.))
                            .pb(px(40.))
                            .children(head)
                            .child(page),
                    ),
            )
            .children(editor)
            .children(confirm)
            .child(self.render_toasts(&t))
    }
}
