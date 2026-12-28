//! Colores, fuentes, imágenes y los trazos que se repiten.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::epaint::{Mesh, Vertex};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Shape, Stroke, TextureHandle,
};

use super::i18n::VOICE_LANGS;

// La bandera de Súper Tierra: azul marino, blanco y el amarillo de las capas.
pub const DEEP: Color32 = Color32::from_rgb(7, 18, 40);
pub const NAVY: Color32 = Color32::from_rgb(15, 36, 74);
pub const BLUE: Color32 = Color32::from_rgb(33, 70, 130);
pub const LINE: Color32 = Color32::from_rgb(70, 112, 178);
pub const YELLOW: Color32 = Color32::from_rgb(255, 229, 0);
pub const WHITE: Color32 = Color32::from_rgb(244, 247, 255);
pub const MUTED: Color32 = Color32::from_rgb(176, 196, 228);
pub const RED: Color32 = Color32::from_rgb(222, 74, 58);
pub const GREEN: Color32 = Color32::from_rgb(120, 190, 96);

/// Esquina cortada de placas y fichas, como las planchas de la armadura.
pub const CUT: f32 = 10.0;

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

/// La fuente CJK del idioma elegido va primero: japonés y chino comparten
/// códigos pero dibujan distinto varios caracteres.
pub fn install_fonts(ctx: &egui::Context, ui_lang: &str) {
    let mut fonts = FontDefinitions::empty();
    let files: [(&str, &'static [u8]); 5] = [
        ("display", include_bytes!("../../assets/fonts/display.ttf")),
        ("text", include_bytes!("../../assets/fonts/text.ttf")),
        ("jp", include_bytes!("../../assets/fonts/jp.ttf")),
        ("cn", include_bytes!("../../assets/fonts/cn.ttf")),
        ("ko", include_bytes!("../../assets/fonts/ko.ttf")),
    ];
    for (name, bytes) in files {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    let mut cjk = vec!["jp", "cn", "ko"];
    cjk.sort_by_key(|l| *l != ui_lang);
    // Las de arriba solo traen los caracteres de la interfaz. Para rutas de
    // carpetas en otros alfabetos, la del sistema si está.
    let system = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
    ];
    if let Some(bytes) = system.iter().find_map(|f| std::fs::read(f).ok()) {
        fonts.font_data.insert("system".into(), Arc::new(FontData::from_owned(bytes)));
        cjk.push("system");
    }
    for (family, first) in [
        (FontFamily::Name("display".into()), "display"),
        (FontFamily::Proportional, "text"),
        (FontFamily::Monospace, "text"),
    ] {
        let list = std::iter::once(first).chain(cjk.iter().copied()).map(String::from).collect();
        fonts.families.insert(family, list);
    }
    ctx.set_fonts(fonts);
}

pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.interact_size.y = 32.0;
        style.interaction.selectable_labels = false;
        for (_, font) in style.text_styles.iter_mut() {
            *font = text(16.0);
        }
        let v = &mut style.visuals;
        v.panel_fill = DEEP;
        v.window_fill = NAVY;
        v.window_stroke = Stroke::new(1.0, LINE);
        v.menu_corner_radius = 0.into();
        v.selection.bg_fill = YELLOW;
        v.selection.stroke = Stroke::new(1.0, DEEP);
        for (w, fill, line, fg) in [
            (&mut v.widgets.noninteractive, NAVY, BLUE, WHITE),
            (&mut v.widgets.inactive, NAVY, LINE, WHITE),
            (&mut v.widgets.hovered, BLUE, YELLOW, WHITE),
            (&mut v.widgets.active, BLUE, YELLOW, YELLOW),
            (&mut v.widgets.open, BLUE, YELLOW, WHITE),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0, line);
            w.fg_stroke = Stroke::new(1.5, fg);
            w.corner_radius = 0.into();
            w.expansion = 0.0;
        }
    });
}

pub struct Art {
    pub bg: TextureHandle,
    pub hd_front: TextureHandle,
    pub hd_side: TextureHandle,
    /// Quién habla en cada ranura de Nave y Aire y de Misión.
    figures: BTreeMap<&'static str, TextureHandle>,
    flags: BTreeMap<&'static str, TextureHandle>,
}

