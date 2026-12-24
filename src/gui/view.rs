//! Cómo se ve. Todo se ubica a mano sobre un rectángulo: arriba la barra, al
//! medio las fichas (o las carpetas) y abajo el tablero de lanzamiento.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, Key, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, UiBuilder,
};
use hdi_core::{draw, mods, Kind, VoiceMode, KINDS};

use super::app::{App, Page, Reel, CODE};
use super::i18n::{self, UI_LANGS, VOICE_LANGS};
use super::theme::{self, display, fit, text, BLUE, DEEP, LINE, MUTED, NAVY, WHITE, YELLOW};

const MARGIN: f32 = 24.0;
const HEADER: f32 = 72.0;
const DECK: f32 = 196.0;
const NOTICE: f32 = 40.0;

fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Botón dibujado a mano: rectángulo, texto centrado, foco visible.
struct Look {
    /// Espacio libre a cada lado del texto.
    pad: f32,
    fill: Color32,
    ink: Color32,
    line: Color32,
    font: egui::FontId,
}

fn button(ui: &mut Ui, rect: Rect, label: &str, look: Look, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let r = ui.interact(rect, ui.scope_id().with(("btn", rect.min.x as i32, rect.min.y as i32)), sense);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let hot = enabled && (r.hovered() || r.has_focus());
    let (mut fill, mut ink) = (look.fill, look.ink);
    if !enabled {
        (fill, ink) = (alpha(NAVY, 200), alpha(MUTED, 130));
    }
    let p = ui.painter();
    p.rect_filled(rect, 0.0, fill);
    let line = if hot { WHITE } else if enabled { look.line } else { BLUE };
    p.rect_stroke(rect, 0.0, Stroke::new(if hot { 2.0 } else { 1.0 }, line), StrokeKind::Inside);
    fit(p, rect.center(), Align2::CENTER_CENTER, label, look.font, ink, rect.width() - look.pad * 2.0);
    if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r }
}

fn quiet() -> Look {
    Look { pad: 8.0, fill: NAVY, ink: WHITE, line: LINE, font: text(16.0) }
}

fn loud(size: f32) -> Look {
    Look { pad: 8.0, fill: YELLOW, ink: DEEP, line: YELLOW, font: display(size) }
}

