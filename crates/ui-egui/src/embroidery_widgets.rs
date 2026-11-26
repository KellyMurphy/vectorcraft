//! The form controls the embroidery panels (Embroidery, Sew Order, Sew-Out Test) and Trace Font
//! draw with: buttons, labelled rows, numeric and text fields that commit on Enter or when they
//! lose focus, check boxes, drop-downs and a popover. Plain egui controls, so they keep egui's
//! keyboard focus and accessibility nodes, coloured from the theme ([`crate::embroidery_tokens`]).
//! Labels are English keys, translated here (`tl!`); names that are user data are shown as given.

use egui::{Response, RichText, Sense, Ui, vec2};

use crate::embroidery_tokens::Tokens;

/// The height of a control row.
const ROW_H: f32 = 24.0;

/// A button `width` wide labelled `text`.
pub(crate) fn flat_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    ui.add(egui::Button::new(tl!(text)).min_size(vec2(width, ROW_H)))
}

/// [`flat_button`] at least `min_width` wide, wider when its label needs it.
pub(crate) fn flat_button_fit(ui: &mut Ui, text: &str, min_width: f32) -> Response {
    flat_button(ui, text, min_width)
}

/// The panel's main action, filled with the accent.
pub(crate) fn primary_button_enabled(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    ui.add_enabled(enabled, egui::Button::new(tl!(text)).fill(t.accent).min_size(vec2(72.0, ROW_H)))
}

/// A button showing icon `icon`, named and explained by `tip`.
pub(crate) fn icon_button_enabled(ui: &mut Ui, icon: &'static str, tip: &'static str, _selected: bool, enabled: bool, _size: f32) -> Response {
    use craft::ui::contract::{Props as _, Show as _};
    craft::ui::buttons::IconButton::new(craft::behavior::IconId::new(icon)).label(tl!(tip)).tooltip(tl!(tip)).enabled(enabled).show(ui).response
}

/// A form row: `label` in a column `label_width` wide, then what `add` draws, which the label names.
pub(crate) fn label_row(ui: &mut Ui, label: &str, label_width: f32, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let t = Tokens::get(ui.ctx());
        let shown = tl!(label);
        let (r, resp) = ui.allocate_exact_size(vec2(label_width, ROW_H), Sense::hover());
        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, shown, egui::FontId::proportional(12.5), t.text);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), shown));
        if label.trim().is_empty() {
            add(ui);
        } else {
            ui.label_inputs_by(resp.id, add);
        }
    });
}

/// Secondary text: a hint, a unit, a caption.
pub(crate) fn dim_label(ui: &mut Ui, text: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(tl!(text)).color(t.text_dim).size(12.5))
}

/// A label for the field after it.
pub(crate) fn field_label(ui: &mut Ui, text: impl Into<egui::WidgetText>) -> Response {
    ui.label(text)
}

/// A section's heading.
pub(crate) fn section_header(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(2.0);
    ui.label(RichText::new(tl!(text)).size(12.5).color(t.text_strong).strong());
    ui.add_space(2.0);
}

/// A heading inside a section.
pub(crate) fn subheader(ui: &mut Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(tl!(text)).size(12.5).color(t.text));
}

/// A line between sections.
pub(crate) fn divider(ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.divider);
    ui.add_space(6.0);
}

/// A section heading that opens and closes the section: a disclosure triangle and `text`. Returns
/// whether it was clicked.
pub(crate) fn section_toggle(ui: &mut Ui, text: &str, open: bool) -> bool {
    let t = Tokens::get(ui.ctx());
    let shown = tl!(text);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
    let c = egui::pos2(rect.left() + 6.0, rect.center().y);
    let tri = if open {
        vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)]
    } else {
        vec![c + vec2(-2.0, -4.0), c + vec2(3.0, 0.0), c + vec2(-2.0, 4.0)]
    };
    let ink = if resp.hovered() { t.accent } else { t.text_strong };
    ui.painter().add(egui::Shape::convex_polygon(tri, ink, egui::Stroke::NONE));
    ui.painter().text(egui::pos2(rect.left() + 16.0, rect.center().y), egui::Align2::LEFT_CENTER, shown, egui::FontId::proportional(12.5), ink);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), open, shown));
    resp.clicked()
}

/// A check box; returns whether it was clicked.
pub(crate) fn check(ui: &mut Ui, label: &str, value: bool, enabled: bool) -> bool {
    let mut v = value;
    ui.add_enabled(enabled, egui::Checkbox::new(&mut v, tl!(label))).clicked()
}

/// A check box that can show a mixed state (`None`: the selection's values differ); returns
/// whether it was clicked.
pub(crate) fn check3(ui: &mut Ui, label: &str, value: Option<bool>, enabled: bool) -> bool {
    let mut v = value.unwrap_or(false);
    ui.add_enabled(enabled, egui::Checkbox::new(&mut v, tl!(label)).indeterminate(value.is_none())).clicked()
}

/// [`check3`] explained by `tip`.
pub(crate) fn check3_tip(ui: &mut Ui, label: &str, value: Option<bool>, enabled: bool, tip: &str) -> bool {
    let mut v = value.unwrap_or(false);
    ui.add_enabled(enabled, egui::Checkbox::new(&mut v, tl!(label)).indeterminate(value.is_none())).on_hover_text(tl!(tip)).clicked()
}

/// [`check`] explained by `tip`.
pub(crate) fn check_tip(ui: &mut Ui, label: &str, value: bool, enabled: bool, tip: &str) -> bool {
    let mut v = value;
    ui.add_enabled(enabled, egui::Checkbox::new(&mut v, tl!(label))).on_hover_text(tl!(tip)).clicked()
}

