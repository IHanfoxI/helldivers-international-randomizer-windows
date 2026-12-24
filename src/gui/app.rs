//! Estado de la ventana y lo que hace cada botón. El dibujo está en `view`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::mpsc::{channel, Receiver};

use eframe::egui::{self, Color32, Key};
use hdi_core::ledger::{self, State};
use hdi_core::{detect, draw, mods, Kind, Options, Pick, Picks, Problem, KINDS};

use super::config::Config;
use super::i18n::{self, Strings, VOICE_LANGS};
use super::theme::{self, Art};

/// Código de Refuerzos: el que llama Helldivers nuevos.
pub const CODE: [Key; 5] =
    [Key::ArrowUp, Key::ArrowDown, Key::ArrowRight, Key::ArrowLeft, Key::ArrowUp];
/// Tiempo mínimo girando, y cuánto tarda en frenar cada ficha tras la anterior.
const MIN_SPIN: f64 = 0.9;
const LAND_STEP: f64 = 0.16;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Voices(Kind),
    Folders,
}

pub struct Notice {
    pub text: String,
    pub tone: Tone,
    /// Lo que se buscó y si apareció.
    pub found: Vec<(&'static str, bool)>,
    /// Ofrece abrir el juego.
    pub play: bool,
    /// Se muestra como ventana emergente; al cerrarla queda la línea de abajo.
    pub open: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Good,
    Warn,
    Bad,
}

impl Tone {
    pub fn color(self) -> Color32 {
        match self {
            Tone::Good => theme::GREEN,
            Tone::Warn => theme::YELLOW,
            Tone::Bad => theme::RED,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tone::Good => "pop_ok",
            Tone::Warn => "pop_warn",
            Tone::Bad => "pop_err",
        }
    }
}

pub struct Spin {
    kinds: BTreeSet<Kind>,
    start: f64,
    /// Cuándo empiezan a frenar; `None` mientras se escribe el patch.
    landing: Option<f64>,
}

type Outcome = anyhow::Result<BTreeMap<Kind, Picks>>;

pub struct App {
    pub cfg: Config,
    pub art: Art,
    pub page: Page,
    pub picks: BTreeMap<Kind, Picks>,
    /// Lo que sonaba antes de que el gestor de mods lo reemplazara: de ahí se
    /// recuperan las voces conservadas en el próximo sorteo.
    replaced: BTreeMap<Kind, Picks>,
    pub notice: Option<Notice>,
    pub code_at: usize,
    spin: Option<Spin>,
    /// Voces elegidas a mano que faltan escribir; la primera se está
    /// escribiendo. En pantalla ya se ven cambiadas.
    chosen: VecDeque<(Kind, String, Pick)>,
    worker: Option<Receiver<Outcome>>,
    done: Option<Outcome>,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        let saved = Config::load();
        let first_time = saved.is_none();
        let mut cfg = saved.unwrap_or_else(|| Config { avoid_repeat_langs: true, ..Config::default() });
        if !i18n::UI_LANGS.contains(&cfg.ui_lang.as_str()) {
            cfg.ui_lang = i18n::system_lang().to_string();
        }
        theme::install_fonts(ctx, &cfg.ui_lang);
        theme::install_style(ctx);
        let mut app = App {
            cfg,
            art: Art::load(ctx),
            page: Page::Voices(Kind::Helldiver),
            picks: BTreeMap::new(),
            replaced: BTreeMap::new(),
            notice: None,
            code_at: 0,
            spin: None,
            chosen: VecDeque::new(),
            worker: None,
            done: None,
        };
        if first_time {
            app.auto_find();
        }
        app.check_langs();
        match KINDS.into_iter().find(|k| app.cfg.dir(*k).is_some()) {
            Some(kind) if app.cfg.game().is_some() && !first_time => app.page = Page::Voices(kind),
            _ => app.page = Page::Folders,
        }
        if !first_time {
            app.read_state();
        }
        app
    }

