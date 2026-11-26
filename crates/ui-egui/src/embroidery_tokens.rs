//! The colours the embroidery panels, the Sew Order player and Stitch Preview draw with, read from
//! the theme's tokens ([`craft::ui::style::StyleCx`]), so every theme applies.

use craft::ui::style::StyleCx;
use egui::Color32;

/// The theme colours the embroidery UI uses, named for what it draws with them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tokens {
    /// Body text.
    pub text: Color32,
    /// Secondary text: hints, units, captions.
    pub text_dim: Color32,
    /// Values and labels that stand out from body text.
    pub text_strong: Color32,
    /// The accent: the chosen stitch, the needle, outlines waiting to be sewn.
    pub accent: Color32,
    /// Lines between sections.
    pub divider: Color32,
    /// A field's or swatch's edge.
    pub input_border: Color32,
    /// A field's fill.
    pub input: Color32,
    /// A row or button under the pointer.
    pub hover: Color32,
    /// The chosen row.
    pub row_selected: Color32,
    /// The panel's background.
    pub panel: Color32,
    /// Errors (a check that fails, a swatch that failed).
    pub error: Color32,
    /// Warnings.
    pub warning: Color32,
    /// Success (a sew-out swatch that passed).
    pub success: Color32,
}

impl Tokens {
    /// The colours of the theme `ctx` shows.
    pub fn get(ctx: &egui::Context) -> Self {
        StyleCx::with_root(ctx, |s| {
            let c = &s.tokens.color;
            Self {
                text: s.color(c.text.normal).egui(),
                text_dim: s.color(c.text.muted).egui(),
                text_strong: s.color(c.text.normal).egui(),
                accent: s.color(c.accent.solid).egui(),
                divider: s.color(c.line.divider).egui(),
                input_border: s.color(c.line.control_edge).egui(),
                input: s.color(c.surface.control).egui(),
                hover: s.color(c.state.hover).egui(),
                row_selected: s.color(c.state.selected).egui(),
                panel: s.color(c.surface.panel).egui(),
                error: s.color(c.status.bad.solid).egui(),
                warning: s.color(c.status.warn.solid).egui(),
                success: s.color(c.status.good.solid).egui(),
            }
        })
    }
}
