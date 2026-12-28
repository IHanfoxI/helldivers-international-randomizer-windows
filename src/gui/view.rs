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

/// Aspecto de un botón: una placa con luz arriba y un canto abajo que se
/// hunde al apretarla.
struct Look {
    /// Espacio libre a cada lado del texto.
    pad: f32,
    top: Color32,
    bottom: Color32,
    lip: Color32,
    line: Color32,
    ink: Color32,
    font: egui::FontId,
}

fn quiet() -> Look {
    Look {
        pad: 10.0,
        top: Color32::from_rgb(44, 82, 146),
        bottom: Color32::from_rgb(22, 47, 94),
        lip: Color32::from_rgb(9, 23, 50),
        line: Color32::from_rgb(86, 130, 200),
        ink: WHITE,
        font: text(16.0),
    }
}

fn loud(size: f32) -> Look {
    Look {
        pad: 10.0,
        top: Color32::from_rgb(255, 241, 92),
        bottom: Color32::from_rgb(250, 208, 0),
        lip: Color32::from_rgb(146, 112, 0),
        line: Color32::from_rgb(255, 248, 176),
        ink: DEEP,
        font: display(size),
    }
}

const LIP: f32 = 4.0;

/// Pinta la placa y devuelve su cara, donde va el contenido.
fn key_face(ui: &Ui, rect: Rect, r: &Response, look: &Look, enabled: bool) -> Rect {
    let p = ui.painter();
    let cut = theme::CUT.min(rect.height() * 0.28);
    let face = rect.with_max_y(rect.bottom() - LIP);
    if !enabled {
        // apagado: hundido, sin canto ni luz
        let fill = Color32::from_rgb(14, 30, 60);
        theme::plate(p, face, cut, fill, fill, Stroke::new(1.0, alpha(LINE, 70)));
        return face;
    }
    let hot = ui.ctx().animate_bool_with_time(r.id.with("hot"), r.hovered() || r.has_focus(), 0.1);
    let down = if r.is_pointer_button_down_on() { LIP - 1.0 } else { 0.0 };
    theme::shadow(p, rect, 3, 10, 110);
    theme::plate(p, rect.with_min_y(face.top() + LIP), cut, look.lip, look.lip, Stroke::NONE);
    let face = face.translate(vec2(0.0, down));
    let lit = |c| theme::mix(c, WHITE, 0.16 * hot);
    let line = theme::mix(look.line, WHITE, hot);
    theme::plate(p, face, cut, lit(look.top), lit(look.bottom), Stroke::new(1.0 + hot, line));
    face
}

fn button(ui: &mut Ui, rect: Rect, label: &str, look: Look, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let id = ui.scope_id().with(("btn", rect.min.x as i32, rect.min.y as i32));
    let r = ui.interact(rect, id, sense);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let face = key_face(ui, rect, &r, &look, enabled);
    let ink = if enabled { look.ink } else { alpha(MUTED, 110) };
    let width = rect.width() - look.pad * 2.0;
    fit(ui.painter(), face.center(), Align2::CENTER_CENTER, label, look.font, ink, width);
    if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r }
}

/// Lista desplegable con el mismo aspecto que los botones. Cada opción lleva
/// una bandera si `flag` la da. Devuelve la elegida si cambió.
fn dropdown(
    ui: &mut Ui,
    rect: Rect,
    salt: &str,
    tip: &str,
    options: &[(&str, Option<&egui::TextureHandle>)],
    current: usize,
) -> Option<usize> {
    let r = ui.interact(rect, ui.scope_id().with(("drop", salt)), Sense::click());
    let label = options[current].0;
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
    let face = key_face(ui, rect, &r, &quiet(), true);
    let p = ui.painter();
    let mut x = face.left() + 14.0;
    if let Some(tex) = options[current].1 {
        small_flag(p, tex, x, face.center().y);
        x += 36.0;
    }
    let room = face.right() - 34.0 - x;
    fit(p, pos2(x, face.center().y), Align2::LEFT_CENTER, label, text(16.0), WHITE, room);
    let c = pos2(face.right() - 18.0, face.center().y);
    let up = if open { -1.0 } else { 1.0 };
    let tick = vec![c + vec2(-5.0, -2.5 * up), c + vec2(0.0, 2.5 * up), c + vec2(5.0, -2.5 * up)];
    p.add(Shape::line(tick, Stroke::new(2.0, YELLOW)));

    menu(r, tip, options, Some(current))
}

