//! The two fixed presentation themes. Their tokens colour painting and egui visuals only; layout
//! parameters, header heights and label thresholds never read them, so both themes produce the
//! same geometry for the same sample and viewport.

use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke};
use hogmap::filter::ClassColor;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapStyle {
    #[default]
    FlatColors,
    FileClasses,
}
impl MapStyle {
    pub fn other(self) -> Self {
        match self {
            Self::FlatColors => Self::FileClasses,
            Self::FileClasses => Self::FlatColors,
        }
    }
}

/// The chosen theme is the only state this module persists. Its key and value format are a
/// contract with the file eframe keeps in the user's application-data directory, so the value
/// carries an explicit version: a later format can be recognised, and anything that is not an
/// exact match for the current one keeps the default instead of being half-read.
const PREFERENCE_KEY: &str = "theme";
const PREFERENCE_VERSION: &str = "v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// A fill, the label colour chosen for it and, for leaf cells, the seam drawn on its right and
/// bottom edges. Each seam is a darker shade of its own fill so it separates siblings quietly;
/// tones without a seam (directories, non-matching entries) draw none. `mark` colours the state
/// marks painted on the fill: non-matching entries have none, so a dimmed cell keeps its fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tone {
    pub fill: Color32,
    pub text: Color32,
    pub seam: Option<Color32>,
    pub mark: Option<Color32>,
}

/// Directory header tones by nesting depth below the drawn root; deeper levels share the last.
pub const DEPTH_TONES: usize = 4;

pub struct Palette {
    pub chrome: Color32,
    pub secondary_text: Color32,
    pub separator: Color32,
    pub icon: Color32,
    pub disabled_icon: Color32,
    pub accent: Color32,
    pub tool_hover: Color32,
    pub tool_pressed: Color32,
    pub tool_selected: Color32,
    pub volume_header: Color32,
    pub volume_text: Color32,
    /// Shows between top-level cells and around the map.
    pub map_background: Color32,
    /// The waiting and empty messages drawn on `map_background`.
    pub message: Color32,
    pub directories: [Tone; DEPTH_TONES],
    pub file: Tone,
    pub classes: [Tone; 5],
    pub free: Tone,
    pub not_yet_scanned: Tone,
    pub aggregate: Tone,
    /// Partial, inaccessible and stale entries.
    pub incomplete: Tone,
    /// Non-matching entries while a highlight is active.
    pub dimmed: Tone,
    /// Entries whose highlight decision is unknown.
    pub undecided: Tone,
    /// Drawn above children, so it must read stronger than every seam.
    pub directory_border: Color32,
    /// Weaker than `selection` on every fill: hover is transient, selection is the state.
    pub hover: Color32,
    pub selection: Color32,
    /// Keyboard focus dashes, drawn over a solid `focus_backing` ring outside the control so the
    /// two-tone ring cannot be mistaken for a state mark or for the selection.
    pub focus: Color32,
    pub focus_backing: Color32,
    /// The groove of a persistent scroll bar, drawn on a window: a quiet step away from the
    /// window fill, under a thumb that carries the contrast.
    pub scroll_track: Color32,
}

const fn tone(fill: Color32, text: Color32, mark: Option<Color32>) -> Tone {
    Tone {
        fill,
        text,
        seam: None,
        mark,
    }
}