impl App {
    pub fn draw(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        let bg = &self.art.bg;
        let shade = Color32::from_rgb(70, 105, 190);
        ui.painter().image(bg.id(), full, theme::cover_uv(bg, full), shade);

        self.header(ui, Rect::from_min_size(full.min, vec2(full.width(), HEADER)));
        let body = Rect::from_min_max(
            pos2(full.left() + MARGIN, full.top() + HEADER + 18.0),
            pos2(full.right() - MARGIN, full.bottom() - DECK - NOTICE),
        );
        match self.page {
            Page::Folders => {
                let body = body.with_max_y(full.bottom() - NOTICE - 18.0);
                self.folders(ui, body);
                self.notice_bar(ui, Rect::from_min_max(
                    pos2(body.left(), full.bottom() - NOTICE - 8.0),
                    pos2(body.right(), full.bottom() - 8.0),
                ));
            }
            Page::Voices(kind) => {
                self.voices(ui, body, kind);
                let deck = Rect::from_min_max(pos2(full.left(), full.bottom() - DECK), full.max);
                self.notice_bar(ui, Rect::from_min_max(
                    pos2(body.left(), deck.top() - NOTICE),
                    pos2(body.right(), deck.top()),
                ));
                self.deck(ui, deck, kind);
            }
        }
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect) {
        let s = self.s();
        ui.painter().rect_filled(rect, 0.0, DEEP);
        let p = ui.painter().clone();
        let left = pos2(rect.left() + MARGIN, rect.center().y);
        let name = p.text(left, Align2::LEFT_CENTER, "INTERNATIONAL", display(38.0), YELLOW);

        // pestañas: ocupan todo el alto, la activa es un bloque amarillo
        let mut x = name.right() + 32.0;
        let wide = |label: &str| p.layout_no_wrap(label.into(), display(24.0), WHITE).size().x;
        let labels = KINDS.map(|k| s.tab(k).to_uppercase());
        let total: f32 = labels.iter().map(|l| wide(l) + 36.0).sum();
        let room = rect.right() - MARGIN - 302.0 - 16.0 - x;
        let font = display(24.0 * (room / total).min(1.0));
        for (kind, label) in KINDS.into_iter().zip(labels) {
            let w = (wide(&label) + 36.0) * (room / total).min(1.0);
            let tab = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
            x += w;
            let r = ui
                .interact(tab, ui.scope_id().with(("tab", kind.key())), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            let active = self.page == Page::Voices(kind);
            let ink = if active {
                p.rect_filled(tab, 0.0, YELLOW);
                DEEP
            } else if r.hovered() || r.has_focus() {
                p.rect_filled(tab, 0.0, BLUE);
                WHITE
            } else {
                MUTED
            };
            p.text(tab.center(), Align2::CENTER_CENTER, &label, font.clone(), ink);
            if r.clicked() {
                self.page = Page::Voices(kind);
            }
        }

        let row = rect.shrink2(vec2(MARGIN, 18.0));
        let combo = Rect::from_min_max(pos2(row.right() - 170.0, row.top()), row.max);
        let folders = Rect::from_min_size(combo.left_top() - vec2(132.0, 0.0), vec2(120.0, 36.0));
        let look = if self.page == Page::Folders { loud(20.0) } else { quiet() };
        if button(ui, folders, s.t("folders"), look, true).clicked() {
            self.page = Page::Folders;
            self.notice = None;
        }
        let current = self.cfg.ui_lang.clone();
        let mut chosen = None;
        ui.scope_builder(UiBuilder::new().max_rect(combo), |ui| {
            ui.spacing_mut().interact_size.y = combo.height();
            egui::ComboBox::from_id_salt("ui_lang")
                .width(combo.width())
                .height(420.0)
                .selected_text(&i18n::get(&current).endonym)
                .show_ui(ui, |ui| {
                    for lang in UI_LANGS {
                        if ui.selectable_label(lang == current, &i18n::get(lang).endonym).clicked() {
                            chosen = Some(lang);
                        }
                    }
                })
                .response
                .on_hover_text(s.t("ui_lang"));
        });
        if let Some(lang) = chosen {
            self.set_ui_lang(ui.ctx(), lang);
        }
    }

    fn notice_bar(&self, ui: &mut Ui, rect: Rect) {
        let c = rect.left_center();
        let p = ui.painter();
        if let Some(n) = &self.notice {
            p.rect_filled(Rect::from_center_size(c + vec2(5.0, 0.0), vec2(10.0, 18.0)), 0.0, n.color);
            fit(p, c + vec2(20.0, 0.0), Align2::LEFT_CENTER, &n.text, text(17.0), WHITE, rect.width() - 20.0);
        } else {
            fit(p, c, Align2::LEFT_CENTER, self.s().t("redeploy"), text(15.0), MUTED, rect.width());
        }
    }

    // -- fichas --

    fn voices(&mut self, ui: &mut Ui, body: Rect, kind: Kind) {
        let Some(dir) = self.cfg.dir(kind).cloned() else {
            return self.missing(ui, body, kind);
        };
        let slots: Vec<String> = match kind {
            Kind::Helldiver => draw::VOICES.map(String::from).into(),
            Kind::Ship => ordered(&dir, &["eagle", "pelican", "buzzard", "shipcomputer", "control",
                                          "democracy", "shipmaster", "engineer"]),
            Kind::Mission => ordered(&dir, &["seaf_leader_m", "seaf_medic_m", "seaf_specialist_m",
                                             "seaf_trooper_m", "civilian_m", "seaf_leader_f",
                                             "seaf_medic_f", "seaf_specialist_f", "seaf_trooper_f",
                                             "civilian_f"]),
        };
        let cols = match kind {
            Kind::Helldiver | Kind::Ship => 4,
            Kind::Mission => 5,
        };
        let rows = slots.len().div_ceil(cols).max(1);
        let gap = 14.0;
        let w = (body.width() - gap * (cols - 1) as f32) / cols as f32;
        let h = (body.height() - gap * (rows - 1) as f32) / rows as f32;
        for (i, slot) in slots.iter().enumerate() {
            let at = vec2((i % cols) as f32 * (w + gap), (i / cols) as f32 * (h + gap));
            self.card(ui, Rect::from_min_size(body.min + at, vec2(w, h)), kind, slot, i);
        }
    }

    fn missing(&mut self, ui: &mut Ui, body: Rect, kind: Kind) {
        let s = self.s();
        let c = body.center();
        let p = ui.painter();
        fit(p, c - vec2(0.0, 60.0), Align2::CENTER_CENTER, &s.tab(kind).to_uppercase(),
            display(52.0), WHITE, body.width());
        fit(p, c - vec2(0.0, 14.0), Align2::CENTER_CENTER, s.t("missing_mod"), text(18.0), MUTED,
            body.width());
        let r = Rect::from_center_size(c + vec2(0.0, 36.0), vec2(220.0, 44.0));
        if button(ui, r, s.t("choose"), loud(24.0), true).clicked() {
            self.choose_mod(kind);
        }
    }

    fn card(&mut self, ui: &mut Ui, rect: Rect, kind: Kind, slot: &str, i: usize) {
        let s = self.s();
        let now = ui.input(|i| i.time);
        let big = kind == Kind::Helldiver;
        let pick = self.picks.get(&kind).and_then(|p| p.get(slot)).cloned();
        let reel = self.reel(kind, slot, i, now);
        let kept = self.is_kept(kind, slot);
        let foot = if big { 178.0 } else { 62.0 };
        let scene = rect.with_max_y(rect.bottom() - foot);
        let p = ui.painter_at(rect);

        // fondo: la bandera del idioma que tocó, o el rodillo girando
        p.rect_filled(rect, 0.0, NAVY);
        let phase = i as f32 * 1.7;
        let clip = ui.painter_at(scene);
        match (&reel, &pick) {
            (Reel::Spinning(t), _) => {
                let turn = t * 9.0 + i as f32 * 2.3;
                for k in 0..2 {
                    let lang = VOICE_LANGS[(turn as usize + k + i * 3) % 9];
                    let y = (turn.fract() - k as f32) * scene.height();
                    if let Some(tex) = self.art.flag(lang) {
                        theme::flag(&clip, tex, scene.translate(vec2(0.0, y)), phase, 0.85);
                    }
                }
            }
            (_, Some(pick)) => {
                if let Some(tex) = self.art.flag(&pick.lang) {
                    theme::flag(&clip, tex, scene, phase, 1.0);
                }
            }
            _ => theme::fade(&clip, scene, BLUE, NAVY),
        }

        // personaje
        let figure = match (kind, slot) {
            (Kind::Helldiver, "male1") => Some((&self.art.hd_side, false, 1.02)),
            (Kind::Helldiver, "purist") => Some((&self.art.hd_front, false, 1.0)),
            (Kind::Helldiver, "female1") => Some((&self.art.hd_front, true, 1.0)),
            (Kind::Helldiver, _) => Some((&self.art.hd_side, true, 1.02)),
            (Kind::Mission, slot) if slot.starts_with("seaf") => {
                let tex = if slot.ends_with("_f") { &self.art.seaf_f } else { &self.art.seaf_m };
                Some((tex, false, 0.92))
            }
            _ => None,
        };
        if let Some((tex, flip, scale)) = figure {
            let h = (scene.height() * scale).min(scene.width() * 0.9);
            let size = vec2(tex.resolution_vec2().x / tex.resolution_vec2().y * h, h);
            // los SEAF vienen cortados por un lado: ese lado va pegado al borde
            let x = match slot.rsplit_once('_') {
                Some((_, "m")) => scene.right() - size.x / 2.0,
                Some((_, "f")) => scene.left() + size.x / 2.0,
                _ => scene.center().x,
            };
            let at = pos2(x, scene.bottom() - h / 2.0);
            let uv = if flip {
                Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0))
            } else {
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
            };
            // sin sortear, en silueta
            let tint = if pick.is_some() || matches!(reel, Reel::Spinning(_)) {
                Color32::WHITE
            } else {
                Color32::from_gray(110)
            };
            clip.image(tex.id(), Rect::from_center_size(at, size), uv, tint);
        }