/// Banderita de una opción.
fn small_flag(p: &egui::Painter, tex: &egui::TextureHandle, x: f32, y: f32) {
    let f = Rect::from_center_size(pos2(x + 13.0, y), vec2(26.0, 18.0));
    p.image(tex.id(), f, theme::cover_uv(tex, f), Color32::WHITE);
}

/// Una opción de una lista desplegable. `spare` es lo que se deja libre a la
/// derecha del texto.
fn option_row(
    ui: &mut Ui,
    wide: f32,
    label: &str,
    tex: Option<&egui::TextureHandle>,
    current: bool,
    spare: f32,
) -> (Rect, Response) {
    let size = vec2(ui.available_width().max(wide - 16.0), 32.0);
    let (row, o) = ui.allocate_exact_size(size, Sense::click());
    o.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, current, label));
    let p = ui.painter();
    let ink = if current {
        p.rect_filled(row, 0.0, YELLOW);
        DEEP
    } else {
        if o.contains_pointer() || o.has_focus() {
            p.rect_filled(row, 0.0, BLUE);
        }
        WHITE
    };
    let mut x = row.left() + 10.0;
    if let Some(tex) = tex {
        small_flag(p, tex, x, row.center().y);
        x += 36.0;
    }
    let room = row.right() - 8.0 - spare - x;
    fit(p, pos2(x, row.center().y), Align2::LEFT_CENTER, label, text(16.0), ink, room);
    (row, o)
}