const fn seamed(fill: Color32, text: Color32, seam: Color32, mark: Option<Color32>) -> Tone {
    Tone {
        fill,
        text,
        seam: Some(seam),
        mark,
    }
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Black numerals and borders keep tags readable in either map theme/style.
pub const TAG_COLORS: [Color32; 4] = [rgb(0xF2A4A4), rgb(0xF1D66D), rgb(0x9ED6AC), rgb(0xA3CBF2)];

const DARK_CHROME: Color32 = rgb(0x1D2025);
const DARK_TEXT: Color32 = rgb(0xDADDE2);
const DARK_STATE_MARK: Color32 = rgb(0xE9D8B4);

const DARK: Palette = Palette {
    chrome: DARK_CHROME,
    secondary_text: rgb(0xA9B0B9),
    separator: rgb(0x3C454F),
    icon: rgb(0xE6E8EB),
    disabled_icon: rgb(0x626B77),
    accent: rgb(0x7CC4FF),
    tool_hover: rgb(0x353A42),
    tool_pressed: rgb(0x414852),
    tool_selected: rgb(0x28445C),
    volume_header: rgb(0x23445B),
    volume_text: rgb(0xECF5FC),
    map_background: rgb(0x0F1114),
    message: DARK_TEXT,
    directories: [
        tone(rgb(0x4E3820), rgb(0xF5EFE6), Some(DARK_STATE_MARK)),
        tone(rgb(0x5C4327), rgb(0xF5EFE6), Some(DARK_STATE_MARK)),
        tone(rgb(0x6A4E2E), rgb(0xF5EFE6), Some(DARK_STATE_MARK)),
        tone(rgb(0x785A35), rgb(0xF7F1E8), Some(DARK_STATE_MARK)),
    ],
    // Large files cover big areas, so the fill carries the map's centre. The earlier value read
    // as background once a cell reached gigabytes.
    file: seamed(
        rgb(0x35597A),
        rgb(0xEEF3F8),
        rgb(0x24405B),
        Some(DARK_STATE_MARK),
    ),
    classes: [
        seamed(
            rgb(0x35597A),
            rgb(0xEEF3F8),
            rgb(0x24405B),
            Some(DARK_STATE_MARK),
        ),
        seamed(
            rgb(0x305C48),
            rgb(0xEEF3F8),
            rgb(0x203F30),
            Some(DARK_STATE_MARK),
        ),
        seamed(
            rgb(0x60456E),
            rgb(0xEEF3F8),
            rgb(0x412E4C),
            Some(DARK_STATE_MARK),
        ),
        seamed(
            rgb(0x6A502A),
            rgb(0xEEF3F8),
            rgb(0x49371C),
            Some(DARK_STATE_MARK),
        ),
        seamed(
            rgb(0x6C424B),
            rgb(0xEEF3F8),
            rgb(0x4B2D33),
            Some(DARK_STATE_MARK),
        ),
    ],
    free: tone(rgb(0x315B3B), rgb(0xEEF5E8), None),
    not_yet_scanned: tone(rgb(0x42464D), rgb(0xEEF1F5), None),
    aggregate: seamed(
        rgb(0x4F416E),
        rgb(0xF1ECF8),
        rgb(0x342A4A),
        Some(DARK_STATE_MARK),
    ),
    incomplete: seamed(
        rgb(0x45484E),
        rgb(0xF0F1F3),
        rgb(0x2C2E33),
        Some(DARK_STATE_MARK),
    ),
    dimmed: tone(rgb(0x1F2226), rgb(0xA3AAB3), None),
    undecided: seamed(
        rgb(0x3D3826),
        rgb(0xE8E1C8),
        rgb(0x221F13),
        Some(DARK_STATE_MARK),
    ),
    directory_border: rgb(0x0F1114),
    hover: rgb(0xBCC3CC),
    selection: rgb(0xA9D6FF),
    focus: rgb(0xFFD45C),
    focus_backing: rgb(0x0F1114),
    scroll_track: rgb(0x14171B),
};

const LIGHT_STATE_MARK: Color32 = rgb(0x2E2418);

/// Four directory tones step by at least 1.18:1 in each theme; deeper levels reuse the fourth.
const LIGHT: Palette = Palette {
    chrome: rgb(0xF0F2F5),
    secondary_text: rgb(0x535D68),
    separator: rgb(0xB6BFC8),
    icon: rgb(0x263645),
    // Painted inside a disabled `Ui`, so egui fades it once more by `disabled_alpha`: this value
    // lands near 4.7:1 on `chrome` after that fade, against 11:1 for the enabled `icon`.
    disabled_icon: rgb(0x344050),
    accent: rgb(0x245F88),
    tool_hover: rgb(0xDEE6ED),
    tool_pressed: rgb(0xC4D4E2),
    tool_selected: rgb(0xD3E5F4),
    volume_header: rgb(0xDCEBF6),
    volume_text: rgb(0x153A55),
    map_background: Color32::from_gray(248),
    message: Color32::BLACK,
    directories: [
        tone(rgb(0xE8CBA7), Color32::BLACK, Some(LIGHT_STATE_MARK)),
        tone(rgb(0xD4B58F), Color32::BLACK, Some(LIGHT_STATE_MARK)),
        tone(rgb(0xC1A07A), Color32::BLACK, Some(LIGHT_STATE_MARK)),
        tone(rgb(0xB08E69), Color32::BLACK, Some(LIGHT_STATE_MARK)),
    ],
    file: seamed(
        rgb(0x9DC8E5),
        Color32::BLACK,
        rgb(0x7BA6C4),
        Some(LIGHT_STATE_MARK),
    ),
    classes: [
        seamed(
            rgb(0x9DC8E5),
            Color32::BLACK,
            rgb(0x7BA6C4),
            Some(LIGHT_STATE_MARK),
        ),
        seamed(
            rgb(0xA6D1B5),
            Color32::BLACK,
            rgb(0x82AA90),
            Some(LIGHT_STATE_MARK),
        ),
        seamed(
            rgb(0xC8B4DB),
            Color32::BLACK,
            rgb(0xA28EB7),
            Some(LIGHT_STATE_MARK),
        ),
        seamed(
            rgb(0xDBBF8C),
            Color32::BLACK,
            rgb(0xB39968),
            Some(LIGHT_STATE_MARK),
        ),
        seamed(
            rgb(0xD9ADB8),
            Color32::BLACK,
            rgb(0xB08791),
            Some(LIGHT_STATE_MARK),
        ),
    ],
    free: tone(rgb(0x90B76C), Color32::BLACK, None),
    not_yet_scanned: tone(rgb(0xCDCFD2), Color32::BLACK, None),
    aggregate: seamed(
        rgb(0xBEA6DA),
        Color32::BLACK,
        rgb(0x9A82B8),
        Some(LIGHT_STATE_MARK),
    ),
    incomplete: seamed(
        rgb(0xA6A6A6),
        Color32::BLACK,
        rgb(0x858585),
        Some(LIGHT_STATE_MARK),
    ),
    dimmed: tone(rgb(0xDEDEDE), Color32::BLACK, None),
    undecided: seamed(
        rgb(0xBBB7AC),
        Color32::BLACK,
        rgb(0x989488),
        Some(LIGHT_STATE_MARK),
    ),
    directory_border: rgb(0x66513A),
    hover: rgb(0x474747),
    selection: rgb(0x0D3B7A),
    focus: Color32::BLACK,
    focus_backing: Color32::WHITE,
    // egui's own track colour is white here, which disappears on the near-white window.
    scroll_track: rgb(0xD9DEE4),
};

impl Palette {
    pub fn class(&self, color: ClassColor) -> Tone {
        self.classes[match color {
            ClassColor::Blue => 0,
            ClassColor::Green => 1,
            ClassColor::Purple => 2,
            ClassColor::Amber => 3,
            ClassColor::Rose => 4,
        }]
    }
}

impl Theme {
    pub fn palette(self) -> &'static Palette {
        match self {
            Theme::Dark => &DARK,
            Theme::Light => &LIGHT,
        }
    }

    /// The theme egui is drawing with; `apply` is the only writer.
    pub fn current(context: &egui::Context) -> Self {
        match context.theme() {
            egui::Theme::Dark => Theme::Dark,
            egui::Theme::Light => Theme::Light,
        }
    }

    /// The stored form, such as `v1:dark`.
    pub fn to_stored(self) -> String {
        let name = match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        };
        format!("{PREFERENCE_VERSION}:{name}")
    }

    /// Reads exactly one of the two current values. A missing version, an unknown version or an
    /// unknown name returns `None`, so a corrupt or future value falls back to the default theme
    /// rather than guessing which theme it meant.
    pub fn from_stored(value: &str) -> Option<Self> {
        let (version, name) = value.split_once(':')?;
        if version != PREFERENCE_VERSION {
            return None;
        }
        match name {
            "dark" => Some(Theme::Dark),
            "light" => Some(Theme::Light),
            _ => None,
        }
    }

    /// The stored preference, or `None` on a fresh profile or after the value was lost or edited.
    pub fn load(storage: &dyn eframe::Storage) -> Option<Self> {
        Self::from_stored(&storage.get_string(PREFERENCE_KEY)?)
    }

    /// Writes the preference under the single key this app owns.
    pub fn store(self, storage: &mut dyn eframe::Storage) {
        storage.set_string(PREFERENCE_KEY, self.to_stored());
    }

    fn visuals(self) -> egui::Visuals {
        match self {
            Theme::Dark => dark_visuals(),
            Theme::Light => light_visuals(),
        }
    }
}

