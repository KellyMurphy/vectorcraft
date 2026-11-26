//! View › Calibrate Real Size…: measures the screen's true density for View › Real Size. The
//! dialog draws a bar as long as a reference the user holds against the screen (a bank card's
//! width, 85.60 mm by ISO/IEC 7810 ID-1, or 100 mm of a ruler) at the density it has; dragging the
//! bar's end until it matches the reference, or typing what the bar measures, sets the density.
//! OK keeps it as Preferences › General › Screen Resolution for Real Size (`screenPpi`); Reset
//! goes back to not calibrated (the host's reading of the display, else the system's reference
//! density), which OK stores as 0.
//!
//! The dialog's key on the host is `calibrateRealSize`. Fields: `ppi` (device pixels per inch), `reference` (`card` | `ruler`), `measured` (mm, text,
//! what the bar measures; applied with Apply) and `auto` (not calibrated: OK stores 0).

use craft::ui::contract::Bind;
use craft::ui::patterns::form_dialogs::{CustomContext, DialogFields, FieldValue, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use craft::ui::runtime::env::Label;
use serde_json::{Value, json};

use crate::VectorcraftApp;
use crate::embroidery_tokens::Tokens;
use crate::real_size::PPI_RANGE;

/// The dialog's key on the host.
pub(crate) const KIND: &str = "calibrateRealSize";

/// The references, their lengths in mm.
const CARD_MM: f64 = 85.60;
const RULER_MM: f64 = 100.0;

fn reference_mm(fields: &DialogFields) -> f64 {
    if fields.text("reference") == Some("ruler") { RULER_MM } else { CARD_MM }
}

fn round(ppi: f64) -> f64 {
    (ppi * 10.0).round() / 10.0
}

/// The density in the fields, kept within the range calibration takes.
fn ppi(fields: &DialogFields) -> f64 {
    let v = fields.number("ppi").or_else(|| fields.int("ppi").map(|i| i as f64)).unwrap_or(96.0);
    if v.is_finite() { v.clamp(*PPI_RANGE.start(), *PPI_RANGE.end()) } else { 96.0 }
}

/// Sets the density (calibrated from now on).
fn set_ppi(fields: &mut DialogFields, ppi: f64) {
    if ppi.is_finite() {
        fields.set("ppi", FieldValue::Number(round(ppi.clamp(*PPI_RANGE.start(), *PPI_RANGE.end()))));
        fields.set("auto", FieldValue::Bool(false));
    }
}

/// The density View › Real Size uses now, and whether it is calibrated.
fn in_use(app: &VectorcraftApp) -> (f64, bool) {
    let (ppi, calibrated) = crate::real_size::screen_ppi(app);
    (round(ppi), calibrated)
}

/// The rows. `uncalibrated` is the density Reset goes back to.
fn params(uncalibrated: f64, opened_ppi: f64) -> Vec<Param> {
    let refs = vec![("card".to_owned(), Label::from(tl!("Bank Card Width (85.60 mm)"))), ("ruler".to_owned(), Label::from(tl!("100 mm on a Ruler")))];
    vec![
        Param::new("reference", tl!("Reference"), ParamKind::radio(refs, Some("card".to_owned()))),
        Param::custom("bar", tl!("Reference"), bar_row).full_width(),
        Param::new("ppi", tl!("Resolution:"), ParamKind::number(Some(*PPI_RANGE.start()), Some(*PPI_RANGE.end()), opened_ppi, 0.1, 1)),
        Param::custom("measured", tl!("The Bar Measures:"), measured_row),
        Param::custom("auto", "", move |ui, fields, cx| status_row(ui, fields, cx, uncalibrated)).full_width(),
    ]
}

/// The hint and the bar: the reference's length at the fields' density, with a handle at its end
/// that sets the density as it is dragged.
fn bar_row(ui: &mut egui::Ui, fields: &mut DialogFields, _cx: &mut CustomContext) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let ppp = ui.ctx().pixels_per_point().max(0.1);
    let hint = tl!("Hold the card or ruler against the screen and drag the end of the bar until the bar is exactly as long.");
    ui.add(egui::Label::new(egui::RichText::new(hint).color(t.text_dim)).wrap());
    ui.add_space(8.0);
    let mm = reference_mm(fields);
    let len = (mm / 25.4 * ppi(fields) / f64::from(ppp)) as f32;
    let height = 28.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(len + 16.0, height + 14.0), egui::Sense::hover());
    let bar = egui::Rect::from_min_size(rect.min, egui::vec2(len, height));
    let painter = ui.painter_at(rect);
    painter.rect_filled(bar, 2.0, t.accent.gamma_multiply(0.35));
    painter.rect_stroke(bar, 2.0, egui::Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
    // A tick every 10 mm, longer every 50.
    let per_mm = len / mm as f32;
    let mut k = 0;
    while (k as f32) * 10.0 <= mm as f32 + 0.01 {
        let x = bar.left() + k as f32 * 10.0 * per_mm;
        let h = if k % 5 == 0 { height * 0.6 } else { height * 0.35 };
        painter.line_segment([egui::pos2(x, bar.bottom()), egui::pos2(x, bar.bottom() - h)], egui::Stroke::new(1.0, t.text));
        k += 1;
    }
    // The handle at the bar's end.
    let handle = egui::Rect::from_center_size(egui::pos2(bar.right(), bar.center().y), egui::vec2(12.0, height + 10.0));
    let id = ui.make_persistent_id("calibrate-handle");
    let r = ui.interact(handle, id, egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    painter.rect_filled(handle.shrink2(egui::vec2(3.0, 0.0)), 2.0, if r.hovered() || r.dragged() { t.accent } else { t.text });
    if r.dragged() {
        let new_len = f64::from((len + r.drag_delta().x).max(20.0));
        set_ppi(fields, new_len * f64::from(ppp) * 25.4 / mm);
    }
    response.union(r)
}

/// What the bar measures, typed, and Apply, which sets the density from it.
fn measured_row(ui: &mut egui::Ui, fields: &mut DialogFields, _cx: &mut CustomContext) -> egui::Response {
    ui.horizontal(|ui| {
        use craft::ui::contract::{Props as _, Show as _};
        let mut text = fields.text("measured").unwrap_or_default().to_string();
        let shown = craft::ui::text::TextField::new(tl!("The Bar Measures"), Bind::given(text.clone())).id_salt("measured").width_chars(8).show(ui);
        if let Some(typed) = shown.value() {
            text = typed.clone();
            fields.set("measured", FieldValue::Text(text.clone()));
        }
        let edit = shown.response.clone();
        ui.label("mm");
        let measured = text.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
        let ok = measured.is_finite() && measured > 1.0;
        if ui.add_enabled(ok, egui::Button::new(tl!("Apply"))).clicked() {
            // The bar drew `mm` at this density but measures `measured`.
            let (now, mm) = (ppi(fields), reference_mm(fields));
            set_ppi(fields, now * mm / measured);
            fields.set("measured", FieldValue::Text(String::new()));
        }
        edit
    })
    .inner
}

/// Not calibrated, said so; else Reset, which goes back to it.
fn status_row(ui: &mut egui::Ui, fields: &mut DialogFields, _cx: &mut CustomContext, uncalibrated: f64) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    if fields.bool("auto") == Some(true) {
        return ui.label(egui::RichText::new(tl!("Not calibrated: the system's display scale is assumed.")).color(t.text_dim));
    }
    let r = ui.button(tl!("Reset"));
    if r.clicked() {
        fields.set("ppi", FieldValue::Number(uncalibrated));
        fields.set("measured", FieldValue::Text(String::new()));
        fields.set("auto", FieldValue::Bool(true));
    }
    r
}