impl Art {
    pub fn load(ctx: &egui::Context) -> Self {
        let tex = |name: &str, bytes: &[u8]| {
            let img = image::load_from_memory(bytes).expect("imagen").into_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            let img = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            let opts = egui::TextureOptions {
                mipmap_mode: Some(egui::TextureFilter::Linear),
                ..egui::TextureOptions::LINEAR
            };
            ctx.load_texture(name, img, opts)
        };
        macro_rules! art {
            ($f:expr) => {
                tex($f, include_bytes!(concat!("../../assets/ui/", $f)))
            };
        }
        let flags = [
            art!("flag_us.png"), art!("flag_es.png"), art!("flag_ms.png"), art!("flag_bp.png"),
            art!("flag_fr.png"), art!("flag_de.png"), art!("flag_it.png"), art!("flag_jp.png"),
            art!("flag_cn.png"), art!("flag_ru.png"), art!("flag_ko.png"), art!("flag_la.png"),
            art!("flag_random.png"),
        ];
        macro_rules! figures {
            ($($slot:literal)*) => {
                [$(($slot, art!(concat!($slot, ".png")))),*].into()
            };
        }
        let figures = figures![
            "eagle" "pelican" "buzzard" "shipcomputer"
            "control" "democracy" "shipmaster" "engineer"
            "seaf_leader_m" "seaf_medic_m" "seaf_specialist_m" "seaf_trooper_m"
            "seaf_leader_f" "seaf_medic_f" "seaf_specialist_f" "seaf_trooper_f"
            "civilian_m" "civilian_f"
        ];
        Art {
            bg: art!("bg.jpg"),
            hd_front: art!("hd_front.png"),
            hd_side: art!("hd_side.png"),
            figures,
            flags: VOICE_LANGS.into_iter().chain([hdi_core::mods::RANDOM]).zip(flags).collect(),
        }
    }

    pub fn figure(&self, slot: &str) -> Option<&TextureHandle> {
        self.figures.get(slot)
    }

    pub fn flag(&self, lang: &str) -> Option<&TextureHandle> {
        self.flags.get(lang)
    }
}

/// Recorte de textura para llenar `rect` sin deformar.
pub fn cover_uv(tex: &TextureHandle, rect: Rect) -> Rect {
    let size = tex.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let part = rect.size() / (size * scale);
    Rect::from_center_size(pos2(0.5, 0.5), part)
}

/// Contorno con las esquinas superior izquierda e inferior derecha cortadas.
pub fn plate_points(r: Rect, cut: f32) -> Vec<Pos2> {
    vec![
        pos2(r.left() + cut, r.top()),
        r.right_top(),
        pos2(r.right(), r.bottom() - cut),
        pos2(r.right() - cut, r.bottom()),
        r.left_bottom(),
        pos2(r.left(), r.top() + cut),
    ]
}

/// Placa con degradado vertical y borde.
pub fn plate(p: &Painter, r: Rect, cut: f32, top: Color32, bottom: Color32, line: Stroke) {
    let points = plate_points(r, cut);
    let mut m = Mesh::default();
    for q in &points {
        m.colored_vertex(*q, mix(top, bottom, (q.y - r.top()) / r.height()));
    }
    for i in 1..points.len() as u32 - 1 {
        m.add_triangle(0, i, i + 1);
    }
    p.add(Shape::mesh(m));
    // el borde además suaviza las diagonales, que la malla deja dentadas
    p.add(Shape::closed_line(points, line));
}

pub fn shadow(p: &Painter, r: Rect, drop: i8, blur: u8, strength: u8) {
    let s = egui::Shadow {
        offset: [0, drop],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(strength),
    };
    p.add(s.as_shape(r, CUT as u8));
}