/// Installs both visual sets and selects `theme`, overriding the system preference. Call it from
/// the creation closure, before the first frame, and again before drawing after the View menu
/// changes the theme; the native window stays hidden until the first frame is painted, so that
/// frame already uses the restored choice.
pub fn apply(context: &egui::Context, theme: Theme) {
    context.set_visuals_of(egui::Theme::Dark, Theme::Dark.visuals());
    context.set_visuals_of(egui::Theme::Light, Theme::Light.visuals());
    context.set_theme(match theme {
        Theme::Dark => egui::Theme::Dark,
        Theme::Light => egui::Theme::Light,
    });
    context.all_styles_mut(|style| {
        style.animation_time = 0.1;
        style.spacing.item_spacing = egui::vec2(8.0, 4.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));
    });
}

/// Width of the persistent scroll bar, at rest and under the pointer alike.
const SCROLL_BAR_WIDTH: f32 = 8.0;
/// Kept between the scrolled text and the bar, so the bar never covers the end of a row.
const SCROLL_BAR_GAP: f32 = 4.0;
/// The thumb at rest. Full strength is kept for the pointer on the bar, so the two states differ.
const SCROLL_THUMB_OPACITY: f32 = 0.7;

/// Gives the scroll areas `ui` shows from here on a bar that stays drawn wherever the pointer is,
/// for a view that has to show that its text continues. egui 0.35 defaults to
/// `ScrollStyle::floating()`, whose track and thumb are fully transparent until the pointer
/// enters the area and only 2 points wide until it reaches the bar, so
/// `ScrollBarVisibility::AlwaysVisible` alone reserves a bar and paints nothing.
///
/// egui has no colours of its own for the bar: the track is `extreme_bg_color`, which this sets
/// for `ui` alone because text fields share it, and with `foreground_color` the thumb is the
/// widget text colour, `#E6E8EB` in the dark theme and grey 60 in the light one. At
/// `SCROLL_THUMB_OPACITY` over `Palette::scroll_track` the thumb lands on `#A7A9AD` and
/// `#6B6D6E`, both above 3:1 against the track and against the window fill around it.
pub fn persistent_scroll_bar(ui: &mut egui::Ui) {
    ui.spacing_mut().scroll = persistent_scroll_style();
    ui.visuals_mut().extreme_bg_color = Theme::current(ui.ctx()).palette().scroll_track;
}