        // pie con los textos
        let foot_rect = rect.with_min_y(scene.bottom());
        p.rect_filled(foot_rect, 0.0, if big { DEEP } else { alpha(DEEP, 235) });
        let x = rect.left() + 14.0;
        let w = rect.width() - 28.0;
        let who = if big { s.voice(slot) } else { s.npc(slot) };
        let spinning = matches!(reel, Reel::Spinning(_));
        let lang = match &pick {
            _ if spinning => "…",
            Some(pick) => s.lang(&pick.lang),
            None => s.t("not_drawn"),
        };
        let lang_ink = if pick.is_some() && !spinning { YELLOW } else { MUTED };
        if big {
            fit(&p, pos2(x, foot_rect.top() + 12.0), Align2::LEFT_TOP, &who, text(17.0), WHITE, w);
            fit(&p, pos2(x, foot_rect.top() + 54.0), Align2::LEFT_CENTER, &lang.to_uppercase(),
                display(34.0), lang_ink, w);
            if let Some(voice) = pick.as_ref().and_then(|p| p.voice.as_ref()).filter(|_| !spinning) {
                let line = s.with("sounds_like", &s.voice(voice));
                fit(&p, pos2(x, foot_rect.top() + 76.0), Align2::LEFT_TOP, &line, text(16.0), MUTED, w);
            }
            let row = Rect::from_min_size(pos2(x, rect.bottom() - 74.0), vec2(w, 30.0));
            self.mode_menu(ui, row, slot);
        } else {
            fit(&p, pos2(x, foot_rect.top() + 9.0), Align2::LEFT_TOP, &who, text(16.0), WHITE, w);
            fit(&p, pos2(x, foot_rect.bottom() - 17.0), Align2::LEFT_CENTER, &lang.to_uppercase(),
                display(23.0), lang_ink, w);
        }
        if pick.is_some() && !spinning {
            let label = s.t(if kept { "kept" } else { "keep" });
            let r = if big {
                Rect::from_min_size(pos2(x, rect.bottom() - 36.0), vec2(w, 28.0))
            } else {
                Rect::from_min_size(rect.right_top() + vec2(-38.0, 8.0), vec2(30.0, 30.0))
            };
            if keep_button(ui, r, label, kept, big, (kind.key(), slot))
                .on_hover_text(s.t("keep_tip"))
                .clicked()
            {
                self.toggle_keep(kind, slot);
            }
        }