/// Bandera como tela: franjas verticales con luz y sombra. `bounds` es la
/// ficha que la contiene, para respetar su esquina cortada.
pub fn flag(p: &Painter, tex: &TextureHandle, rect: Rect, bounds: Rect, cut: f32, phase: f32) {
    let uv = cover_uv(tex, rect);
    let mut mesh = Mesh::with_texture(tex.id());
    const N: u32 = 40;
    for i in 0..=N {
        // la primera franja termina justo donde termina el corte
        let first = cut / rect.width();
        let f = if i == 0 { 0.0 } else { first + (1.0 - first) * (i - 1) as f32 / (N - 1) as f32 };
        let wave = (f * 9.0 + phase).sin() * 0.6 + (f * 4.3 - phase * 0.7).sin() * 0.4;
        let light = ((0.84 + 0.16 * wave) * 255.0) as u8;
        let x = egui::lerp(rect.x_range(), f);
        let corner = bounds.top() + (cut - (x - bounds.left())).max(0.0);
        for y in [rect.top().max(corner).min(rect.bottom()), rect.bottom()] {
            // la onda mueve la textura, no el borde: la ficha sigue recta
            let v = (y - rect.top()) / rect.height() + wave * 0.012;
            mesh.vertices.push(Vertex {
                pos: pos2(x, y),
                uv: pos2(egui::lerp(uv.x_range(), f), egui::lerp(uv.y_range(), v).clamp(0.0, 1.0)),
                color: Color32::from_gray(light),
            });
        }
        if i < N {
            let a = i * 2;
            mesh.add_triangle(a, a + 1, a + 2);
            mesh.add_triangle(a + 1, a + 2, a + 3);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// Degradado vertical.
pub fn fade(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(rect.left_top(), top);
    m.colored_vertex(rect.right_top(), top);
    m.colored_vertex(rect.left_bottom(), bottom);
    m.colored_vertex(rect.right_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(m));
}

/// Texto en una línea; si no cabe se achica hasta entrar.
#[allow(clippy::too_many_arguments)]
pub fn fit(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Rect {
    let mut font = font;
    let wide = painter.layout_no_wrap(text.to_string(), font.clone(), color).size().x;
    if wide > width {
        font.size = (font.size * width / wide).max(10.0);
    }
    painter.text(pos, anchor, text, font, color)
}

/// Flecha de estratagema apuntando a `dir`.
pub fn arrow(painter: &Painter, c: Pos2, size: f32, dir: egui::Vec2, color: Color32) {
    let side = dir.rot90();
    let p = |along: f32, across: f32| c + dir * along * size + side * across * size;
    painter.add(Shape::convex_polygon(
        vec![p(0.5, 0.0), p(0.0, 0.5), p(0.0, -0.5)],
        color,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![p(0.02, 0.2), p(-0.5, 0.2), p(-0.5, -0.2), p(0.02, -0.2)],
        color,
        Stroke::NONE,
    ));
}

/// Franjas de peligro, como las de las compuertas de los hellpods.
/// `shift` (0..1) las corre, para animarlas.
pub fn hazard(painter: &Painter, rect: Rect, lean: f32, shift: f32, color: Color32) {
    let p = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let (band, slant) = (11.0, rect.height() * 0.5 * lean);
    let mut x = rect.left() - slant.abs() - band * 2.0 * (1.0 - shift);
    while x < rect.right() + slant.abs() {
        p.add(Shape::convex_polygon(
            vec![
                pos2(x + slant, rect.top()),
                pos2(x + slant + band, rect.top()),
                pos2(x + band, rect.bottom()),
                pos2(x, rect.bottom()),
            ],
            color,
            Stroke::NONE,
        ));
        x += band * 2.0;
    }
}

pub fn padlock(painter: &Painter, c: Pos2, closed: bool, color: Color32) {
    let body = Rect::from_center_size(c + vec2(0.0, 3.0), vec2(12.0, 9.0));
    painter.rect_filled(body, 1.0, color);
    let lift = if closed { 0.0 } else { 3.0 };
    let (l, r) = (body.left() + 2.5, body.right() - 2.5);
    let (top, base) = (body.top() - 5.0 - lift, body.top());
    let mut line = vec![pos2(l, base), pos2(l, top + 2.0), pos2(l + 2.0, top)];
    line.extend([pos2(r - 2.0, top), pos2(r, top + 2.0), pos2(r, if closed { base } else { top + 4.0 })]);
    painter.add(Shape::line(line, Stroke::new(1.8, color)));
}

/// Parlante; mientras suena, un cuadrado para detenerlo.
pub fn speaker(painter: &Painter, c: Pos2, playing: bool, color: Color32) {
    if playing {
        painter.rect_filled(Rect::from_center_size(c, vec2(11.0, 11.0)), 1.0, color);
        return;
    }
    let at = |x: f32, y: f32| c + vec2(x, y);
    painter.rect_filled(Rect::from_min_max(at(-8.0, -3.0), at(-4.0, 3.0)), 0.0, color);
    let cone = vec![at(-5.0, -3.0), at(0.0, -7.0), at(0.0, 7.0), at(-5.0, 3.0)];
    painter.add(Shape::convex_polygon(cone, color, Stroke::NONE));
    for radius in [4.0, 8.0] {
        let arc = (-4..=4).map(|i| at(0.0, 0.0) + egui::Vec2::angled(i as f32 * 0.22) * radius);
        painter.add(Shape::line(arc.collect(), Stroke::new(1.6, color)));
    }
}