/// `v` with `decimals` places, without trailing zeros.
fn format_number(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// The number at the start of `text` (a unit after it is left out); a comma reads as a point.
fn parse_number(text: &str) -> Option<f64> {
    let t = text.trim().replace(',', ".");
    let end = t.char_indices().find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && i == 0))).map_or(t.len(), |(i, _)| i);
    t[..end].parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A one-line text field that keeps what is typed while it has focus and commits it on Enter or
/// when it loses focus: the committed text, when it differs from `shown`.
fn committing_field(ui: &mut Ui, id: egui::Id, shown: &str, width: f32, rows: usize) -> Option<String> {
    let buf_id = id.with("editing");
    let mut text = ui.data(|d| d.get_temp::<String>(buf_id)).unwrap_or_else(|| shown.to_string());
    let edit = if rows > 1 { egui::TextEdit::multiline(&mut text).desired_rows(rows) } else { egui::TextEdit::singleline(&mut text) };
    let resp = ui.add(edit.id(id).desired_width(width));
    if resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(buf_id, text.clone()));
        return None;
    }
    ui.data_mut(|d| d.remove::<String>(buf_id));
    (resp.lost_focus() && text != shown).then_some(text)
}

/// A number field: `value` (empty when the selection's values differ, `None`) and `suffix`, to
/// `decimals` places. Returns the number typed once it is committed.
pub(crate) fn mixed_field(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    value: Option<f64>,
    suffix: &str,
    decimals: usize,
    width: f32,
) -> Option<f64> {
    let id = ui.make_persistent_id(id);
    let shown = value
        .map(|v| if suffix.is_empty() { format_number(v, decimals) } else { format!("{} {suffix}", format_number(v, decimals)) })
        .unwrap_or_default();
    committing_field(ui, id, &shown, width, 1).and_then(|t| parse_number(&t)).filter(|v| value.is_none_or(|old| (old - v).abs() > 1e-12))
}

/// A text field: `value` (empty when the selection's values differ). Returns the text typed once
/// it is committed.
pub(crate) fn text_field(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, value: Option<&str>, width: f32, rows: usize) -> Option<String> {
    let id = ui.make_persistent_id(id);
    committing_field(ui, id, value.unwrap_or(""), width, rows)
}

/// A colour's hex digits after a "#": the digits typed once committed.
pub(crate) fn hex_field(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, hex: &str) -> Option<String> {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new("#").color(t.text));
    let id = ui.make_persistent_id(id);
    committing_field(ui, id, hex, 62.0, 1).map(|s| s.trim().trim_start_matches('#').to_string())
}

/// A drop-down of `options` (English labels, translated), `current` shown: the index chosen.
pub(crate) fn dropdown(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, current: &str, options: &[&str], width: f32) -> Option<usize> {
    choose(ui, id, tl!(current), options.iter().map(|o| (tl!(o), *o == current)), width)
}

/// [`dropdown`] of names that are user data, shown as given.
pub(crate) fn dropdown_names(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, current: &str, options: &[&str], width: f32) -> Option<usize> {
    choose(ui, id, current, options.iter().map(|o| (*o, *o == current)), width)
}

fn choose<'a>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    current: &str,
    options: impl Iterator<Item = (&'a str, bool)>,
    width: f32,
) -> Option<usize> {
    use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
    let options: Vec<(&str, bool)> = options.collect();
    let shown = options.iter().position(|(_, on)| *on);
    let entries: Vec<Entry<usize>> = options.iter().enumerate().map(|(i, (label, _))| Entry::new(i, label.to_string())).collect();
    ui.scope(|ui| {
        ui.set_max_width(width);
        let picked = craft::ui::pickers::Select::new(current.to_string(), Bind::given(shown.unwrap_or(usize::MAX)), &entries)
            .id_salt(id)
            // A face that is none of the entries (a value with its source, "As the Fabric (Twill)")
            // shows as given.
            .placeholder(current.to_string())
            .sizing(craft::ui::contract::Sizing::FillWidth)
            .show(ui)
            .value()
            .copied();
        picked.filter(|i| Some(*i) != shown && *i < options.len())
    })
    .inner
}

/// A row of tabs (English labels, translated), `current` chosen: the tab clicked.
pub(crate) fn tab_bar(ui: &mut Ui, tabs: &[&str], current: usize) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        for (i, tab) in tabs.iter().enumerate() {
            if ui.add(egui::Button::selectable(i == current, tl!(tab))).clicked() && i != current {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// A popover under `resp`'s control, opened and closed by `toggle` (its click), closed by a click
/// elsewhere or Escape: what `content` returns while it is open.
pub(crate) fn popover<R>(resp: &Response, toggle: bool, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let ctx = resp.ctx.clone();
    let open_id = resp.id.with("popover-open");
    let mut open = ctx.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if toggle {
        open = !open;
    }
    if !open {
        ctx.data_mut(|d| d.insert_temp(open_id, false));
        return None;
    }
    let area = egui::Area::new(resp.id.with("popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(resp.rect.left_bottom() + vec2(0.0, 4.0))
        .show(&ctx, |ui| egui::Frame::popup(ui.style()).show(ui, content).inner);
    let clicked_elsewhere = !toggle && ctx.input(|i| i.pointer.any_click()) && !area.response.contains_pointer() && !resp.contains_pointer();
    if clicked_elsewhere || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        open = false;
    }
    ctx.data_mut(|d| d.insert_temp(open_id, open));
    Some(area.inner)
}