/// La lista que se abre al hacer clic en `r`.
fn menu(
    r: Response,
    tip: &str,
    options: &[(&str, Option<&egui::TextureHandle>)],
    current: Option<usize>,
) -> Option<usize> {
    let open = egui::Popup::is_id_open(&r.ctx, egui::Popup::default_response_id(&r));
    let wide = r.rect.width();
    let mut chosen = None;
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
    egui::Popup::menu(&r).width(wide).gap(4.0).show(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (i, (label, tex)) in options.iter().enumerate() {
            let (_, o) = option_row(ui, wide, label, *tex, Some(i) == current, 0.0);
            if o.clicked() {
                chosen = Some(i);
            }
        }
    });
    if !open {
        r.on_hover_text(tip);
    }
    chosen.filter(|c| Some(*c) != current)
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
        self.popup(ui);
    }

    /// El aviso como ventana emergente, para que nadie se lo pierda. Se cierra
    /// con el botón, Enter, Esc o un clic afuera.
    fn popup(&mut self, ui: &mut Ui) {
        const PAD: f32 = 28.0;
        const ROW: f32 = 32.0;
        let s = self.s();
        let Some(n) = self.notice.as_mut().filter(|n| n.open) else { return };
        let color = n.tone.color();
        let width = 480.0;
        let body = ui.painter().layout(n.text.clone(), text(18.0), WHITE, width - PAD * 2.0);
        let list = n.found.len() as f32 * ROW + if n.found.is_empty() { 0.0 } else { 14.0 };
        let size = vec2(width, 84.0 + list + body.size().y + 26.0 + 48.0 + PAD);

        let modal = egui::Modal::new(egui::Id::unique("notice"))
            .backdrop_color(Color32::from_black_alpha(170))
            .frame(egui::Frame::NONE);
        let shown = modal.show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let p = ui.painter();
            theme::shadow(p, rect, 10, 40, 200);
            theme::plate(p, rect, 20.0, NAVY, DEEP, Stroke::new(1.5, color));
            let head = Rect::from_min_size(rect.min + vec2(PAD, 28.0), vec2(8.0, 34.0));
            p.rect_filled(head, 0.0, color);
            let title = s.t(n.tone.title()).to_uppercase();
            fit(p, head.right_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, &title, display(38.0),
                color, width - PAD * 2.0 - 22.0);

            let mut y = rect.top() + 84.0;
            for (name, ok) in &n.found {
                let c = pos2(rect.left() + PAD + 10.0, y + ROW / 2.0);
                let (ink, line) = if *ok { (theme::GREEN, WHITE) } else { (theme::RED, MUTED) };
                let stroke = Stroke::new(3.0, ink);
                if *ok {
                    let tick = [vec2(-7.0, 0.0), vec2(-2.0, 5.0), vec2(7.0, -6.0)];
                    p.add(Shape::line(tick.map(|v| c + v).into(), stroke));
                } else {
                    p.line_segment([c - vec2(5.0, 5.0), c + vec2(5.0, 5.0)], stroke);
                    p.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
                }
                fit(p, c + vec2(24.0, 0.0), Align2::LEFT_CENTER, name, text(18.0), line,
                    width - PAD * 2.0 - 34.0);
                y += ROW;
            }
            y = rect.top() + 84.0 + list;
            p.galley(pos2(rect.left() + PAD, y), body.clone(), WHITE);

            let foot = Rect::from_min_max(
                pos2(rect.left() + PAD, rect.bottom() - PAD - 48.0),
                pos2(rect.right() - PAD, rect.bottom() - PAD),
            );
            let half = (foot.width() - 12.0) / 2.0;
            let ok = button(ui, foot.with_min_x(foot.right() - half), &s.t("got_it").to_uppercase(),
                loud(24.0), true);
            if ui.memory(|m| m.focused().is_none()) {
                ok.request_focus();
            }
            ok.clicked()
        });
        if shown.inner || shown.should_close() {
            n.open = false;
        }
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect) {
        let s = self.s();
        theme::shadow(ui.painter(), rect, 4, 18, 160);
        ui.painter().rect_filled(rect, 0.0, DEEP);
        let p = ui.painter().clone();
        let left = pos2(rect.left() + MARGIN, rect.center().y);
        let name = p.text(left, Align2::LEFT_CENTER, "INTERNATIONAL", display(38.0), YELLOW);

        // pestañas: ocupan todo el alto, la activa es un bloque amarillo
        let mut x = name.right() + 32.0;
        let wide = |label: &str| p.layout_no_wrap(label.into(), display(24.0), WHITE).size().x;
        let labels = KINDS.map(|k| s.tab(k).to_uppercase());
        let total: f32 = labels.iter().map(|l| wide(l) + 36.0).sum();
        let room = rect.right() - MARGIN - 328.0 - 16.0 - x;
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
                theme::fade(&p, tab, loud(0.0).top, loud(0.0).bottom);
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

        let row = rect.shrink2(vec2(MARGIN, 16.0));
        let combo = Rect::from_min_max(pos2(row.right() - 196.0, row.top()), row.max);
        let folders = Rect::from_min_size(combo.left_top() - vec2(132.0, 0.0), vec2(120.0, 40.0));
        let look = if self.page == Page::Folders { loud(20.0) } else { quiet() };
        if button(ui, folders, s.t("folders"), look, true).clicked() {
            self.page = Page::Folders;
            self.notice = None;
        }
        let options = UI_LANGS.map(|l| (i18n::get(l).endonym.as_str(), self.art.flag(l)));
        let current = UI_LANGS.iter().position(|l| *l == self.cfg.ui_lang).unwrap_or(0);
        let chosen = dropdown(ui, combo, "ui_lang", s.t("ui_lang"), &options, current);
        if let Some(i) = chosen {
            self.set_ui_lang(ui.ctx(), UI_LANGS[i]);
        }
    }

    fn notice_bar(&self, ui: &mut Ui, rect: Rect) {
        let c = rect.left_center();
        let p = ui.painter();
        if let Some(n) = &self.notice {
            p.rect_filled(Rect::from_center_size(c + vec2(5.0, 0.0), vec2(10.0, 18.0)), 0.0, n.tone.color());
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
        let foot = if big { 190.0 } else { 62.0 };
        let scene = rect.with_max_y(rect.bottom() - foot);
        let cut = if big { 18.0 } else { 14.0 };
        theme::shadow(ui.painter(), rect, 6, 20, 150);
        let p = ui.painter_at(rect);

        // fondo: la bandera del idioma que tocó, o el rodillo girando
        theme::plate(&p, rect, cut, NAVY, DEEP, Stroke::NONE);
        let phase = i as f32 * 1.7;
        let clip = ui.painter_at(scene);
        match (&reel, &pick) {
            (Reel::Spinning(t), _) => {
                let turn = t * 9.0 + i as f32 * 2.3;
                for k in 0..2 {
                    let lang = VOICE_LANGS[(turn as usize + k + i * 3) % 9];
                    let y = (turn.fract() - k as f32) * scene.height();
                    if let Some(tex) = self.art.flag(lang) {
                        theme::flag(&clip, tex, scene.translate(vec2(0.0, y)), scene, cut, phase);
                    }
                }
            }
            (_, Some(pick)) => {
                if let Some(tex) = self.art.flag(&pick.lang) {
                    theme::flag(&clip, tex, scene, scene, cut, phase);
                }
            }
            _ => theme::plate(&clip, rect, cut, theme::mix(BLUE, LINE, 0.3), DEEP, Stroke::NONE),
        }

        // personaje
        let figure = match (kind, slot) {
            (Kind::Helldiver, "male1") => Some((&self.art.hd_side, false)),
            (Kind::Helldiver, "purist") => Some((&self.art.hd_front, false)),
            (Kind::Helldiver, "female1") => Some((&self.art.hd_front, true)),
            (Kind::Helldiver, _) => Some((&self.art.hd_side, true)),
            _ => self.art.figure(slot).map(|tex| (tex, false)),
        };
        if let Some((tex, flip)) = figure {
            let flies = matches!(slot, "eagle" | "pelican" | "buzzard");
            let full = tex.resolution_vec2();
            // siempre entera: la que no cabe de ancho se achica
            let (tall, wide) = match (big, flies) {
                (true, _) => (0.96, 0.97),
                (_, true) => (0.84, 0.79),
                _ => (0.96, 0.9),
            };
            let h = (scene.height() * tall).min(scene.width() * wide * full.y / full.x);
            let size = vec2(full.x / full.y * h, h);
            // las naves van en el aire; el resto, apoyado en el borde de abajo
            let y = if flies { scene.center().y } else { scene.bottom() - h / 2.0 };
            let at = pos2(scene.center().x, y);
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

        // la escena se hunde en el pie en vez de cortarse de golpe
        let depth = if big { 70.0 } else { 34.0 };
        theme::fade(&clip, scene.with_min_y(scene.bottom() - depth), alpha(DEEP, 0), DEEP);

        // pie con los textos
        let foot_rect = rect.with_min_y(scene.bottom());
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
        let current = pick.as_ref().filter(|_| !spinning).map(|p| p.lang.as_str());
        let lang_row = if big {
            Rect::from_min_size(pos2(x, foot_rect.top() + 36.0), vec2(w, 38.0))
        } else {
            Rect::from_min_size(pos2(x, foot_rect.bottom() - 32.0), vec2(w, 28.0))
        };
        self.lang_menu(ui, lang_row, (kind, slot), lang, lang_ink, current);
        if big {
            fit(&p, pos2(x, foot_rect.top() + 12.0), Align2::LEFT_TOP, &who, text(17.0), WHITE, w);
            if let Some(voice) = pick.as_ref().and_then(|p| p.voice.as_ref()).filter(|_| !spinning) {
                let line = s.with("sounds_like", &s.voice(voice));
                fit(&p, pos2(x, foot_rect.top() + 76.0), Align2::LEFT_TOP, &line, text(16.0), MUTED, w);
            }
            let row = Rect::from_min_size(pos2(x, rect.bottom() - 86.0), vec2(w, 34.0));
            self.mode_menu(ui, row, slot);
        } else {
            fit(&p, pos2(x, foot_rect.top() + 9.0), Align2::LEFT_TOP, &who, text(16.0), WHITE, w);
        }
        if let Some(pick) = pick.as_ref().filter(|_| !spinning) {
            let at = if big { vec2(-42.0, 8.0) } else { vec2(-80.0, 8.0) };
            let r = Rect::from_min_size(rect.right_top() + at, vec2(34.0, 34.0));
            let playing = self.is_listening(kind, slot, pick);
            if listen_button(ui, r, s.t("listen"), playing, (kind.key(), slot)).clicked() {
                self.listen(ui.ctx(), kind, slot, pick);
            }
            let label = s.t(if kept { "kept" } else { "keep" });
            let r = if big {
                Rect::from_min_size(pos2(x, rect.bottom() - 46.0), vec2(w, 34.0))
            } else {
                Rect::from_min_size(rect.right_top() + vec2(-42.0, 8.0), vec2(34.0, 34.0))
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
            let light = alpha(WHITE, (flash * 170.0) as u8);
            theme::plate(p, rect, cut, light, light, Stroke::NONE);
        }
        let (width, color) = if kept { (3.0, YELLOW) } else { (1.0, LINE) };
        let edge = theme::plate_points(rect.shrink(width / 2.0), cut);
        p.add(Shape::closed_line(edge, Stroke::new(width, color)));
    }

    /// El idioma de la ficha, que al hacer clic deja elegir otro.
    fn lang_menu(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        (kind, slot): (Kind, &str),
        label: &str,
        ink: Color32,
        current: Option<&str>,
    ) {
        let s = self.s();
        let enabled = !self.drawing() && self.ready(Some(kind));
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let r = ui.interact(rect, ui.scope_id().with(("lang", kind.key(), slot)), sense);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, label));
        let p = ui.painter();
        let hot = enabled && (r.hovered() || r.has_focus());
        let fill = if hot { BLUE } else { alpha(BLUE, 70) };
        theme::plate(p, rect, 6.0, fill, fill, Stroke::new(1.0, if hot { WHITE } else { alpha(LINE, 130) }));
        let c = rect.right_center() - vec2(14.0, 0.0);
        let size = if kind == Kind::Helldiver { 32.0 } else { 22.0 };
        fit(p, rect.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, &label.to_uppercase(),
            display(size), ink, rect.width() - 34.0);
        if self.crossed(slot).is_some()
            && !egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r))
        {
            self.cross = None;
        }
        if !enabled {
            return;
        }
        let tick = [vec2(-5.0, -2.5), vec2(0.0, 2.5), vec2(5.0, -2.5)].map(|v| c + v);
        p.add(Shape::line(tick.into(), Stroke::new(2.0, YELLOW)));
        if !hot && !egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r)) {
            return;
        }
        let now = self.picks.get(&kind).and_then(|p| p.get(slot)).filter(|_| current.is_some());
        let now = now.cloned();
        // las fichas de Misión son angostas para el nombre, la bandera y el parlante
        let wide = rect.width().max(270.0);
        let mut chosen = None;
        let mut listen = None;
        let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        // escuchar o marcar otra voz no cierra la lista
        let popup = egui::Popup::menu(&r)
            .width(wide)
            .gap(4.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        popup.show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let mut langs = self.slot_langs(kind, slot);
            if self.cfg.dir(kind).is_some_and(|d| mods::has_random(d, slot)) {
                langs.insert(0, mods::RANDOM);
            }
            for lang in langs {
                let Some(pick) = self.pick_for(kind, slot, lang) else { continue };
                let is_now = now.as_ref() == Some(&pick);
                let (row, o) =
                    option_row(ui, wide, s.lang(lang), self.art.flag(lang), is_now, 30.0);
                let playing = self.is_listening(kind, slot, &pick);
                let ear = Rect::from_min_max(pos2(row.right() - 34.0, row.top()), row.max);
                let id = ui.scope_id().with(("listen", lang));
                if listen_icon(ui, ear, id, s.t("listen"), playing, is_now).clicked() {
                    listen = Some(pick);
                } else if o.clicked() {
                    if !is_now {
                        chosen = Some(pick);
                    }
                    ui.close();
                }
            }
            if kind == Kind::Helldiver {
                self.cross_voices(ui, slot);
            }
        });
        if !open {
            r.on_hover_text(s.t("lang_tip"));
        }
        if let Some(pick) = listen {
            self.listen(ui.ctx(), kind, slot, &pick);
        }
        if let Some(pick) = chosen {
            self.choose(ui.ctx(), kind, slot, pick);
        }
    }

    /// Al pie de la lista de idiomas: con cuál de las cuatro voces se quiere
    /// oír a este Helldiver. La lista de arriba pasa a ser la de esa voz.
    fn cross_voices(&mut self, ui: &mut Ui, slot: &str) {
        const CHIP: f32 = 28.0;
        let s = self.s();
        let width = ui.available_width();
        let (area, _) = ui.allocate_exact_size(vec2(width, 32.0 + CHIP * 2.0 + 4.0), Sense::hover());
        let p = ui.painter();
        p.hline(area.x_range(), area.top() + 5.0, Stroke::new(1.0, LINE));
        let (title, ink) = match self.crossed(slot) {
            Some(_) => ("cross_next", YELLOW),
            None => ("cross_title", MUTED),
        };
        fit(p, area.left_top() + vec2(4.0, 19.0), Align2::LEFT_CENTER, s.t(title), text(15.0), ink,
            width - 8.0);
        let voice = self.menu_voice(slot);
        let w = (width - 4.0) / 2.0;
        for (i, v) in draw::VOICES.into_iter().enumerate() {
            let at = vec2((i % 2) as f32 * (w + 4.0), 32.0 + (i / 2) as f32 * (CHIP + 4.0));
            let chip = Rect::from_min_size(area.min + at, vec2(w, CHIP));
            let name = s.voice(v);
            let r = ui
                .interact(chip, ui.scope_id().with(("cross", v)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let on = v == voice;
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &name));
            let hot = r.hovered() || r.has_focus();
            let (fill, ink) = match (on, hot) {
                (true, _) => (YELLOW, DEEP),
                (_, true) => (BLUE, WHITE),
                _ => (alpha(BLUE, 90), WHITE),
            };
            let p = ui.painter();
            theme::plate(p, chip, 5.0, fill, fill, Stroke::new(1.0, if hot { WHITE } else { LINE }));
            fit(p, chip.center(), Align2::CENTER_CENTER, &name, text(15.0), ink, w - 12.0);
            if r.clicked() {
                self.cross = Some((slot.to_string(), v));
            }
        }
    }

    fn mode_menu(&mut self, ui: &mut Ui, rect: Rect, slot: &str) {
        let s = self.s();
        let modes = [
            (VoiceMode::Any, "mode_any"),
            (VoiceMode::Gender, "mode_gender"),
            (VoiceMode::Own, "mode_own"),
        ];
        let mode = self.cfg.slot_modes.get(slot).copied().unwrap_or_default();
        let current = modes.iter().position(|(m, _)| *m == mode).unwrap_or(0);
        let options = modes.map(|(_, key)| (s.t(key), None));
        if let Some(i) = dropdown(ui, rect, slot, s.t("mode_tip"), &options, current) {
            self.cfg.slot_modes.insert(slot.to_string(), modes[i].0);
            self.cfg.save();
        }
    }

    // -- tablero --

    fn deck(&mut self, ui: &mut Ui, rect: Rect, kind: Kind) {
        let s = self.s();
        theme::shadow(ui.painter(), rect, -4, 18, 160);
        theme::fade(ui.painter(), rect, theme::mix(NAVY, DEEP, 0.35), DEEP);
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, LINE));
        let inner = rect.shrink2(vec2(MARGIN, 18.0));
        let launch_w = (inner.width() * 0.37).clamp(350.0, 460.0);
        let left = inner.with_max_x(inner.right() - launch_w - 32.0);
        let right = inner.with_min_x(inner.right() - launch_w);

        // idiomas
        let p = ui.painter().clone();
        // cada mod tiene su propia lista
        let title = format!("{} · {}", s.t("langs_title"), s.tab(kind));
        let title = p.text(left.left_top(), Align2::LEFT_TOP, title, text(18.0), WHITE);
        fit(&p, pos2(title.right() + 14.0, title.center().y), Align2::LEFT_CENTER,
            s.t("langs_hint"), text(15.0), MUTED, left.right() - title.right() - 14.0);
        let langs = self.langs(kind);
        let gap = 8.0;
        let w = ((left.width() - gap * (langs.len() - 1) as f32) / langs.len() as f32).min(72.0);
        for (i, lang) in langs.iter().enumerate() {
            let r = Rect::from_min_size(
                left.min + vec2(i as f32 * (w + gap), 32.0),
                vec2(w, w * 0.72),
            );
            if self.flag_toggle(ui, r, kind, lang) {
                self.toggle_lang(kind, lang, &langs);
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
                } else {
                    changed |= switch(ui, &mut self.cfg.include_random, s.t("include_random"));
                }
            });
        });
        if changed {
            self.cfg.save();
        }

        self.launch(ui, right, kind);
    }

    fn flag_toggle(&self, ui: &mut Ui, r: Rect, kind: Kind, lang: &str) -> bool {
        let s = self.s();
        let on = !self.cfg.is_excluded(kind, lang);
        let resp = ui
            .interact(r, ui.scope_id().with(("flag", lang)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(s.lang(lang));
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, s.lang(lang))
        });
        let hot = resp.hovered() || resp.has_focus();
        let p = ui.painter();
        // encendida sobresale; apagada queda hundida, oscura y tachada
        let r = if on && !resp.is_pointer_button_down_on() { r } else { r.translate(vec2(0.0, 2.0)) };
        if on {
            theme::shadow(p, r, 3, 8, 150);
        }
        if let Some(tex) = self.art.flag(lang) {
            let tint = Color32::from_gray(if on { 255 } else { 55 });
            p.image(tex.id(), r, theme::cover_uv(tex, r), tint);
        }
        if on {
            let shine = r.with_max_y(r.top() + r.height() * 0.45);
            theme::fade(p, shine, alpha(WHITE, 60), alpha(WHITE, 0));
        } else {
            p.line_segment([r.left_bottom(), r.right_top()], Stroke::new(3.0, theme::RED));
        }
        let line = match (hot, on) {
            (true, _) => Stroke::new(3.0, YELLOW),
            (_, true) => Stroke::new(1.5, WHITE),
            _ => Stroke::new(1.0, BLUE),
        };
        p.rect_stroke(r, 2.0, line, StrokeKind::Outside);
        resp.clicked()
    }

    fn launch(&mut self, ui: &mut Ui, rect: Rect, kind: Kind) {
        let s = self.s();
        let busy = self.busy();
        let ready = self.ready(None);
        let ctx = ui.ctx().clone();

        let main = Rect::from_min_size(rect.min, vec2(rect.width(), 74.0));
        let drawing = self.drawing();
        let label = s.t(if drawing { "going" } else { "go_all" }).to_uppercase();
        let look = Look { pad: 64.0, ..loud(38.0) };
        if button(ui, main, &label, look, ready && !busy).clicked() {
            self.randomize(&ctx, None);
        }
        // franjas de peligro a los lados; mientras sortea corren por todo el botón
        let p = ui.painter();
        let side = main.with_max_y(main.bottom() - LIP).shrink2(vec2(0.0, 7.0));
        if drawing {
            let shift = ui.input(|i| i.time * 1.6).fract() as f32;
            theme::hazard(p, side.shrink2(vec2(12.0, 0.0)), 1.0, shift, alpha(YELLOW, 46));
            fit(p, side.center(), Align2::CENTER_CENTER, &label, display(38.0), YELLOW, main.width() - 128.0);
        } else if ready && !busy {
            theme::hazard(p, Rect::from_min_size(side.min + vec2(14.0, 0.0), vec2(40.0, side.height())), 1.0, 1.0, DEEP);
            let at = pos2(side.right() - 54.0, side.top());
            theme::hazard(p, Rect::from_min_size(at, vec2(40.0, side.height())), -1.0, 1.0, DEEP);
        }

        // el código, como en el brazalete
        let y = main.bottom() + 22.0;
        let dirs = |k: &Key| match k {
            Key::ArrowUp => vec2(0.0, -1.0),
            Key::ArrowDown => vec2(0.0, 1.0),
            Key::ArrowLeft => vec2(-1.0, 0.0),
            _ => vec2(1.0, 0.0),
        };
        for (i, key) in CODE.iter().enumerate() {
            let c: Pos2 = pos2(rect.left() + 12.0 + i as f32 * 30.0, y);
            let color = if drawing || i < self.code_at { YELLOW } else { LINE };
            theme::arrow(p, c, 22.0, dirs(key), color);
        }
        let x = rect.left() + 164.0;
        fit(p, pos2(x, y), Align2::LEFT_CENTER, s.t("code"), text(15.0), MUTED, rect.right() - x);

        let row = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 40.0), rect.max);
        let w = (row.width() - 10.0) / 2.0;
        let cell = |i: f32| Rect::from_min_size(row.min + vec2(i * (w + 10.0), 0.0), vec2(w, 40.0));
        let only = s.with("go_one", s.tab(kind));
        if button(ui, cell(0.0), &only, quiet(), self.ready(Some(kind)) && !busy).clicked() {
            self.randomize(&ctx, Some(kind));
        }
        let drawn = !self.picks.is_empty();
        if button(ui, cell(1.0), s.t("undo"), quiet(), drawn && !busy).clicked() {
            self.undo();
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
            Some(k @ Kind::Helldiver) => (self.mod_name(k), "hint_hd", self.cfg.dir(k)),
            Some(k @ Kind::Ship) => (self.mod_name(k), "hint_ship", self.cfg.dir(k)),
            Some(k @ Kind::Mission) => (self.mod_name(k), "hint_mission", self.cfg.dir(k)),
        };
        let dir = dir.map(|d| d.display().to_string());
        let ok = dir.is_some();
        let p = ui.painter();
        theme::shadow(p, row, 4, 14, 130);
        theme::plate(p, row, 14.0, alpha(NAVY, 245), alpha(DEEP, 245), Stroke::new(1.0, BLUE));
        let mark = Rect::from_min_max(row.min + vec2(0.0, 14.0), pos2(row.left() + 7.0, row.bottom()));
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
    let look = if kept { loud(16.0) } else { quiet() };
    let rect = key_face(ui, rect, &r, &look, true);
    let (p, ink) = (ui.painter(), look.ink);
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

