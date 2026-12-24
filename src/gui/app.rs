//! Estado de la ventana y lo que hace cada botón. El dibujo está en `view`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Instant;

use eframe::egui::{self, Color32, Key};
use hdi_core::ledger::{self, State};
use hdi_core::{detect, draw, mods, Kind, Options, Picks, Problem, KINDS};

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
    pub color: Color32,
    pub at: Instant,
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
    pub notice: Option<Notice>,
    pub code_at: usize,
    spin: Option<Spin>,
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
            notice: None,
            code_at: 0,
            spin: None,
            worker: None,
            done: None,
        };
        if first_time {
            app.fill_folders();
        }
        match KINDS.into_iter().find(|k| app.cfg.dir(*k).is_some()) {
            Some(kind) if app.cfg.game().is_some() && !first_time => app.page = Page::Voices(kind),
            _ => app.page = Page::Folders,
        }
        app.read_state();
        app
    }

    pub fn s(&self) -> &'static Strings {
        i18n::get(&self.cfg.ui_lang)
    }

    pub fn say(&mut self, text: impl Into<String>, color: Color32) {
        self.notice = Some(Notice { text: text.into(), color, at: Instant::now() });
    }

    /// Muestra lo que está sonando ahora según la carpeta del juego.
    fn read_state(&mut self) {
        self.picks.clear();
        match self.cfg.game().map(|g| ledger::state(g)) {
            Some(State::Active(picks)) => self.picks = picks,
            Some(State::Replaced) => self.say(self.s().t("stale"), theme::YELLOW),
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
        self.cfg.save();
        self.read_state();
        let s = self.s();
        let mut all = vec![(s.t("folder_game"), self.cfg.game().is_some())];
        all.extend(KINDS.map(|k| (self.mod_name(k), self.cfg.dir(k).is_some())));
        let names = |found: bool| {
            let names: Vec<_> = all.iter().filter(|(_, ok)| *ok == found).map(|(n, _)| *n).collect();
            names.join(", ")
        };
        let (found, missing) = (names(true), names(false));
        if missing.is_empty() {
            self.say(s.t("auto_ok"), theme::GREEN);
        } else if found.is_empty() {
            self.say(s.t("auto_none"), theme::RED);
        } else {
            let text = s.t("auto_some").replace("{a}", &found).replace("{b}", &missing);
            self.say(text, theme::YELLOW);
        }
    }

    pub fn mod_name(&self, kind: Kind) -> &'static str {
        match kind {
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
            None => self.say(self.s().t("err_game"), theme::RED),
        }
    }

    /// Acepta la carpeta de cualquiera de los tres mods, o una que los
    /// contenga, y pone cada uno donde va.
    pub fn choose_mod(&mut self, kind: Kind) {
        let Some(dir) = pick_folder(self.cfg.dir(kind)) else { return };
        let found = mods::find_in(&dir, 2);
        if found.is_empty() {
            return self.say(self.s().t("err_mod"), theme::RED);
        }
        self.notice = None;
        for (k, dir) in found {
            *self.cfg.dir_mut(k) = dir;
        }
        self.cfg.save();
    }

    pub fn clear_mod(&mut self, kind: Kind) {
        *self.cfg.dir_mut(kind) = PathBuf::new();
        self.cfg.save();
    }

    // -- opciones --

    /// Idiomas que se pueden sortear: los del juego, más los doblajes de fans
    /// si el mod elegido los trae.
    pub fn langs(&self) -> Vec<&'static str> {
        let voice = draw::VOICES[0];
        let present = self
            .cfg
            .dir(Kind::Helldiver)
            .map(|d| mods::langs_in(&d.join(voice).join(voice)))
            .unwrap_or_default();
        VOICE_LANGS
            .into_iter()
            .filter(|l| !matches!(*l, "ru" | "ko") || present.iter().any(|p| p == l))
            .collect()
    }

    pub fn toggle_lang(&mut self, lang: &str, all: &[&str]) {
        let excluded = &mut self.cfg.excluded_langs;
        if !excluded.remove(lang) {
            // Los doblajes de fans no existen en Ship & Air ni Mission: tiene
            // que quedar al menos un idioma del juego.
            let left = all.iter().filter(|l| **l != lang && !matches!(**l, "ru" | "ko"));
            if left.filter(|l| !excluded.contains(**l)).count() == 0 {
                return self.say(self.s().t("last_lang"), theme::YELLOW);
            }
            excluded.insert(lang.to_string());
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
            return self.say(self.s().t("err_none"), theme::YELLOW);
        };
        if let Page::Voices(k) = self.page
            && !dirs.contains_key(&k)
        {
            self.page = Page::Voices(*dirs.keys().next().unwrap());
        } else if self.page == Page::Folders {
            self.page = Page::Voices(*dirs.keys().next().unwrap());
        }
        let kept = self
            .picks
            .iter()
            .map(|(k, picks)| {
                let mut picks = picks.clone();
                picks.retain(|slot, _| self.is_kept(*k, slot));
                (*k, picks)
            })
            .collect();
        let opts = Options {
            excluded: self.cfg.excluded_langs.clone(),
            modes: self.cfg.slot_modes.clone(),
            balance: self.cfg.balance_genders,
            avoid_repeat: self.cfg.avoid_repeat_langs,
            kept,
        };
        self.notice = None;
        self.spin = Some(Spin {
            kinds: dirs.keys().copied().collect(),
            start: ctx.input(|i| i.time),
            landing: None,
        });
        let (tx, rx) = channel();
        self.worker = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(hdi_core::randomize(&game, &dirs, &opts, &mut fastrand::Rng::new()));
            ctx.request_repaint();
        });
    }

    pub fn undo(&mut self) {
        let Some(game) = self.cfg.game() else { return };
        match ledger::undo(game) {
            Ok(()) => {
                self.picks.clear();
                self.say(self.s().t("undone"), theme::GREEN);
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
        self.say(text, theme::RED);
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
        if let Err(e) = open::that("steam://run/553850") {
            self.say(e.to_string(), theme::RED);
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
                Ok(picks) => {
                    self.picks.extend(picks);
                    if let Some(s) = &mut self.spin {
                        s.landing = Some(now);
                    }
                    self.say(self.s().t("done"), theme::GREEN);
                }
                Err(e) => {
                    self.spin = None;
                    self.explain(&e);
                }
            }
        }
        if let Some(Spin { landing, .. }) = &self.spin {
            if landing.is_some_and(|t| now - t > 11.0 * LAND_STEP + 1.0) {
                self.spin = None;
            }
            ctx.request_repaint();
        }
    }

    fn read_code(&mut self, ctx: &egui::Context) {
        if self.busy() || !self.ready(None) || egui::Popup::is_any_open(ctx) {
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
