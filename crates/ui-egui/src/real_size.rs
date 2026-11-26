//! View › Real Size and the screen density it zooms by. The density is the one View › Calibrate
//! Real Size… measured (Preferences › General › Screen Resolution for Real Size, `screenPpi`, in
//! device pixels per inch) when it is set; else the host's reading of the display's size
//! ([`crate::Services::screen_ppi`]); else the system's reference density, 96 points to an inch
//! at its display scale, which is only roughly to scale. A calibrated density is also the one
//! Display Print Size at 100% Zoom counts from ([`crate::VectorcraftApp::print_ppi_of`]).

use serde_json::{Value, json};

use crate::VectorcraftApp;

/// The screen resolutions View › Calibrate Real Size… takes, device pixels per inch; outside them
/// Preferences' Screen Resolution for Real Size reads as not calibrated.
pub(crate) const PPI_RANGE: std::ops::RangeInclusive<f64> = 30.0..=1200.0;

/// The display's device pixels per screen point, without the app's own UI scaling: what an inch of
/// device pixels is divided by to give the screen points it takes.
pub(crate) fn native_ppp(app: &VectorcraftApp) -> f32 {
    app.ui_ctx.as_ref().map_or(1.0, |c| c.pixels_per_point() / c.zoom_factor().max(0.1)).max(0.1)
}

/// The calibrated density in screen points per inch: Preferences' `screenPpi` (device pixels per
/// inch) at the display's scale `native_ppp`, when it is set.
pub(crate) fn calibrated_points(pref: f64, native_ppp: f32) -> Option<f64> {
    (pref.is_finite() && PPI_RANGE.contains(&pref)).then(|| pref / f64::from(native_ppp.max(0.1)))
}

/// The screen's density for View › Real Size in device pixels per inch, and whether it was
/// calibrated: the calibration, else the host's reading of the display, else 96 points to an inch.
pub(crate) fn screen_ppi(app: &VectorcraftApp) -> (f64, bool) {
    let pref = app.session.prefs.screen_ppi;
    let native = f64::from(native_ppp(app));
    if pref.is_finite() && PPI_RANGE.contains(&pref) {
        return (pref, true);
    }
    let points = app.services.screen_ppi.ppi().filter(|p| p.is_finite() && *p > 0.0).unwrap_or(crate::state::REFERENCE_PPI);
    (points * native, false)
}

/// The view zoom at which a document shows at its true size: a document inch (72 points) covers
/// `ppi` device pixels, `native_ppp` of them to a screen point.
pub(crate) fn real_size_zoom(ppi: f64, native_ppp: f32) -> f64 {
    (ppi / 72.0 / f64::from(native_ppp.max(0.1))).clamp(0.0313, 640.0)
}

/// View › Real Size (`view.realSize`): zoom so a millimetre of the document is a millimetre on the
/// screen, centred on the selection, else on the art, else on the navigator's artboard →
/// {zoom, ppi, calibrated}.
pub(crate) fn real_size(app: &mut VectorcraftApp) -> Result<Value, String> {
    let (ppi, calibrated) = screen_ppi(app);
    let zoom = real_size_zoom(ppi, native_ppp(app));
    let current = app.view().map_or(0, |v| v.artboard);
    let st = app.session.active().ok_or("no document")?;
    let target = st
        .doc
        .bounds_of(&st.selection.objects, true)
        .or_else(|| st.doc.art_bounds())
        .or_else(|| st.doc.artboards.get(current).or(st.doc.artboards.first()).map(|a| a.rect));
    let v = app.view_mut().ok_or("no document")?;
    if let Some(t) = target {
        v.center = t.center();
    }
    v.zoom = zoom;
    // A true size, not a fit: a later reading of the display keeps it.
    v.fit_zoom = None;
    v.fitted = true;
    Ok(json!({ "zoom": zoom, "ppi": ppi, "calibrated": calibrated }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A calibrated density counts in device pixels: a denser display scale shows the same inch in
    /// fewer screen points, and so needs less zoom.
    #[test]
    fn the_true_size_zoom_follows_the_density_and_the_display_scale() {
        assert!(real_size_zoom(180.0, 1.0) > real_size_zoom(120.0, 1.0), "a denser screen zooms in further");
        assert!(real_size_zoom(180.0, 2.0) < real_size_zoom(180.0, 1.0), "a larger display scale needs less zoom");
        assert_eq!(calibrated_points(0.0, 1.0), None, "0 is not calibrated");
        assert_eq!(calibrated_points(5000.0, 1.0), None, "out of range is not calibrated");
        assert!(calibrated_points(192.0, 2.0) < calibrated_points(192.0, 1.0));
    }

    /// View › Real Size centres on the art and zooms by the calibration when there is one, else by
    /// the reference density; a calibrated screen denser than it shows the art bigger.
    #[test]
    fn real_size_centres_on_the_art_at_the_calibrated_density() {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        app.session.execute("file.new", &json!({"width": 200, "height": 100})).unwrap();
        app.session.execute("shape.rectangle", &json!({"x": 20, "y": 20, "width": 40, "height": 30})).unwrap();
        app.session.execute("select.none", &json!({})).unwrap();
        let r = app.run("view.realSize", json!({})).unwrap();
        assert_eq!(r["calibrated"], json!(false));
        let reference = app.view().unwrap().zoom;
        app.run("prefs.set", json!({"key": "screenPpi", "value": 180})).unwrap();
        let r = app.run("view.realSize", json!({})).unwrap();
        assert_eq!((r["ppi"].as_f64(), r["calibrated"].as_bool()), (Some(180.0), Some(true)));
        let v = app.view().unwrap();
        assert!(v.zoom > reference, "{} at 180 ppi, {reference} at the reference density", v.zoom);
        let art = app.session.active().unwrap().doc.art_bounds().unwrap();
        assert_eq!(v.center, art.center());
    }
}