/// The bar keeps floating rather than `solid()` because only a floating bar accepts an opacity;
/// its width is reserved all the same, so it sits beside the text and not over it.
fn persistent_scroll_style() -> egui::style::ScrollStyle {
    egui::style::ScrollStyle {
        floating: true,
        bar_width: SCROLL_BAR_WIDTH,
        floating_width: SCROLL_BAR_WIDTH,
        floating_allocated_width: SCROLL_BAR_WIDTH + SCROLL_BAR_GAP,
        foreground_color: true,
        dormant_background_opacity: 1.0,
        active_background_opacity: 1.0,
        interact_background_opacity: 1.0,
        dormant_handle_opacity: SCROLL_THUMB_OPACITY,
        active_handle_opacity: SCROLL_THUMB_OPACITY,
        interact_handle_opacity: 1.0,
        ..egui::style::ScrollStyle::floating()
    }
}

fn dark_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    let raised = rgb(0x24282E);
    let edge = rgb(0x30353C);
    visuals.panel_fill = DARK_CHROME;
    visuals.window_fill = raised;
    visuals.window_stroke = Stroke::new(1.0, rgb(0x3A3F47));
    visuals.window_corner_radius = CornerRadius::same(3);
    visuals.menu_corner_radius = CornerRadius::same(3);
    visuals.window_shadow = Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    visuals.popup_shadow = Shadow {
        offset: [0, 3],
        blur: 8,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    visuals.extreme_bg_color = rgb(0x14171B);
    visuals.faint_bg_color = rgb(0x22262B);
    visuals.code_bg_color = raised;
    visuals.weak_text_color = Some(rgb(0xA9B0B9));
    visuals.hyperlink_color = rgb(0x7CC4FF);
    visuals.error_fg_color = rgb(0xFF8A80);
    visuals.warn_fg_color = rgb(0xFFC266);
    visuals.selection.bg_fill = rgb(0x2C5A85);
    visuals.selection.stroke = Stroke::new(1.0, rgb(0xCFE6FF));
    visuals.text_cursor.stroke = Stroke::new(2.0, rgb(0xCFE6FF));

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = DARK_CHROME;
    widgets.noninteractive.weak_bg_fill = DARK_CHROME;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, edge);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, DARK_TEXT);
    widgets.inactive.bg_fill = rgb(0x2A2E35);
    widgets.inactive.weak_bg_fill = rgb(0x2A2E35);
    widgets.inactive.fg_stroke = Stroke::new(1.0, rgb(0xE6E8EB));
    widgets.hovered.bg_fill = rgb(0x353A42);
    widgets.hovered.weak_bg_fill = rgb(0x353A42);
    widgets.hovered.bg_stroke = Stroke::new(1.0, rgb(0x4E555F));
    widgets.hovered.fg_stroke = Stroke::new(1.5, rgb(0xF7F8FA));
    widgets.active.bg_fill = rgb(0x414852);
    widgets.active.weak_bg_fill = rgb(0x414852);
    widgets.active.bg_stroke = Stroke::new(1.0, rgb(0x7A828D));
    widgets.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);
    widgets.open.bg_fill = DARK_CHROME;
    widgets.open.weak_bg_fill = rgb(0x30353C);
    widgets.open.bg_stroke = Stroke::new(1.0, rgb(0x3A3F47));
    widgets.open.fg_stroke = Stroke::new(1.0, rgb(0xE6E8EB));
    visuals
}

fn light_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = LIGHT.chrome;
    visuals.window_corner_radius = CornerRadius::same(3);
    visuals.menu_corner_radius = CornerRadius::same(3);
    // egui derives hint text from translucent body text, about 3:1 on white; set an AA colour.
    visuals.weak_text_color = Some(rgb(0x5F6368));
    visuals.error_fg_color = rgb(0x961919);
    // egui fades everything in a disabled `Ui` by this factor. Its default 0.5 left disabled menu
    // items near 2.6:1 on the light surfaces; 0.75 keeps them above 4.5:1 while enabled text
    // still has about twice their contrast.
    visuals.disabled_alpha = 0.75;
    // Selected menu items. egui's pale default put 5:1 text on a fill only 1.5:1 from the menu;
    // these give 7:1 text on a fill 2:1 from the menu, the same separation as the dark theme.
    visuals.selection.bg_fill = rgb(0x74B5EA);
    visuals.selection.stroke = Stroke::new(1.0, rgb(0x06243D));
    visuals
}