/// What OK stores as `screenPpi`: 0 when not calibrated, else the density.
fn stored(fields: &DialogFields, opened_ppi: f64) -> f64 {
    let value = ppi(fields);
    // A density typed into the Resolution field calibrates too.
    if fields.bool("auto") == Some(true) && (value - opened_ppi).abs() < 0.05 { 0.0 } else { value }
}

/// Open the dialog on the density View › Real Size uses now.
pub(crate) fn open(app: &mut VectorcraftApp) -> Result<Value, String> {
    let ctx = app.ui_ctx.clone().ok_or("no window")?;
    let (ppi_now, calibrated) = in_use(app);
    let pref = app.session.prefs.screen_ppi;
    app.session.prefs.screen_ppi = 0.0;
    let (uncalibrated, _) = in_use(app);
    app.session.prefs.screen_ppi = pref;
    let fields = DialogFields::from_pairs([
        ("ppi", FieldValue::Number(ppi_now)),
        ("reference", FieldValue::Text("card".into())),
        ("measured", FieldValue::Text(String::new())),
        ("auto", FieldValue::Bool(!calibrated)),
    ]);
    let dialog = HostedParamDialog::new(&ctx, KIND, fields, move |fields| {
        ParamDialog::new(KIND, tl!("Calibrate Real Size"), params(uncalibrated, ppi_now)).values(Bind::bound(fields))
    });
    let ok = move |app: &mut VectorcraftApp, result: &ParamResult| -> Result<(), String> {
        let value = stored(&result.fields, ppi_now);
        app.run("prefs.set", json!({ "key": "screenPpi", "value": value }))?;
        Ok(())
    };
    super::host::open_held(app, dialog, ok).ok_or("no window")?;
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(pairs: &[(&str, FieldValue)]) -> DialogFields {
        DialogFields::from_pairs(pairs.iter().cloned())
    }

    /// A bar that measures less than the reference means a denser screen; values out of range are
    /// held in, and what OK stores is 0 only while the dialog is still not calibrated.
    #[test]
    fn a_measured_bar_sets_the_density_and_out_of_range_values_are_held_in() {
        let mut f = fields(&[("ppi", FieldValue::Number(100.0)), ("reference", FieldValue::Text("ruler".into())), ("auto", FieldValue::Bool(true))]);
        assert_eq!(stored(&f, 100.0), 0.0, "not calibrated");
        // A 100 mm bar drawn at 100 ppi that measures 80 mm: the screen is denser, 125 ppi.
        let (now, mm) = (ppi(&f), reference_mm(&f));
        set_ppi(&mut f, now * mm / 80.0);
        assert_eq!(ppi(&f), 125.0);
        assert_eq!(f.bool("auto"), Some(false));
        assert_eq!(stored(&f, 100.0), 125.0);
        set_ppi(&mut f, 5.0);
        assert_eq!(ppi(&f), 30.0);
        f.set("ppi", FieldValue::Number(f64::NAN));
        assert_eq!(ppi(&f), 96.0);
        // A density typed over the uncalibrated one calibrates.
        let typed = fields(&[("ppi", FieldValue::Number(140.0)), ("auto", FieldValue::Bool(true))]);
        assert_eq!(stored(&typed, 96.0), 140.0);
    }

    /// The menu item opens the dialog on the density in use; OK stores it as Screen Resolution for
    /// Real Size.
    #[test]
    fn the_menu_item_opens_the_dialog_and_ok_stores_the_density() {
        let mut app = crate::testing::windowed(VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default()));
        crate::menus::invoke(&mut app, "view.calibrateRealSize", json!({}));
        let (ctx, host) = (app.ui_ctx.clone().unwrap(), app.dialogs().unwrap());
        let entry = host.with(|h| h.open_dialogs().into_iter().find(|d| d.key.as_deref() == Some(KIND))).expect("the dialog opens");
        let shown = entry.fields.unwrap();
        assert_eq!(shown["auto"], json!(true), "{shown}");
        host.with(|h| h.set_json_field(&ctx, entry.id, "ppi", json!(189.7))).unwrap();
        host.with(|h| h.set_json_field(&ctx, entry.id, "auto", json!(false))).unwrap();
        host.with(|h| h.confirm_by_id(&ctx, entry.id));
        crate::dialogs::host::pump(&mut app, &ctx);
        assert_eq!(app.session.prefs.screen_ppi, 189.7);
    }
}