        // marco: amarillo si está conservada, destello al frenar
        let p = ui.painter();
        let flash = match reel {
            Reel::Landed(t) => (1.0 - t / 0.5).max(0.0),
            _ => 0.0,
        };
        if flash > 0.0 {
            p.rect_filled(rect, 0.0, alpha(WHITE, (flash * 170.0) as u8));
        }
        let (width, color) = if kept { (3.0, YELLOW) } else { (1.0, LINE) };
        p.rect_stroke(rect, 0.0, Stroke::new(width, color), StrokeKind::Inside);
    }

    fn mode_menu(&mut self, ui: &mut Ui, rect: Rect, slot: &str) {
        let s = self.s();
        let modes = [
            (VoiceMode::Any, "mode_any"),
            (VoiceMode::Gender, "mode_gender"),
            (VoiceMode::Own, "mode_own"),
        ];
        let mut mode = self.cfg.slot_modes.get(slot).copied().unwrap_or_default();
        let before = mode;
        let label = modes.iter().find(|(m, _)| *m == mode).unwrap().1;
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.spacing_mut().interact_size.y = rect.height();
            egui::ComboBox::from_id_salt(("mode", slot))
                .width(rect.width())
                .selected_text(s.t(label))
                .show_ui(ui, |ui| {
                    for (m, key) in modes {
                        ui.selectable_value(&mut mode, m, s.t(key));
                    }
                })
                .response
                .on_hover_text(s.t("mode_tip"));
        });
        if mode != before {
            self.cfg.slot_modes.insert(slot.to_string(), mode);
            self.cfg.save();
        }
    }

    // -- tablero --

    fn deck(&mut self, ui: &mut Ui, rect: Rect, kind: Kind) {
        let s = self.s();
        ui.painter().rect_filled(rect, 0.0, DEEP);
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, LINE));
        let inner = rect.shrink2(vec2(MARGIN, 18.0));
        let launch_w = (inner.width() * 0.37).clamp(350.0, 460.0);
        let left = inner.with_max_x(inner.right() - launch_w - 32.0);
        let right = inner.with_min_x(inner.right() - launch_w);

        // idiomas
        let p = ui.painter().clone();
        let title = p.text(left.left_top(), Align2::LEFT_TOP, s.t("langs_title"), text(18.0), WHITE);
        fit(&p, pos2(title.right() + 14.0, title.center().y), Align2::LEFT_CENTER,
            s.t("langs_hint"), text(15.0), MUTED, left.right() - title.right() - 14.0);
        let langs = self.langs();
        let gap = 8.0;
        let w = ((left.width() - gap * (langs.len() - 1) as f32) / langs.len() as f32).min(72.0);
        for (i, lang) in langs.iter().enumerate() {
            let r = Rect::from_min_size(
                left.min + vec2(i as f32 * (w + gap), 32.0),
                vec2(w, w * 0.72),
            );
            if self.flag_toggle(ui, r, lang) {
                self.toggle_lang(lang, &langs);
            }
        }

        // interruptores
        let y = left.top() + 32.0 + w * 0.72 + 18.0;
        let row = Rect::from_min_max(pos2(left.left(), y), left.max);
        let mut changed = false;
        ui.scope_builder(UiBuilder::new().max_rect(row), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 26.0;
                changed |= switch(ui, &mut self.cfg.avoid_repeat_langs, s.t("no_repeat"));
                if kind == Kind::Helldiver {
                    changed |= switch(ui, &mut self.cfg.balance_genders, s.t("balance"));
                }
            });
        });
        if changed {
            self.cfg.save();
        }

        self.launch(ui, right, kind);
    }

    fn flag_toggle(&self, ui: &mut Ui, r: Rect, lang: &str) -> bool {
        let s = self.s();
        let on = !self.cfg.excluded_langs.contains(lang);
        let resp = ui
            .interact(r, ui.scope_id().with(("flag", lang)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(s.lang(lang));
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, s.lang(lang))
        });
        let hot = resp.hovered() || resp.has_focus();
        let p = ui.painter();
        if let Some(tex) = self.art.flag(lang) {
            let tint = Color32::from_gray(if on { 255 } else { 60 });
            p.image(tex.id(), r, theme::cover_uv(tex, r), tint);
        }
        if !on {
            p.line_segment([r.left_bottom(), r.right_top()], Stroke::new(3.0, theme::RED));
        }
        let line = if hot { Stroke::new(3.0, YELLOW) } else { Stroke::new(1.0, LINE) };
        p.rect_stroke(r, 0.0, line, StrokeKind::Outside);
        resp.clicked()
    }

    fn launch(&mut self, ui: &mut Ui, rect: Rect, kind: Kind) {
        let s = self.s();
        let busy = self.busy();
        let ready = self.ready(None);
        let ctx = ui.ctx().clone();

        let main = Rect::from_min_size(rect.min, vec2(rect.width(), 70.0));
        let label = s.t(if busy { "going" } else { "go_all" }).to_uppercase();
        if button(ui, main, &label, Look { pad: 56.0, ..loud(38.0) }, ready && !busy).clicked() {
            self.randomize(&ctx, None);
        }
        if ready && !busy {
            theme::hazard(ui.painter(), main.with_max_x(main.left() + 44.0), 1.0);
            theme::hazard(ui.painter(), main.with_min_x(main.right() - 44.0), -1.0);
        }

        // el código, como en el brazalete
        let y = main.bottom() + 24.0;
        let p = ui.painter();
        let dirs = |k: &Key| match k {
            Key::ArrowUp => vec2(0.0, -1.0),
            Key::ArrowDown => vec2(0.0, 1.0),
            Key::ArrowLeft => vec2(-1.0, 0.0),
            _ => vec2(1.0, 0.0),
        };
        for (i, key) in CODE.iter().enumerate() {
            let c: Pos2 = pos2(rect.left() + 12.0 + i as f32 * 30.0, y);
            let color = if busy || i < self.code_at { YELLOW } else { LINE };
            theme::arrow(p, c, 22.0, dirs(key), color);
        }
        let x = rect.left() + 164.0;
        fit(p, pos2(x, y), Align2::LEFT_CENTER, s.t("code"), text(15.0), MUTED, rect.right() - x);

        let row = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 36.0), rect.max);
        let n = if cfg!(windows) { 3.0 } else { 2.0 };
        let w = (row.width() - 10.0 * (n - 1.0)) / n;
        let cell = |i: f32| Rect::from_min_size(row.min + vec2(i * (w + 10.0), 0.0), vec2(w, 36.0));
        let only = s.with("go_one", s.tab(kind));
        if button(ui, cell(0.0), &only, quiet(), self.ready(Some(kind)) && !busy).clicked() {
            self.randomize(&ctx, Some(kind));
        }
        let drawn = !self.picks.is_empty();
        if button(ui, cell(1.0), s.t("undo"), quiet(), drawn && !busy).clicked() {
            self.undo();
        }
        if cfg!(windows) && button(ui, cell(2.0), s.t("play"), quiet(), !busy).clicked() {
            self.play();
        }
    }

    // -- carpetas --

    fn folders(&mut self, ui: &mut Ui, body: Rect) {
        let s = self.s();
        let body = Rect::from_center_size(body.center(), vec2(body.width().min(960.0), body.height()));
        let p = ui.painter();
        fit(p, body.left_top() + vec2(0.0, 26.0), Align2::LEFT_CENTER, &s.t("setup_title").to_uppercase(),
            display(46.0), WHITE, body.width() - 260.0);
        fit(p, body.left_top() + vec2(0.0, 68.0), Align2::LEFT_CENTER, s.t("setup_sub"), text(17.0),
            MUTED, body.width());
        let auto = Rect::from_min_size(pos2(body.right() - 240.0, body.top() + 6.0), vec2(240.0, 40.0));
        if button(ui, auto, s.t("auto"), quiet(), true).clicked() {
            self.auto_find();
        }

        let top = body.top() + 96.0;
        let h = ((body.bottom() - top - 64.0 - 36.0) / 4.0).min(96.0);
        for i in 0..4usize {
            let row = Rect::from_min_size(
                pos2(body.left(), top + i as f32 * (h + 12.0)),
                vec2(body.width(), h),
            );
            self.folder_row(ui, row, i.checked_sub(1).map(|k| KINDS[k]));
        }
        let go = Rect::from_min_size(
            pos2(body.right() - 240.0, top + 4.0 * (h + 12.0) + 6.0),
            vec2(240.0, 50.0),
        );
        if button(ui, go, &s.t("back").to_uppercase(), loud(28.0), self.ready(None)).clicked() {
            let kind = KINDS.into_iter().find(|k| self.cfg.dir(*k).is_some());
            self.page = Page::Voices(kind.unwrap_or(Kind::Helldiver));
            self.cfg.save();
        }
    }

    /// `None` es la carpeta del juego.
    fn folder_row(&mut self, ui: &mut Ui, row: Rect, kind: Option<Kind>) {
        let s = self.s();
        let (name, hint, dir) = match kind {
            None => (s.t("folder_game"), "hint_game", self.cfg.game()),
            Some(k @ Kind::Helldiver) => ("Helldivers International", "hint_hd", self.cfg.dir(k)),
            Some(k @ Kind::Ship) => (s.tab(k), "hint_ship", self.cfg.dir(k)),
            Some(k @ Kind::Mission) => (s.tab(k), "hint_mission", self.cfg.dir(k)),
        };
        let dir = dir.map(|d| d.display().to_string());
        let ok = dir.is_some();
        let p = ui.painter();
        p.rect_filled(row, 0.0, alpha(DEEP, 225));
        let mark = Rect::from_min_size(row.min, vec2(8.0, row.height()));
        let missing = if kind.is_none() { theme::RED } else { BLUE };
        p.rect_filled(mark, 0.0, if ok { theme::GREEN } else { missing });
        let x = row.left() + 26.0;
        let y = row.center().y;
        let buttons = 250.0;
        let w = row.width() - 26.0 - buttons - 20.0;
        let title = fit(p, pos2(x, y - 15.0), Align2::LEFT_CENTER, name, display(26.0), WHITE, w);
        match &dir {
            Some(dir) => {
                fit(p, pos2(x, y + 15.0), Align2::LEFT_CENTER, dir, text(15.0), MUTED, w);
                let c = title.right_center() + vec2(20.0, 0.0);
                let tick = vec![c + vec2(-6.0, 0.0), c + vec2(-1.0, 5.0), c + vec2(7.0, -6.0)];
                p.add(Shape::line(tick, Stroke::new(3.0, theme::GREEN)));
            }
            None => {
                let need = s.t(if kind.is_none() { "required" } else { "optional" });
                let line = format!("{need}: {}", s.t(hint));
                fit(p, pos2(x, y + 15.0), Align2::LEFT_CENTER, &line, text(15.0), MUTED, w);
            }
        }
        let choose = Rect::from_center_size(pos2(row.right() - 76.0, y), vec2(120.0, 38.0));
        if button(ui, choose, s.t("choose"), quiet(), true).clicked() {
            match kind {
                None => self.choose_game(),
                Some(k) => self.choose_mod(k),
            }
        }
        if let (Some(k), true) = (kind, ok) {
            let clear = choose.translate(vec2(-130.0, 0.0)).with_min_x(choose.left() - 112.0);
            let clear = clear.with_max_x(choose.left() - 10.0);
            if button(ui, clear, s.t("clear"), quiet(), true).clicked() {
                self.clear_mod(k);
            }
        }
    }
}