/// Botón de la ficha para oír la voz que tiene puesta.
fn listen_button(ui: &mut Ui, rect: Rect, label: &str, playing: bool, id: (&str, &str)) -> Response {
    let r = ui
        .interact(rect, ui.scope_id().with(("listen", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, playing, label));
    let look = if playing { loud(16.0) } else { quiet() };
    let face = key_face(ui, rect, &r, &look, true);
    theme::speaker(ui.painter(), face.center(), playing, look.ink);
    r.on_hover_text(label)
}

/// Lo mismo, dentro de una fila de la lista de idiomas.
fn listen_icon(
    ui: &mut Ui,
    rect: Rect,
    id: egui::Id,
    label: &str,
    playing: bool,
    on_yellow: bool,
) -> Response {
    let r = ui.interact(rect, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, playing, label));
    let hot = r.hovered() || r.has_focus();
    let ink = match (on_yellow, hot || playing) {
        (true, false) => DEEP,
        (true, true) => BLUE,
        (false, true) => YELLOW,
        (false, false) => MUTED,
    };
    theme::speaker(ui.painter(), rect.center(), playing, ink);
    r.on_hover_text(label)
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
    let hot = r.hovered() || r.has_focus();
    let fill = |c: Color32| theme::mix(Color32::from_rgb(9, 23, 50), c, t);
    let line = if hot { WHITE } else { theme::mix(LINE, YELLOW, t) };
    theme::plate(p, track, 6.0, fill(loud(0.0).bottom), fill(loud(0.0).top), Stroke::new(1.0, line));
    let x = egui::lerp(track.left() + 11.0..=track.right() - 11.0, t);
    let knob = Rect::from_center_size(pos2(x, track.center().y), vec2(16.0, 14.0));
    theme::shadow(p, knob, 1, 4, 140);
    theme::plate(p, knob, 4.0, WHITE, Color32::from_rgb(178, 194, 222), Stroke::NONE);
    p.galley(pos2(rect.left() + 52.0, rect.center().y - galley.size().y / 2.0), galley, WHITE);
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