    pub fn s(&self) -> &'static Strings {
        i18n::get(&self.cfg.ui_lang)
    }

    pub fn say(&mut self, text: impl Into<String>, tone: Tone) {
        self.notice =
            Some(Notice { text: text.into(), tone, found: Vec::new(), play: false, open: true });
    }

    /// Muestra lo que está sonando ahora según la carpeta del juego.
    fn read_state(&mut self) {
        self.picks.clear();
        self.replaced.clear();
        match self.cfg.game().map(|g| ledger::state(g)) {
            Some(State::Active(picks)) => self.picks = picks,
            Some(State::Replaced) => {
                self.replaced = self.cfg.game().map(|g| ledger::picks(g)).unwrap_or_default();
                self.say(self.s().t("stale"), Tone::Warn);
            }
            _ => {}
        }
    }

    pub fn set_ui_lang(&mut self, ctx: &egui::Context, lang: &str) {
        self.cfg.ui_lang = lang.to_string();
        self.cfg.save();
        self.notice = None;
        theme::install_fonts(ctx, lang);
    }

    // -- carpetas --

    fn fill_folders(&mut self) {
        if self.cfg.game().is_none()
            && let Some(dir) = detect::find_game()
        {
            self.cfg.game_dir = dir;
        }
        for (kind, dir) in detect::find_mods() {
            if self.cfg.dir(kind).is_none() {
                *self.cfg.dir_mut(kind) = dir;
            }
        }
    }

    /// Siempre termina con un aviso: qué se encontró y qué falta.
    pub fn auto_find(&mut self) {
        self.notice = None;
        self.fill_folders();
        self.check_langs();
        self.cfg.save();
        self.read_state();
        let s = self.s();
        let mut found = vec![(s.t("folder_game"), self.cfg.game().is_some())];
        found.extend(KINDS.map(|k| (self.mod_name(k), self.cfg.dir(k).is_some())));
        let (text, tone) = match found.iter().all(|(_, ok)| *ok) {
            true => ("auto_ok", Tone::Good),
            false => ("auto_none", Tone::Warn),
        };
        let text = s.t(text).to_string();
        self.notice = Some(Notice { text, tone, found, play: false, open: true });
    }

    pub fn mod_name(&self, kind: Kind) -> &'static str {
        match kind {
            Kind::Helldiver if self.cfg.dir(kind).is_some_and(|d| mods::has_fandubs(d)) => {
                "Helldivers International + Fandubs"
            }
            Kind::Helldiver => "Helldivers International",
            _ => self.s().tab(kind),
        }
    }

    pub fn choose_game(&mut self) {
        let Some(dir) = pick_folder(self.cfg.game()) else { return };
        match detect::game_dir_from(&dir) {
            Some(dir) => {
                self.cfg.game_dir = dir;
                self.notice = None;
                self.cfg.save();
                self.read_state();
            }
            None => self.say(self.s().t("err_game"), Tone::Bad),
        }
    }

    /// Acepta la carpeta de cualquiera de los tres mods, o una que los
    /// contenga, y pone cada uno donde va.
    pub fn choose_mod(&mut self, kind: Kind) {
        let Some(dir) = pick_folder(self.cfg.dir(kind)) else { return };
        let found = mods::find_in(&dir, 2);
        if found.is_empty() {
            return self.say(self.s().t("err_mod"), Tone::Bad);
        }
        self.notice = None;
        for (k, dir) in found {
            *self.cfg.dir_mut(k) = dir;
        }
        self.check_langs();
        self.cfg.save();
    }

    pub fn clear_mod(&mut self, kind: Kind) {
        *self.cfg.dir_mut(kind) = PathBuf::new();
        self.cfg.save();
    }

    // -- opciones --

    /// Idiomas que se pueden sortear en `kind`: los del juego y, solo para los
    /// Helldivers, los doblajes de fans que traiga el mod elegido.
    pub fn langs(&self, kind: Kind) -> Vec<&'static str> {
        let voice = draw::VOICES[0];
        let present = self
            .cfg
            .dir(kind)
            .filter(|_| kind == Kind::Helldiver)
            .map(|d| mods::langs_in(&d.join(voice).join(voice)))
            .unwrap_or_default();
        VOICE_LANGS
            .into_iter()
            .filter(|l| !matches!(*l, "ru" | "ko") || present.iter().any(|p| p == l))
            .collect()
    }

    /// Al cambiar de carpeta los idiomas elegidos pueden no existir más (solo
    /// ruso, y ahora un mod sin Fandubs): ahí vuelven a entrar todos.
    fn check_langs(&mut self) {
        for kind in KINDS {
            if self.cfg.dir(kind).is_some()
                && self.langs(kind).iter().all(|l| self.cfg.is_excluded(kind, l))
            {
                self.cfg.excluded.remove(kind.key());
            }
        }
    }

    pub fn toggle_lang(&mut self, kind: Kind, lang: &str, all: &[&str]) {
        if self.cfg.is_excluded(kind, lang) {
            self.cfg.excluded.entry(kind.key().into()).or_default().remove(lang);
        } else if all.iter().all(|l| *l == lang || self.cfg.is_excluded(kind, l)) {
            return self.say(self.s().t("last_lang"), Tone::Warn);
        } else {
            self.cfg.excluded.entry(kind.key().into()).or_default().insert(lang.to_string());
        }
        self.cfg.save();
    }

    fn keep_key(kind: Kind, slot: &str) -> String {
        format!("{}/{slot}", kind.key())
    }

    pub fn is_kept(&self, kind: Kind, slot: &str) -> bool {
        self.cfg.kept.contains(&Self::keep_key(kind, slot))
            && self.picks.get(&kind).is_some_and(|p| p.contains_key(slot))
    }

    pub fn toggle_keep(&mut self, kind: Kind, slot: &str) {
        let key = Self::keep_key(kind, slot);
        if !self.cfg.kept.remove(&key) {
            self.cfg.kept.insert(key);
        }
        self.cfg.save();
    }

    // -- sorteo --

    pub fn busy(&self) -> bool {
        self.worker.is_some() || self.done.is_some()
    }

    /// Hay un sorteo en curso; elegir a mano no cuenta.
    pub fn drawing(&self) -> bool {
        self.busy() && self.chosen.is_empty()
    }

    pub fn ready(&self, only: Option<Kind>) -> bool {
        self.cfg.game().is_some()
            && KINDS.iter().any(|k| only.is_none_or(|o| o == *k) && self.cfg.dir(*k).is_some())
    }

    pub fn randomize(&mut self, ctx: &egui::Context, only: Option<Kind>) {
        if self.busy() {
            return;
        }
        let dirs: BTreeMap<Kind, PathBuf> = KINDS
            .into_iter()
            .filter(|k| only.is_none_or(|o| o == *k))
            .filter_map(|k| Some((k, self.cfg.dir(k)?.clone())))
            .collect();
        let Some(game) = self.cfg.game().cloned().filter(|_| !dirs.is_empty()) else {
            self.page = Page::Folders;
            return self.say(self.s().t("err_none"), Tone::Warn);
        };
        if let Page::Voices(k) = self.page
            && !dirs.contains_key(&k)
        {
            self.page = Page::Voices(*dirs.keys().next().unwrap());
        } else if self.page == Page::Folders {
            self.page = Page::Voices(*dirs.keys().next().unwrap());
        }
        let last = if self.picks.is_empty() { &self.replaced } else { &self.picks };
        let kept = last
            .iter()
            .map(|(k, picks)| {
                let mut picks = picks.clone();
                picks.retain(|slot, _| self.cfg.kept.contains(&Self::keep_key(*k, slot)));
                (*k, picks)
            })
            .collect();
        let opts = Options {
            excluded: KINDS
                .into_iter()
                .filter_map(|k| Some((k, self.cfg.excluded.get(k.key())?.clone())))
                .collect(),
            modes: self.cfg.slot_modes.clone(),
            balance: self.cfg.balance_genders,
            avoid_repeat: self.cfg.avoid_repeat_langs,
            mix: self.cfg.include_random,
            kept,
        };
        self.notice = None;
        self.spin = Some(Spin {
            kinds: dirs.keys().copied().collect(),
            start: ctx.input(|i| i.time),
            landing: None,
        });
        self.work(ctx, move || {
            hdi_core::randomize(&game, &dirs, &opts, &mut fastrand::Rng::new())
        });
    }

    fn work(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Outcome + Send + 'static) {
        let (tx, rx) = channel();
        self.worker = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
    }

    /// Pone `lang` en una sola ranura, al tiro y sin tocar las demás. Queda
    /// conservada, para que el próximo sorteo no la cambie.
    pub fn choose_lang(&mut self, ctx: &egui::Context, kind: Kind, slot: &str, lang: &str) {
        if self.drawing() {
            return;
        }
        // Sigue con la voz que ya le tocó, salvo que su menú ya no la permita.
        let voice = (kind == Kind::Helldiver).then(|| {
            let mode = self.cfg.slot_modes.get(slot).copied().unwrap_or_default();
            self.picks
                .get(&kind)
                .and_then(|p| p.get(slot)?.voice.clone())
                .filter(|v| mode.candidates(slot).contains(&v.as_str()))
                .unwrap_or_else(|| slot.to_string())
        });
        let pick = Pick { voice, lang: lang.to_string() };
        self.notice = None;
        self.spin = None;
        self.chosen.push_back((kind, slot.to_string(), pick));
        self.show_chosen();
        if !self.busy() {
            self.write_chosen(ctx);
        }
    }

    /// Lo elegido a mano se ve al tiro, sin esperar a que se escriba.
    fn show_chosen(&mut self) {
        for (kind, slot, pick) in &self.chosen {
            self.picks.entry(*kind).or_default().insert(slot.clone(), pick.clone());
        }
    }

    fn write_chosen(&mut self, ctx: &egui::Context) {
        let Some((kind, slot, pick)) = self.chosen.front().cloned() else { return };
        let (Some(game), Some(dir)) = (self.cfg.game().cloned(), self.cfg.dir(kind).cloned())
        else {
            self.chosen.clear();
            self.read_state();
            self.page = Page::Folders;
            return self.say(self.s().t("err_none"), Tone::Warn);
        };
        self.work(ctx, move || hdi_core::set_voice(&game, kind, &dir, &slot, &pick));
    }

    fn chosen_written(&mut self, ctx: &egui::Context, outcome: Outcome) {
        match outcome {
            Ok(picks) => {
                if let Some((kind, slot, _)) = self.chosen.pop_front() {
                    self.cfg.kept.insert(Self::keep_key(kind, &slot));
                    self.cfg.save();
                }
                self.picks = picks;
                self.replaced.clear();
                self.show_chosen();
                if self.chosen.is_empty() {
                    // se cambian varias seguidas: basta la línea de abajo
                    self.say(self.s().t("done"), Tone::Good);
                    self.notice.as_mut().unwrap().open = false;
                } else {
                    self.write_chosen(ctx);
                }
            }
            Err(e) => {
                // la pantalla vuelve a lo que de verdad está puesto
                self.chosen.clear();
                self.read_state();
                self.explain(&e);
            }
        }
    }

    pub fn undo(&mut self) {
        let Some(game) = self.cfg.game() else { return };
        match ledger::undo(game) {
            Ok(()) => {
                self.picks.clear();
                self.replaced.clear();
                // sin voces puestas no queda nada que conservar
                self.cfg.kept.clear();
                self.cfg.save();
                self.say(self.s().t("undone"), Tone::Good);
            }
            Err(e) => self.explain(&e),
        }
    }

    fn explain(&mut self, e: &anyhow::Error) {
        let s = self.s();
        let text = match e.downcast_ref::<Problem>() {
            Some(Problem::FilesInUse) => s.t("err_locked").to_string(),
            Some(Problem::BrokenMod(p)) => s.with("err_broken", &p.display().to_string()),
            Some(Problem::NothingToDraw) => s.t("err_none").to_string(),
            None => s.with("err_write", &format!("{e:#}")),
        };
        self.say(text, Tone::Bad);
    }

    /// Si la ficha número `i` de `kind` sigue girando; si ya frenó en este
    /// sorteo, hace cuántos segundos.
    pub fn reel(&self, kind: Kind, slot: &str, i: usize, now: f64) -> Reel {
        match &self.spin {
            Some(spin) if spin.kinds.contains(&kind) && !self.is_kept(kind, slot) => {
                match spin.landing.map(|t| now - t - i as f64 * LAND_STEP) {
                    Some(since) if since >= 0.0 => Reel::Landed(since as f32),
                    _ => Reel::Spinning((now - spin.start) as f32),
                }
            }
            _ => Reel::Still,
        }
    }

    pub fn play(&mut self) {
        let cmd = if cfg!(windows) { None } else { detect::play_command(&self.cfg.game_dir) };
        let opened = match cmd {
            // Steam puede quedar corriendo como hijo nuestro: el hilo lo espera
            // para no dejar un proceso zombi.
            Some(mut cmd) => cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|mut c| {
                std::thread::spawn(move || c.wait());
            }),
            None => open::that("steam://run/553850"),
        };
        if let Err(e) = opened {
            self.say(e.to_string(), Tone::Bad);
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if let Some(rx) = &self.worker
            && let Ok(outcome) = rx.try_recv()
        {
            self.done = Some(outcome);
            self.worker = None;
        }
        let spun = self.spin.as_ref().is_none_or(|s| now - s.start >= MIN_SPIN);
        if spun && let Some(outcome) = self.done.take() {
            match outcome {
                outcome if !self.chosen.is_empty() => self.chosen_written(ctx, outcome),
                Ok(picks) => {
                    self.picks.extend(picks);
                    self.replaced.clear();
                    if let Some(s) = &mut self.spin {
                        s.landing = Some(now);
                    }
                }
                Err(e) => {
                    self.spin = None;
                    self.explain(&e);
                }
            }
        }
        if let Some(Spin { landing, .. }) = &self.spin {
            // el aviso espera a que frene la última ficha para no taparlas
            if landing.is_some_and(|t| now - t > 11.0 * LAND_STEP + 1.0) {
                self.spin = None;
                self.say(self.s().t("done"), Tone::Good);
                if let Some(n) = &mut self.notice {
                    n.play = true;
                }
            }
            ctx.request_repaint();
        }
    }

    fn read_code(&mut self, ctx: &egui::Context) {
        let popup = self.notice.as_ref().is_some_and(|n| n.open);
        if popup || self.busy() || !self.ready(None) || egui::Popup::is_any_open(ctx) {
            return;
        }
        let pressed: Vec<Key> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, repeat: false, .. } => match key {
                        Key::W => Some(Key::ArrowUp),
                        Key::S => Some(Key::ArrowDown),
                        Key::A => Some(Key::ArrowLeft),
                        Key::D => Some(Key::ArrowRight),
                        k if CODE.contains(k) => Some(*k),
                        _ => None,
                    },
                    _ => None,
                })
                .collect()
        });
        for key in pressed {
            self.code_at = match key {
                k if k == CODE[self.code_at] => self.code_at + 1,
                k if k == CODE[0] => 1,
                _ => 0,
            };
            if self.code_at == CODE.len() {
                self.code_at = 0;
                self.randomize(ctx, None);
            }
        }
    }
}

pub enum Reel {
    Still,
    Spinning(f32),
    Landed(f32),
}

fn pick_folder(start: Option<&PathBuf>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new();
    if let Some(dir) = start {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_folder()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);
        self.read_code(&ctx);
        self.draw(ui);
    }
}