/// WCAG 2.x contrast ratio between two opaque sRGB colours, from 1 to 21. Only the palette tests
/// need it: every pair is fixed at compile time.
#[cfg(test)]
fn contrast_ratio(first: Color32, second: Color32) -> f32 {
    let first = relative_luminance(first);
    let second = relative_luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

#[cfg(test)]
fn relative_luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

#[cfg(test)]
mod tests {
    use eframe::Storage as _;

    use super::*;

    const THEMES: [Theme; 2] = [Theme::Dark, Theme::Light];
    const TEXT_MINIMUM: f32 = 4.5;
    const GRAPHIC_MINIMUM: f32 = 3.0;
    /// Seams only separate siblings that already differ in size and label: visible, never louder
    /// than the structure. There is no WCAG number for this; the band is the design choice.
    const SEAM_MINIMUM: f32 = 1.35;
    const SEAM_MAXIMUM: f32 = 2.0;
    /// A selected menu item's fill against the menu behind it. The label carries the text
    /// contrast; this only keeps the fill from fading into the menu. A design choice, not WCAG.
    const SELECTED_FILL_MINIMUM: f32 = 2.0;
    /// Enabled controls keep at least this many times the contrast of their disabled form, so
    /// raising disabled contrast never makes the two states read alike.
    const DISABLED_STEP: f32 = 1.5;
    /// A scroll track against the window around it. The thumb carries the contrast; the track
    /// only has to read as the groove the thumb travels in. A design choice, not WCAG.
    const TRACK_MINIMUM: f32 = 1.2;

    /// What egui shows for `color` inside a disabled `Ui`: the painter multiplies the colour by
    /// `disabled_alpha` and the result blends over `background` in gamma space.
    fn disabled(visuals: &egui::Visuals, color: Color32, background: Color32) -> Color32 {
        background.blend(color.gamma_multiply(visuals.disabled_alpha()))
    }

    /// Every marked tone uses the same state-mark colour, so one of them stands for all.
    fn state_mark(palette: &Palette) -> Color32 {
        palette
            .incomplete
            .mark
            .expect("every theme defines a state-mark colour")
    }

    fn tones(palette: &Palette) -> Vec<(&'static str, Tone)> {
        let mut tones = vec![
            ("file", palette.file),
            ("aggregate", palette.aggregate),
            ("incomplete", palette.incomplete),
            ("dimmed", palette.dimmed),
            ("undecided", palette.undecided),
        ];
        tones.extend(palette.directories.iter().map(|tone| ("directory", *tone)));
        tones.extend(palette.classes.iter().map(|tone| ("class", *tone)));
        tones
    }

    #[test]
    fn contrast_ratio_matches_wcag_reference_values() {
        assert!((contrast_ratio(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(rgb(0x777777), rgb(0x777777)) - 1.0).abs() < 0.001);
        // #767676 is the commonly cited lightest grey that passes 4.5:1 on white.
        assert!((contrast_ratio(rgb(0x767676), Color32::WHITE) - 4.54).abs() < 0.01);
        assert!((contrast_ratio(rgb(0x777777), Color32::WHITE) - 4.48).abs() < 0.01);
    }

    #[test]
    fn every_map_label_meets_aa_against_its_fill() {
        for fill in TAG_COLORS {
            assert!(contrast_ratio(Color32::BLACK, fill) >= TEXT_MINIMUM);
        }
        for theme in THEMES {
            for style in [MapStyle::FlatColors, MapStyle::FileClasses] {
                for (name, tone) in tones(theme.palette()).into_iter().chain([
                    ("Free space", theme.palette().free),
                    ("Not yet scanned estimate", theme.palette().not_yet_scanned),
                ]) {
                    let ratio = contrast_ratio(tone.text, tone.fill);
                    println!("{theme:?} {style:?} {name} label contrast={ratio:.3}:1");
                    assert!(
                        ratio >= TEXT_MINIMUM,
                        "{theme:?} {style:?} {name}: {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn adjacent_directory_levels_have_deliberate_measured_steps() {
        for theme in THEMES {
            for pair in theme.palette().directories.windows(2) {
                let ratio = contrast_ratio(pair[0].fill, pair[1].fill);
                println!("{theme:?} adjacent depth contrast={ratio:.3}:1");
                assert!(ratio >= 1.18, "{theme:?}: {ratio:.3}");
            }
        }
    }

    #[test]
    fn interaction_and_state_marks_stand_out_from_every_fill() {
        for theme in THEMES {
            let palette = theme.palette();
            let marks = [
                ("state mark", state_mark(palette)),
                ("hover", palette.hover),
                ("selection", palette.selection),
                ("focus", palette.focus),
            ];
            for (fill_name, tone) in tones(palette) {
                for (mark_name, mark) in marks {
                    let ratio = contrast_ratio(mark, tone.fill);
                    assert!(
                        ratio >= GRAPHIC_MINIMUM,
                        "{theme:?} {mark_name} on {fill_name}: {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn hover_reads_weaker_than_selection_on_every_fill() {
        for theme in THEMES {
            let palette = theme.palette();
            for (name, tone) in tones(palette) {
                let hover = contrast_ratio(palette.hover, tone.fill);
                let selection = contrast_ratio(palette.selection, tone.fill);
                assert!(
                    hover < selection,
                    "{theme:?} {name}: hover {hover:.2}, selection {selection:.2}"
                );
            }
        }
    }

    #[test]
    fn focus_dashes_stand_out_from_their_backing() {
        for theme in THEMES {
            let palette = theme.palette();
            let ratio = contrast_ratio(palette.focus, palette.focus_backing);
            assert!(ratio >= GRAPHIC_MINIMUM, "{theme:?}: {ratio:.2}");
        }
    }

    #[test]
    fn only_leaf_tones_that_can_match_carry_seams() {
        for theme in THEMES {
            let palette = theme.palette();
            for tone in [
                palette.file,
                palette.aggregate,
                palette.incomplete,
                palette.undecided,
            ] {
                assert!(tone.seam.is_some(), "{theme:?}: {tone:?}");
            }
            assert_eq!(palette.dimmed.seam, None, "{theme:?}");
            for tone in palette.directories {
                assert_eq!(tone.seam, None, "{theme:?}");
            }
        }
    }

    #[test]
    fn state_marks_follow_the_painted_tone() {
        for theme in THEMES {
            let palette = theme.palette();
            let mark = state_mark(palette);
            for (name, tone) in tones(palette) {
                let expected = if name == "dimmed" { None } else { Some(mark) };
                assert_eq!(tone.mark, expected, "{theme:?} {name}");
            }
        }
    }

    #[test]
    fn every_seam_is_visible_but_subtle_against_its_own_fill() {
        for theme in THEMES {
            for (name, tone) in tones(theme.palette()) {
                if let Some(seam) = tone.seam {
                    let ratio = contrast_ratio(seam, tone.fill);
                    assert!(
                        (SEAM_MINIMUM..=SEAM_MAXIMUM).contains(&ratio),
                        "{theme:?} {name}: {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn directory_borders_read_stronger_than_every_seam() {
        for theme in THEMES {
            let palette = theme.palette();
            for (name, tone) in tones(palette) {
                if let Some(seam) = tone.seam {
                    let border = contrast_ratio(palette.directory_border, tone.fill);
                    let seam = contrast_ratio(seam, tone.fill);
                    assert!(
                        border > seam,
                        "{theme:?} {name}: border {border:.2}, seam {seam:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn chrome_text_meets_aa_in_both_themes() {
        for theme in THEMES {
            let visuals = theme.visuals();
            let widgets = &visuals.widgets;
            let pairs = [
                ("text", visuals.text_color(), visuals.panel_fill),
                (
                    "hint",
                    visuals.weak_text_color(),
                    visuals.text_edit_bg_color(),
                ),
                ("weak", visuals.weak_text_color(), visuals.panel_fill),
                ("error", visuals.error_fg_color, visuals.panel_fill),
                ("menu", visuals.text_color(), visuals.window_fill),
                (
                    "button",
                    widgets.inactive.text_color(),
                    widgets.inactive.weak_bg_fill,
                ),
                (
                    "hovered button",
                    widgets.hovered.text_color(),
                    widgets.hovered.weak_bg_fill,
                ),
                (
                    "pressed button",
                    widgets.active.text_color(),
                    widgets.active.weak_bg_fill,
                ),
                (
                    "map message",
                    theme.palette().message,
                    theme.palette().map_background,
                ),
            ];
            for (name, text, background) in pairs {
                let ratio = contrast_ratio(text, background);
                assert!(ratio >= TEXT_MINIMUM, "{theme:?} {name}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn desktop_chrome_tokens_keep_text_and_controls_legible() {
        for theme in THEMES {
            let palette = theme.palette();
            for (name, foreground, background, minimum) in [
                (
                    "secondary",
                    palette.secondary_text,
                    palette.chrome,
                    TEXT_MINIMUM,
                ),
                (
                    "volume",
                    palette.volume_text,
                    palette.volume_header,
                    TEXT_MINIMUM,
                ),
                (
                    "header accent",
                    palette.accent,
                    palette.volume_header,
                    GRAPHIC_MINIMUM,
                ),
                ("focus", palette.focus, palette.chrome, GRAPHIC_MINIMUM),
            ] {
                let ratio = contrast_ratio(foreground, background);
                println!("{theme:?} {name}: {ratio:.2}:1");
                assert!(ratio >= minimum, "{theme:?} {name}: {ratio:.2}");
            }
            for (name, fill) in [
                ("drive idle", palette.chrome),
                ("drive hover", palette.tool_hover),
                ("drive selected", palette.tool_selected),
            ] {
                let ratio = contrast_ratio(palette.secondary_text, fill);
                println!("{theme:?} {name}: {ratio:.2}:1");
                assert!(ratio >= TEXT_MINIMUM, "{theme:?} {name}: {ratio:.2}");
            }
            for (name, fill) in [
                ("idle", palette.chrome),
                ("hover", palette.tool_hover),
                ("pressed", palette.tool_pressed),
                ("selected", palette.tool_selected),
            ] {
                let ratio = contrast_ratio(palette.icon, fill);
                println!("{theme:?} icon {name}: {ratio:.2}:1");
                assert!(ratio >= TEXT_MINIMUM, "{theme:?} icon {name}: {ratio:.2}");
            }
        }
    }

    /// Light theme only: the dark theme keeps egui's default fade and its own `disabled_icon`.
    #[test]
    fn light_disabled_controls_stay_readable_and_weaker_than_enabled_ones() {
        let visuals = Theme::Light.visuals();
        let palette = Theme::Light.palette();
        let text = visuals.widgets.inactive.text_color();
        let button = visuals.widgets.inactive.weak_bg_fill;
        let mut cases = Vec::new();
        for (surface_name, surface) in [
            ("menu", visuals.window_fill()),
            ("panel", visuals.panel_fill),
        ] {
            // Menu items and checkbox labels sit directly on the surface.
            cases.push((
                "label",
                surface_name,
                disabled(&visuals, text, surface),
                surface,
                contrast_ratio(text, surface),
            ));
            // A framed button fades its own fill as well as its label.
            let fill = disabled(&visuals, button, surface);
            cases.push((
                "button",
                surface_name,
                disabled(&visuals, text, fill),
                fill,
                contrast_ratio(text, button),
            ));
        }
        // Toolbar icons and captions use `disabled_icon` inside a disabled `Ui`.
        cases.push((
            "toolbar",
            "chrome",
            disabled(&visuals, palette.disabled_icon, palette.chrome),
            palette.chrome,
            contrast_ratio(palette.icon, palette.chrome),
        ));
        for (name, surface_name, foreground, background, enabled) in cases {
            let ratio = contrast_ratio(foreground, background);
            println!(
                "Light disabled {name} on {surface_name}: {ratio:.2}:1, enabled {enabled:.2}:1"
            );
            assert!(
                ratio >= TEXT_MINIMUM,
                "{name} on {surface_name}: {ratio:.2}"
            );
            assert!(
                ratio * DISABLED_STEP <= enabled,
                "{name} on {surface_name}: disabled {ratio:.2}, enabled {enabled:.2}"
            );
        }
    }

    #[test]
    fn selected_menu_items_are_legible_and_stand_out_from_the_menu() {
        for theme in THEMES {
            let visuals = theme.visuals();
            let fill = visuals.selection.bg_fill;
            let text = contrast_ratio(visuals.selection.stroke.color, fill);
            let separation = contrast_ratio(fill, visuals.window_fill());
            println!("{theme:?} selected item: text {text:.2}:1, fill {separation:.2}:1");
            assert!(text >= TEXT_MINIMUM, "{theme:?}: {text:.2}");
            assert!(
                separation >= SELECTED_FILL_MINIMUM,
                "{theme:?}: {separation:.2}"
            );
        }
    }

    /// The bar is painted as egui paints it: an opaque track, then the thumb in the widget's text
    /// colour at the state's opacity, blended in gamma space.
    #[test]
    fn the_persistent_scroll_bar_is_drawn_at_rest_and_its_thumb_stands_out() {
        let scroll = persistent_scroll_style();
        // Only a floating bar reads these opacities; at egui's default of zero it is invisible
        // until the pointer enters the area.
        assert!(scroll.floating && scroll.foreground_color);
        assert!(scroll.dormant_background_opacity >= 1.0);
        assert!(scroll.active_background_opacity >= 1.0);
        assert!(scroll.interact_background_opacity >= 1.0);
        // Clearly wider than egui's 2-point resting bar, and steady under the pointer.
        assert!(scroll.floating_width >= 6.0);
        assert!((scroll.bar_width - scroll.floating_width).abs() < f32::EPSILON);
        // The bar has room of its own, so it never covers the text it scrolls.
        assert!(scroll.allocated_width() > scroll.bar_width);
        for theme in THEMES {
            let visuals = theme.visuals();
            let widgets = &visuals.widgets;
            let track = theme.palette().scroll_track;
            let groove = contrast_ratio(track, visuals.window_fill());
            println!("{theme:?} scroll track {track:?} on window: {groove:.2}:1");
            assert!(groove >= TRACK_MINIMUM, "{theme:?} track: {groove:.2}");
            for (state, color, opacity) in [
                (
                    "rest",
                    widgets.inactive.fg_stroke.color,
                    scroll.dormant_handle_opacity,
                ),
                (
                    "pointer in the report",
                    widgets.inactive.fg_stroke.color,
                    scroll.active_handle_opacity,
                ),
                (
                    "pointer on the thumb",
                    widgets.hovered.fg_stroke.color,
                    scroll.interact_handle_opacity,
                ),
                (
                    "dragged",
                    widgets.active.fg_stroke.color,
                    scroll.interact_handle_opacity,
                ),
            ] {
                let thumb = track.blend(color.gamma_multiply(opacity));
                for (name, background) in [("track", track), ("window", visuals.window_fill())] {
                    let ratio = contrast_ratio(thumb, background);
                    println!("{theme:?} scroll thumb {thumb:?} at {state} on {name}: {ratio:.2}:1");
                    assert!(
                        ratio >= GRAPHIC_MINIMUM,
                        "{theme:?} thumb at {state} on {name}: {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_persistent_scroll_bar_restyles_only_the_ui_it_is_given() {
        for theme in THEMES {
            let context = egui::Context::default();
            apply(&context, theme);
            let _ = context.run_ui(egui::RawInput::default(), |ui| {
                let shared = ui.visuals().extreme_bg_color;
                ui.scope(|ui| {
                    persistent_scroll_bar(ui);
                    assert_eq!(ui.spacing().scroll, persistent_scroll_style());
                    assert_eq!(
                        ui.visuals().extreme_bg_color,
                        theme.palette().scroll_track,
                        "{theme:?}"
                    );
                });
                // Text fields outside that `Ui` keep the background the theme gave them.
                assert_eq!(ui.visuals().extreme_bg_color, shared, "{theme:?}");
                assert_eq!(
                    ui.ctx().global_style().visuals.extreme_bg_color,
                    shared,
                    "{theme:?}"
                );
            });
        }
    }

    fn pass_with_system_theme(context: &egui::Context, system: egui::Theme) {
        let input = egui::RawInput {
            system_theme: Some(system),
            ..Default::default()
        };
        let _ = context.run_ui(input, |_| {});
    }

    #[test]
    fn the_default_dark_theme_overrides_a_light_system_preference() {
        let context = egui::Context::default();
        pass_with_system_theme(&context, egui::Theme::Light);
        // Without `apply`, egui follows the reported system theme.
        assert_eq!(context.theme(), egui::Theme::Light);
        apply(&context, Theme::default());
        pass_with_system_theme(&context, egui::Theme::Light);
        assert_eq!(Theme::current(&context), Theme::Dark);
        let visuals = &context.global_style().visuals;
        assert_eq!(visuals.panel_fill, rgb(0x1D2025));
        assert_eq!(visuals.weak_text_color, Some(rgb(0xA9B0B9)));
    }

    #[test]
    fn the_light_theme_overrides_a_dark_system_preference() {
        let context = egui::Context::default();
        apply(&context, Theme::Light);
        pass_with_system_theme(&context, egui::Theme::Dark);
        assert_eq!(Theme::current(&context), Theme::Light);
        let visuals = &context.global_style().visuals;
        // Both values exist only in the light visuals.
        assert_eq!(visuals.weak_text_color, Some(rgb(0x5F6368)));
        assert_eq!(visuals.error_fg_color, rgb(0x961919));
    }

    #[derive(Default)]
    struct MemoryStorage(std::collections::HashMap<String, String>);

    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }

        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }

        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }

        fn flush(&mut self) {}
    }

    #[test]
    fn the_stored_preference_round_trips_between_the_two_themes() {
        assert_eq!(Theme::Dark.to_stored(), "v1:dark");
        assert_eq!(Theme::Light.to_stored(), "v1:light");
        for theme in THEMES {
            assert_eq!(Theme::from_stored(&theme.to_stored()), Some(theme));
        }
    }

    #[test]
    fn unknown_or_corrupt_values_are_rejected() {
        for value in [
            "",
            "dark",
            "light",
            "v1",
            "v1:",
            "v1:Dark",
            "v1:sepia",
            "v1:dark ",
            " v1:dark",
            "v1:dark:extra",
            "1:dark",
            ":dark",
        ] {
            assert_eq!(Theme::from_stored(value), None, "{value:?}");
        }
    }

    #[test]
    fn a_future_version_is_not_read_as_the_current_one() {
        assert_eq!(Theme::from_stored("v2:dark"), None);
        assert_eq!(Theme::from_stored("v2:light"), None);
    }

    #[test]
    fn storage_holds_the_theme_under_one_key_and_survives_saving_current() {
        let mut storage = MemoryStorage::default();
        assert_eq!(Theme::load(&storage), None);

        let context = egui::Context::default();
        apply(&context, Theme::Light);
        Theme::current(&context).store(&mut storage);
        assert_eq!(storage.0.len(), 1);
        assert_eq!(
            storage.0.get(PREFERENCE_KEY).map(String::as_str),
            Some("v1:light")
        );
        assert_eq!(Theme::load(&storage), Some(Theme::Light));

        storage.set_string(PREFERENCE_KEY, "v1:sepia".to_owned());
        assert_eq!(Theme::load(&storage), None);
        assert_eq!(Theme::load(&storage).unwrap_or_default(), Theme::Dark);
    }
}
