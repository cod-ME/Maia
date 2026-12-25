//! The cheatsheet: the shortcuts as they are set now, docked at the window's right beside
//! the files. It is no dialog: nothing waits for it and it takes no keys, so the list, the
//! terminal and everything else work on while it is read. The wheel over it scrolls it,
//! and holding Ctrl, Alt or Shift lights the shortcuts that start with what is held.

use egui::{Align2, FontId, Id, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::app::App;
use crate::commands::{self, ALL, Cat, Chord, Cmd, Input};
use crate::theme::{Glyph, Palette};

const WIDTH: f32 = 300.0;

/// Keys that are no command's: they move and act the same everywhere.
const FIXED: [(&str, &str); 5] = [("↑↓←→", "Move"), ("Shift+↑↓", "Select while moving"), ("Home", "First item (End: the last)"), ("Esc", "Clear the filter, then the selection"), ("A", "Any letter: filter the list")];

/// One line: the shortcut, what it does, and the first chord's modifiers.
struct Line {
    keys: String,
    title: &'static str,
    mods: Option<(bool, bool, bool)>,
}

/// The sheet, sliding in and out, taken off the window's right side. A window too narrow
/// to spare the room keeps its files instead.
pub fn dock(app: &mut App, ctx: &egui::Context) {
    let screen = ctx.content_rect();
    let on = app.cheatsheet && !app.lean() && screen.width() >= 2.0 * WIDTH;
    let t = if app.cfg.animations { ctx.animate_bool_with_time(Id::new("cheatsheet open"), on, 0.13) } else if on { 1.0 } else { 0.0 };
    let g = crate::kit::gutter();
    let w = ((WIDTH + g) * t).round();
    if w < 1.0 {
        return;
    }
    let pal = app.pal;
    ctx.root_ui(|root| {
        egui::Panel::right("cheatsheet").resizable(false).exact_size(w).show_separator_line(false).frame(egui::Frame::NONE.fill(pal.canvas)).show(root, |ui| {
            let full = ui.max_rect();
            let card = Rect::from_min_size(full.min, vec2(WIDTH, (full.height() - g).max(0.0)));
            ui.set_clip_rect(full.intersect(ui.clip_rect()));
            sheet(app, ui, card, &pal);
        })
    });
}

fn lines(app: &App) -> Vec<(&'static str, Vec<Line>)> {
    let line = |c: Cmd| -> Option<Line> {
        let b = app.keymap.bindings(c);
        let first = b.iter().flat_map(|b| b.first()).find(|c| matches!(c.input, Input::Key(_)))?;
        // The first two; more would push the names out.
        let keys: Vec<String> = b.iter().filter(|b| b.iter().all(|c| matches!(c.input, Input::Key(_)))).take(2).map(commands::binding_to_string).collect();
        Some(Line { keys: keys.join("\t"), title: c.info().title, mods: Some(mods(first)) })
    };
    let mut out = vec![];
    // What the keyboard is in comes first.
    if app.term().is_some_and(|t| t.focused) {
        let mut v: Vec<Line> = [Cmd::NewTerminal, Cmd::CloseTerminal, Cmd::NextTerminal, Cmd::PrevTerminal, Cmd::FindInTerminal]
            .into_iter()
            .filter_map(|c| match crate::terminal::own_key(c, &app.cfg) {
                Some(k) => Some(Line { keys: k.into(), title: c.info().title, mods: commands::parse_chord(k).map(|c| mods(&c)) }),
                None => line(c),
            })
            .collect();
        v.push(Line { keys: "Ctrl+Shift+C".into(), title: "Copy", mods: Some((true, false, true)) });
        v.push(Line { keys: "Ctrl+Shift+V".into(), title: "Paste", mods: Some((true, false, true)) });
        v.push(Line { keys: "Shift+PageUp".into(), title: "Scroll back", mods: Some((false, false, true)) });
        out.push(("In the terminal", v));
    }
    out.push(("The list", FIXED.iter().map(|(k, t)| Line { keys: k.to_string(), title: t, mods: None }).collect()));
    for cat in Cat::ORDER.into_iter().filter(|&c| c != Cat::Quick) {
        let v: Vec<Line> = ALL.iter().filter(|c| c.info().cat == cat).filter_map(|&c| line(c)).collect();
        if !v.is_empty() {
            out.push((cat.name(), v));
        }
    }
    out
}

fn mods(c: &Chord) -> (bool, bool, bool) {
    (c.ctrl, c.alt, c.shift)
}

fn sheet(app: &mut App, ui: &mut Ui, card: Rect, pal: &Palette) {
    let rad = crate::theme::corner(crate::theme::R_LG);
    crate::kit::card_surface(ui.painter(), card, rad, pal.sidebar, crate::theme::Elevation::Card, pal);
    let fs = app.cfg.font_size;
    let head = Rect::from_min_size(card.min, vec2(card.width(), crate::ui::card_top() + crate::ui::HEADER_H));
    ui.painter().text(pos2(head.left() + 14.0, head.center().y), Align2::LEFT_CENTER, "Shortcuts", crate::theme::semibold(fs), pal.text);
    let mut hui = ui.new_child(UiBuilder::new().max_rect(head.shrink2(vec2(6.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
    if crate::ui::cmd_tip(crate::ui::glyph_button_as(&mut hui, Glyph::Close, "", true, pal, "cheatsheet close"), Some("Put the cheatsheet away".into()), Cmd::Cheatsheet, &app.keymap, pal).clicked() {
        app.cheatsheet = false;
    }
    if crate::kit::chrome_item(&mut hui, "cheatsheet edit", "Change the shortcuts", true, false, pal, |p, r, c| {
        crate::theme::paint_symbol(p, r, "pencil", c);
    })
    .clicked() {
        app.actions.push(crate::app::Action::Cmd(Cmd::EditShortcuts));
    }
    ui.painter().line_segment([head.left_bottom(), head.right_bottom()], egui::Stroke::new(1.0, pal.hairline));
    let body = Rect::from_min_max(pos2(card.left(), head.bottom() + 1.0), pos2(card.right(), card.bottom() - 3.0));
    let held = ui.input(|i| (i.modifiers.ctrl, i.modifiers.alt, i.modifiers.shift));
    let any = held.0 || held.1 || held.2;
    let row_h = (fs * 1.35 + 7.0).round();
    let font = FontId::proportional(fs - 0.5);
    let groups = lines(app);
    let mut bui = ui.new_child(UiBuilder::new().max_rect(body));
    crate::listing::card_scrollbars(&mut bui);
    egui::ScrollArea::vertical().id_salt("cheatsheet").auto_shrink([false, false]).show(&mut bui, |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let w = ui.available_width();
        for (name, v) in &groups {
            let (hr, _) = ui.allocate_exact_size(vec2(w, row_h + 6.0), Sense::hover());
            crate::popups::section_label(ui.painter(), pos2(hr.left() + 14.0, hr.bottom() - row_h / 2.0), Align2::LEFT_CENTER, name, pal.text_dim);
            for l in v {
                let (r, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                if !ui.is_rect_visible(r) {
                    continue;
                }
                // While a modifier is down, the shortcuts it leads to stand out.
                let lit = !any || l.mods.is_some_and(|m| (!held.0 || m.0) && (!held.1 || m.1) && (!held.2 || m.2));
                let ui = &mut ui.new_child(UiBuilder::new().max_rect(r));
                ui.set_opacity(if lit { 1.0 } else { 0.35 });
                let mut x = r.right() - 14.0;
                for k in l.keys.split('\t').rev() {
                    // A second one only while it leaves the name its room.
                    let kw = crate::kit::hotkey_width(ui.painter(), k, pal);
                    if x < r.right() - 14.0 && x - kw < r.center().x {
                        continue;
                    }
                    x -= crate::kit::hotkey(ui.painter(), pos2(x, r.center().y), k, pal) + 5.0;
                }
                let g = crate::listing::elided(ui, l.title, font.clone(), (x - r.left() - 18.0).max(20.0), pal.text);
                ui.painter().galley(pos2(r.left() + 14.0, r.center().y - g.size().y / 2.0), g, pal.text);
            }
        }
        ui.add_space(8.0);
    });
    crate::kit::card_edge(ui.painter(), card, rad, 0.0, pal);
}