/// Las ranuras que trae el mod, en el orden pedido; las que no conozcamos (un
/// mod más nuevo) van al final.
fn ordered(dir: &std::path::Path, order: &[&str]) -> Vec<String> {
    let mut slots: Vec<String> = mods::npc_slots(dir).into_keys().collect();
    slots.sort_by_key(|s| order.iter().position(|o| o == s).unwrap_or(order.len()));
    slots
}

fn keep_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    kept: bool,
    with_text: bool,
    id: (&str, &str),
) -> Response {
    let r = ui
        .interact(rect, ui.scope_id().with(("keep", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, kept, label));
    let hot = r.hovered() || r.has_focus();
    let (fill, ink) = if kept { (YELLOW, DEEP) } else { (alpha(NAVY, 235), WHITE) };
    let p = ui.painter();
    p.rect_filled(rect, 0.0, fill);
    let line = Stroke::new(if hot { 2.0 } else { 1.0 }, if hot { YELLOW } else { LINE });
    p.rect_stroke(rect, 0.0, line, StrokeKind::Inside);
    if with_text {
        let wide = p.layout_no_wrap(label.into(), text(16.0), ink).size().x;
        let start = rect.center().x - (wide + 20.0) / 2.0;
        theme::padlock(p, pos2(start + 6.0, rect.center().y), kept, ink);
        p.text(pos2(start + 20.0, rect.center().y), Align2::LEFT_CENTER, label, text(16.0), ink);
    } else {
        theme::padlock(p, rect.center(), kept, ink);
    }
    r
}

fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> bool {
    let galley = ui.painter().layout_no_wrap(label.into(), text(16.0), WHITE);
    let (rect, r) =
        ui.allocate_exact_size(vec2(galley.size().x + 52.0, 28.0), Sense::click());
    if r.clicked() {
        *on = !*on;
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *on, label));
    let t = ui.ctx().animate_bool(r.id, *on);
    let track = Rect::from_min_size(pos2(rect.left(), rect.center().y - 10.0), vec2(42.0, 20.0));
    let p = ui.painter();
    p.rect_filled(track, 0.0, if *on { YELLOW } else { NAVY });
    let hot = r.hovered() || r.has_focus();
    p.rect_stroke(track, 0.0, Stroke::new(1.0, if hot { WHITE } else { LINE }), StrokeKind::Inside);
    let knob = pos2(egui::lerp(track.left() + 11.0..=track.right() - 11.0, t), track.center().y);
    p.rect_filled(Rect::from_center_size(knob, vec2(14.0, 12.0)), 0.0, if *on { DEEP } else { MUTED });
    p.galley(pos2(rect.left() + 52.0, rect.center().y - galley.size().y / 2.0), galley, WHITE);
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
