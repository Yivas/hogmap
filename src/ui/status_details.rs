//! The whole status text, read in a session-only window instead of a tooltip.
//!
//! egui#4781 blocks a `ScrollArea` inside a tooltip, and the bar has to keep its height and its
//! selection readout, so the bar only summarises itself on hover and carries a compact, focusable
//! activator. The window is the one place the full detail is read: the wheel and PageUp/PageDown
//! scroll it, Escape closes it and gives the focus back to the activator, and nothing here is
//! persisted.

use eframe::egui::{self, Key, Modifiers};

use super::paint;
use super::text;
use super::theme::Theme;

/// Height cap: the window explains the map, so it never replaces it.
const MAX_HEIGHT: f32 = 168.0;
/// Room kept above and below the window for the bar and the map edge.
const VERTICAL_MARGIN: f32 = 96.0;
/// Width that keeps the detail's long sentences readable inside the map window.
const WIDTH: f32 = 380.0;
/// The activator is as tall as the status line it sits beside.
const ACTIVATOR_HEIGHT: f32 = 18.0;
const ACTIVATOR_WIDTH: f32 = 56.0;
/// One keyboard page, as a fraction of the visible text.
const PAGE: f32 = 0.85;

/// Session-only state of the status details window and of the activator that opens it.
#[derive(Default)]
pub(super) struct StatusDetails {
    open: bool,
    activator_top: f32,
    expanded: bool,
    /// Focus the disclosure on open and the report when it expands.
    focus: bool,
    /// Restore keyboard focus after closing the window.
    restore_focus: bool,
}

impl StatusDetails {
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// Closing leaves the scan and the unfolded folders alone: Escape here is the window's, not
    /// the map's.
    pub(super) fn close(&mut self) {
        self.open = false;
        self.expanded = false;
        self.focus = false;
        self.restore_focus = true;
    }

    /// The compact activator in the status bar: it opens the window on a click and on
    /// Enter/Space, and it takes the focus back when Escape closes the window.
    pub(super) fn activator(&mut self, ui: &mut egui::Ui, brief: &str) {
        let response = ui
            .add_sized(
                egui::vec2(ACTIVATOR_WIDTH, ACTIVATOR_HEIGHT),
                egui::Button::new(text::STATUS_DETAILS_ACTION).small(),
            )
            .on_hover_text(brief);
        self.activator_top = response.rect.top();
        if response.clicked() {
            self.open = true;
            self.focus = true;
        }
        if std::mem::take(&mut self.restore_focus) {
            response.request_focus();
        }
        if response.has_focus() {
            // The same ring the map's keyboard focus uses, so a focused control reads the same
            // everywhere in the window.
            paint::focus_ring(
                ui.painter(),
                response.rect,
                Theme::current(ui.ctx()).palette(),
            );
        }
    }

    /// The one non-modal window holding the status detail. `detail` is the text the bar already
    /// holds, so the window shows exactly the current status instead of a second copy of it.
    fn show(&mut self, context: &egui::Context, status: &super::StatusCache) {
        if !self.open {
            return;
        }
        let palette = Theme::current(context).palette();
        let mut viewport = context.content_rect();
        viewport.max.y = (self.activator_top - 8.0).clamp(viewport.top(), viewport.bottom());
        let max_height = (viewport.height() - VERTICAL_MARGIN).clamp(1.0, MAX_HEIGHT);
        let mut open = self.open;
        egui::Window::new(text::STATUS_DETAILS)
            .id(egui::Id::new("status-details"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(WIDTH.min(viewport.width()))
            .constrain_to(viewport)
            .pivot(egui::Align2::LEFT_BOTTOM)
            .default_pos(viewport.left_bottom() + egui::vec2(12.0, 0.0))
            .show(context, |ui| {
                ui.set_width(WIDTH.min(ui.available_width()));
                let toggle = ui.button(if self.expanded {
                    text::HIDE_REPORT
                } else {
                    text::SHOW_REPORT
                });
                if toggle.clicked() {
                    self.expanded = !self.expanded;
                    self.focus = true;
                }
                if !self.expanded {
                    if ui.is_visible() && std::mem::take(&mut self.focus) {
                        toggle.request_focus();
                    }
                    ui.add(egui::Label::new(&status.master).wrap());
                    if let Some(error) = status.error.as_ref().or(status.layout_error.as_ref()) {
                        ui.add(
                            egui::Label::new(error)
                                .truncate()
                                .show_tooltip_when_elided(false),
                        );
                    }
                    return;
                }
                let detail = status.detail.as_str();
                let report = egui::ScrollArea::vertical()
                    .id_salt("status-details-text")
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    // Repeated page keys should not queue animations.
                    .animated(false)
                    .show(ui, |ui| {
                        // Label normally underlines every focused line. Paint the same layout
                        // with one focus indicator around the visible part of the report.
                        let (pos, galley, content) = egui::Label::new(detail)
                            .wrap()
                            .selectable(false)
                            .sense(egui::Sense::click())
                            .layout_in_ui(ui);
                        content.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Label, true, detail)
                        });
                        ui.painter().galley(pos, galley, ui.visuals().text_color());
                        if content.clicked() {
                            content.request_focus();
                        }
                        // The first pass can be invisible while egui measures the window.
                        if ui.is_visible() && std::mem::take(&mut self.focus) {
                            content.request_focus();
                        }
                        let page = ui.clip_rect().height().max(1.0) * PAGE;
                        let step = if !content.has_focus() {
                            0.0
                        } else {
                            ui.input_mut(|input| {
                                if input.consume_key(Modifiers::NONE, Key::PageDown) {
                                    1.0
                                } else if input.consume_key(Modifiers::NONE, Key::PageUp) {
                                    -1.0
                                } else {
                                    0.0
                                }
                            })
                        };
                        if step != 0.0 {
                            ui.scroll_with_delta_animation(
                                egui::vec2(0.0, -step * page),
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                        content.has_focus()
                    });
                if report.inner {
                    paint::focus_ring(ui.painter(), report.inner_rect.expand(3.0), palette);
                }
                ui.label(
                    egui::RichText::new(text::STATUS_DETAILS_HELP)
                        .small()
                        .color(palette.secondary_text),
                );
            });
        if !open {
            // The title bar's close button asks for the same return of the focus as Escape.
            self.close();
        }
    }
}

impl super::HogMap {
    /// Draws the status details window from the status the bar has just drawn, so both show the
    /// same status of the same frame.
    pub(super) fn status_details_window(&mut self, context: &egui::Context) {
        if !self.status_details.is_open() {
            return;
        }
        if let Some(status) = &self.status_cache {
            self.status_details.show(context, status);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::HogMap;
    use hogmap::index::{Index, Kind, SizeMetric, Sizes, State};
    use hogmap::scan::{ScanGeneration, ScanReducer, Terminal};

    const SIZE: egui::Vec2 = egui::vec2(640.0, 360.0);

    /// A finished scan with a detail long enough to need a real vertical scroll.
    fn fixture(context: &egui::Context) -> HogMap {
        let mut index = Index::new("Fixture".into()).unwrap();
        index.set_state(index.root(), State::Complete).unwrap();
        for (name, bytes) in [("large.bin", 900_000_u64), ("small.bin", 10)] {
            index
                .insert(
                    index.root(),
                    name.into(),
                    Kind::File,
                    Sizes {
                        logical: Some(bytes),
                        allocated: Some(bytes),
                    },
                    None,
                    State::Complete,
                )
                .unwrap();
        }
        let reducer = ScanReducer::from_snapshot(ScanGeneration::new(1), index, Terminal::Finished);
        let mut app = HogMap::with_reducer(context.clone(), reducer);
        // The real detail is long: a finished scan carries a report, origin observations and the
        // reasons it owed the user, and the window has to scroll all of it.
        app.scan_report = Some(hogmap::scan_win::ScanReport {
            last_fallback_code: Some(hogmap::scan_win::SKIP_CLOUD_CODE),
            fallback_directories: 2,
            ..Default::default()
        });
        app.observations = Some(hogmap::scan_win::ScanOriginObservations {
            generation: ScanGeneration::new(1),
            started_at: std::time::SystemTime::now(),
            enumeration_finished_at: Some(std::time::SystemTime::now()),
            root: Err(hogmap::volume::OriginIssue::RootNotCaptured),
            directories: Default::default(),
            before: Err(hogmap::volume::OriginIssue::RootNotCaptured),
            after: Err(hogmap::volume::OriginIssue::ScanNotFinished),
            validation: Err(hogmap::volume::OriginIssue::ScanNotFinished),
        });
        app.rescan_reason = Some(text::RESCAN_FOLDER_APPEND_ONLY.to_owned());
        app.menu_notice = Some(text::GHOST_TOTALS.to_owned());
        app
    }

    fn frame(
        context: &egui::Context,
        app: &mut HogMap,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
                events,
                ..Default::default()
            },
            |ui| app.render(ui),
        )
    }

    fn key(key: Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(point: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    }

    /// A frame at a chosen time, so a hover can wait out egui's tooltip delay instead of
    /// depending on how long the machine takes to draw.
    fn frame_at(
        context: &egui::Context,
        app: &mut HogMap,
        events: Vec<egui::Event>,
        time: f64,
    ) -> egui::FullOutput {
        context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| app.render(ui),
        )
    }

    /// Every text a frame painted, in draw order.
    fn painted_texts(output: &egui::FullOutput) -> Vec<&str> {
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Whether a frame painted the hover summary, which is the only text ending in the
    /// activator's own name.
    fn hover_summary(output: &egui::FullOutput) -> Option<&str> {
        let suffix = format!(" · {}", text::STATUS_DETAILS_ACTION);
        painted_texts(output)
            .into_iter()
            .find(|text| text.ends_with(&suffix))
    }

    /// The screen rectangle of the named button, as the assistive tree reports it.
    fn button_rect(output: &egui::FullOutput, label: &str) -> egui::Rect {
        let node = output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("headless accessibility enabled")
            .nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| {
                node.role() == egui::accesskit::Role::Button && node.label() == Some(label)
            })
            .unwrap_or_else(|| panic!("missing button {label}"));
        let bounds = node.bounds().unwrap();
        egui::Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        )
    }

    /// Where the window paints the status text, and the text itself. The text is one galley, so
    /// its clipped shape is what the map window shows of it.
    fn detail_shapes<'a>(
        output: &'a egui::FullOutput,
        detail: &str,
    ) -> Vec<&'a egui::epaint::ClippedShape> {
        output
            .shapes
            .iter()
            .filter(|shape| match &shape.shape {
                egui::Shape::Text(text) => text.galley.job.text == detail,
                _ => false,
            })
            .collect()
    }

    /// The screen rectangle of the one text shape painted with `text` verbatim.
    fn text_rect(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
        let shapes = detail_shapes(output, text);
        assert!(shapes.len() <= 1, "{text} is painted once");
        shapes.first().and_then(|shape| match &shape.shape {
            egui::Shape::Text(text) => {
                Some(egui::Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
    }

    fn detail_position(output: &egui::FullOutput, detail: &str) -> f32 {
        let shapes = detail_shapes(output, detail);
        assert_eq!(
            shapes.len(),
            1,
            "the detail is painted once, by the window itself"
        );
        match &shapes[0].shape {
            egui::Shape::Text(text) => text.pos.y,
            _ => unreachable!(),
        }
    }

    fn detail_top_left(output: &egui::FullOutput, detail: &str) -> egui::Pos2 {
        match &detail_shapes(output, detail)[0].shape {
            egui::Shape::Text(text) => text.pos,
            _ => unreachable!(),
        }
    }

    #[test]
    fn the_activator_opens_the_window_which_scrolls_and_escape_returns_the_focus() {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = fixture(&context);
        frame(&context, &mut app, Vec::new());
        let output = frame(&context, &mut app, Vec::new());
        let settled = app.cache.as_ref().expect("map laid out").key.clone();
        let selected = app.selected;
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE);
        assert!(!app.status_details.is_open());

        // The activator is a named control on the status line, not a hidden shortcut: it shares
        // the band the bar draws its own text on, which sits above the notices strip.
        let activator = button_rect(&output, text::STATUS_DETAILS_ACTION);
        let master = app.status_cache.as_ref().unwrap().master.clone();
        let line = text_rect(&output, &master).expect("the status line is painted");
        assert!(
            activator.center().y >= line.min.y - 1.0 && activator.center().y <= line.max.y + 1.0,
            "the activator shares the status line's band: {activator:?} vs {line:?}"
        );
        assert!(
            viewport.contains_rect(activator),
            "the activator is inside the window: {activator:?}"
        );
        assert!(
            activator.min.y > SIZE.y * 0.8,
            "the activator lives in the bottom chrome: {activator:?}"
        );
        assert!(activator.width() > 1.0 && activator.height() > 1.0);

        // A click opens exactly one window, holding the detail the bar already computed.
        for pressed in [true, false] {
            let _ = frame(&context, &mut app, click(activator.center(), pressed));
        }
        let mut output = frame(&context, &mut app, Vec::new());
        assert!(app.status_details.is_open(), "the click opened the window");
        let detail = app.status_cache.as_ref().unwrap().detail.clone();
        assert!(detail_shapes(&output, &detail).is_empty());
        frame(&context, &mut app, Vec::new());
        let compact = context.memory(|memory| memory.area_rect(egui::Id::new("status-details")));
        let compact = compact.unwrap();
        assert!(
            compact.width() <= 410.0 && compact.height() <= 145.0,
            "{compact:?}"
        );
        assert!(compact.bottom() < activator.top());
        frame(&context, &mut app, vec![key(Key::Enter)]);
        output = frame(&context, &mut app, Vec::new());
        let painted = detail_position(&output, &detail);
        assert!(
            painted > 0.0 && painted < SIZE.y,
            "the detail is on screen: {painted}"
        );
        assert!(
            viewport.contains(detail_top_left(&output, &detail)),
            "the window is bounded to the viewport"
        );
        assert!(
            viewport.contains_rect(detail_shapes(&output, &detail)[0].clip_rect),
            "the window clips its text to the viewport"
        );

        // The window took the focus when it opened, so PageDown pages the text with no click
        // first: the keyboard reaches the detail as soon as it is shown.
        let _ = frame(&context, &mut app, Vec::new());
        let settled_output = frame(&context, &mut app, Vec::new());
        let shape = detail_shapes(&settled_output, &detail)[0];
        assert!(
            shape.shape.visual_bounding_rect().height() > shape.clip_rect.height(),
            "the settled text must overflow before testing paging"
        );
        let window = context.memory(|memory| memory.area_rect(egui::Id::new("status-details")));
        let window = window.unwrap();
        assert!(window.bottom() < activator.top());
        assert!(window.height() > compact.height() && window.height() <= 290.0);
        let egui::Shape::Text(report) = &shape.shape else {
            unreachable!()
        };
        assert!(report.underline.is_empty());
        let before_paging = detail_position(&settled_output, &detail);
        frame(&context, &mut app, vec![key(Key::PageDown)]);
        output = frame(&context, &mut app, Vec::new());
        let paged = detail_position(&output, &detail);
        assert!(
            paged < before_paging - 1.0,
            "PageDown paged the text: {before_paging} -> {paged}"
        );
        // PageUp is the way back.
        frame(&context, &mut app, vec![key(Key::PageUp)]);
        let returned = detail_position(&frame(&context, &mut app, Vec::new()), &detail);
        assert!(returned > paged, "PageUp paged back: {paged} -> {returned}");

        // The mouse wheel scrolls it like any other view, with the pointer over the text.
        let pointer = detail_shapes(&output, &detail)[0].clip_rect.center();
        for _ in 0..8 {
            output = frame(
                &context,
                &mut app,
                vec![
                    egui::Event::PointerMoved(pointer),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -30.0),
                        phase: egui::TouchPhase::Move,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        let wheeled = detail_position(&output, &detail);
        let shape = detail_shapes(&output, &detail)[0];
        let content = match &shape.shape {
            egui::Shape::Text(text) => text.galley.size().y,
            _ => unreachable!(),
        };
        assert!(
            wheeled < returned - 1.0,
            "the wheel scrolled the text up: {returned} -> {wheeled}; content {content} in {:?}",
            shape.clip_rect
        );

        // Escape closes the window and leaves the scan, the unfolded folders and the map alone.
        let terminal = app.reducer.terminal();
        output = frame(&context, &mut app, vec![key(Key::Escape)]);
        assert!(!app.status_details.is_open(), "Escape closed the window");
        assert!(
            detail_shapes(&output, &detail).is_empty(),
            "the closed window paints no detail"
        );
        assert!(!app.cancelled, "Escape did not cancel the scan");
        assert_eq!(app.reducer.terminal(), terminal);
        assert_eq!(
            app.cache.as_ref().unwrap().key,
            settled,
            "the map was not rebuilt"
        );
        assert_eq!(app.selected, selected, "the selection did not move");

        // The focus came back to the activator, so Enter reopens the same window without a mouse.
        frame(&context, &mut app, vec![key(Key::Enter)]);
        output = frame(&context, &mut app, Vec::new());
        assert!(
            app.status_details.is_open(),
            "Enter on the focused activator reopened the window"
        );
        assert!(detail_shapes(&output, &detail).is_empty());
        let output = frame(&context, &mut app, Vec::new());
        let show = button_rect(&output, text::SHOW_REPORT);
        for pressed in [true, false] {
            frame(&context, &mut app, click(show.center(), pressed));
        }
        let output = frame(&context, &mut app, Vec::new());
        assert_eq!(detail_shapes(&output, &detail).len(), 1);
    }

    #[test]
    fn the_status_hover_holds_one_short_line_and_never_the_whole_report() {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = fixture(&context);
        frame(&context, &mut app, Vec::new());
        let output = frame(&context, &mut app, Vec::new());
        let master = app.status_cache.as_ref().unwrap().master.clone();
        assert!(
            app.status_cache.as_ref().unwrap().detail.lines().count() > 3,
            "the detail carries the report the hover must not paint"
        );
        let line = text_rect(&output, &master).expect("the status line is painted");

        // The bar reports a layout failure in its whole detail, so the hover has to lead with
        // that failure instead of repeating the state the bar already shows.
        let key = app.cache.as_ref().expect("map laid out").key.clone();
        let layout_error = text::layout_error(
            SizeMetric::Logical,
            hogmap::treemap::LayoutError::InvalidRect,
            false,
        );
        app.layout_failure = Some(crate::ui::LayoutFailure {
            key,
            message: layout_error.clone(),
        });

        // The pointer arrives from elsewhere and then rests. egui wants a still pointer and a
        // delay, so the frames carry the time instead of the speed of the machine running them.
        let mut now = 1.0;
        let away = egui::pos2(2.0, 2.0);
        frame_at(
            &context,
            &mut app,
            vec![egui::Event::PointerMoved(away)],
            now,
        );
        now += 0.1;
        frame_at(
            &context,
            &mut app,
            vec![egui::Event::PointerMoved(line.center())],
            now,
        );
        let moved_at = now;
        // Nothing before the delay has elapsed, even with the pointer already on the line.
        for _ in 0..3 {
            now += 0.1;
            let output = frame_at(&context, &mut app, Vec::new(), now);
            assert_eq!(
                app.status_cache.as_ref().unwrap().layout_error.as_deref(),
                Some(layout_error.as_str()),
                "the bar reports the failure of the map it drew"
            );
            assert!(
                hover_summary(&output).is_none(),
                "no hover summary {:.1} s into the wait",
                now - moved_at
            );
        }
        let mut appeared = None;
        while now < 2.0 {
            now += 0.1;
            let output = frame_at(&context, &mut app, Vec::new(), now);
            if hover_summary(&output).is_some() {
                appeared = Some(output);
                break;
            }
        }
        let output = appeared.expect("the hover shows a summary once its delay elapses");
        let detail = app.status_cache.as_ref().unwrap().detail.clone();
        let brief = hover_summary(&output)
            .expect("the summary is painted by the hover")
            .to_owned();
        assert!(
            brief.contains(text::LAYOUT_ERROR),
            "the summary leads with the layout failure: {brief}"
        );
        // The report is the window's: the hover carries one line and never the whole detail.
        assert!(
            text_rect(&output, &detail).is_none(),
            "the hover painted the whole report"
        );
        assert!(
            !painted_texts(&output)
                .iter()
                .any(|text| text.contains(&detail)),
            "no painted text holds the whole detail"
        );

        // A scan failure leads over the layout one, and the hover still stays one line.
        app.error = Some("Scan failed: access denied\nFull report in Details".into());
        let mut scan_brief = None;
        for _ in 0..4 {
            now += 0.1;
            let output = frame_at(&context, &mut app, Vec::new(), now);
            if let Some(brief) = hover_summary(&output)
                && brief.starts_with("Scan failed")
            {
                let detail = &app.status_cache.as_ref().unwrap().detail;
                assert!(
                    text_rect(&output, detail).is_none(),
                    "the scan failure did not send the report to the hover"
                );
                scan_brief = Some(brief.to_owned());
                break;
            }
        }
        assert_eq!(
            scan_brief.as_deref(),
            Some("Scan failed: access denied… · Details"),
            "the hover follows the scan failure, not the layout one"
        );
    }

    /// A finished scan with one folder inside its root, so a primary click has something real to
    /// unfold before Escape has to choose what it closes.
    fn nested(context: &egui::Context) -> HogMap {
        let mut index = Index::new("Fixture".into()).unwrap();
        index.set_state(index.root(), State::Complete).unwrap();
        let folder = index
            .insert(
                index.root(),
                "alpha".into(),
                Kind::Directory,
                Sizes {
                    logical: None,
                    allocated: None,
                },
                None,
                State::Complete,
            )
            .unwrap();
        index
            .insert(
                folder,
                "inside.bin".into(),
                Kind::File,
                Sizes {
                    logical: Some(900_000),
                    allocated: Some(900_000),
                },
                None,
                State::Complete,
            )
            .unwrap();
        let reducer =
            ScanReducer::from_snapshot(ScanGeneration::new(11), index, Terminal::Finished);
        let mut app = HogMap::with_reducer(context.clone(), reducer);
        app.options.depth_levels = 1;
        app
    }

    #[test]
    fn escape_closes_one_thing_per_press_and_cancels_the_scan_last() {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = nested(&context);
        // A live producer: if a press reached the scan while the window or the fold was still up,
        // the assertions below would see it cancelled, which a finished fixture cannot show.
        let (_sender, receiver) = hogmap::scan::event_channel(1);
        app.receiver = Some(receiver);
        frame(&context, &mut app, Vec::new());
        frame(&context, &mut app, Vec::new());

        // Unfold the folder with the pointer, so the first press has the last thing the user did
        // to undo before it may stop the scan.
        let folder = app
            .reducer
            .index()
            .expect("indexed")
            .entries()
            .find(|(_, entry)| entry.name == std::ffi::OsStr::new("alpha"))
            .expect("the folder was indexed")
            .0;
        let cell = app
            .cache
            .as_ref()
            .expect("map laid out")
            .layout
            .placed
            .iter()
            .find(|placed| placed.node == hogmap::treemap::NodeRef::Entry(folder))
            .expect("the folder is drawn");
        let at = paint::rect(cell.header.unwrap_or(cell.rect)).center();
        for pressed in [true, false] {
            frame(&context, &mut app, click(at, pressed));
        }
        frame(&context, &mut app, Vec::new());
        assert_eq!(app.unfolded.len(), 1, "the click unfolded the folder");

        let output = frame(&context, &mut app, Vec::new());
        let activator = button_rect(&output, text::STATUS_DETAILS_ACTION);
        for pressed in [true, false] {
            frame(&context, &mut app, click(activator.center(), pressed));
        }
        assert!(
            app.status_details.is_open(),
            "the activator opened the window"
        );

        // One press: the window closes and the fold and the scan stay exactly as they were.
        frame(&context, &mut app, vec![key(Key::Escape)]);
        assert!(!app.status_details.is_open(), "Escape closed the window");
        assert_eq!(app.unfolded.len(), 1, "the unfolded folder stays open");
        assert!(app.receiver.is_some(), "the scan keeps its producer");
        assert!(!app.cancelled, "the first Escape did not cancel the scan");

        // The next press closes the fold the pointer opened, not the scan.
        frame(&context, &mut app, vec![key(Key::Escape)]);
        assert!(app.unfolded.is_empty(), "the fold closed");
        assert!(app.receiver.is_some(), "the scan still has its producer");
        assert!(!app.cancelled, "closing the fold did not cancel the scan");

        // Only the press after that stops the scan.
        frame(&context, &mut app, vec![key(Key::Escape)]);
        assert!(app.cancelled, "the last press cancelled the scan");
    }

    #[test]
    fn the_title_bar_close_button_gives_the_focus_back_like_escape() {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut app = fixture(&context);
        frame(&context, &mut app, Vec::new());
        let output = frame(&context, &mut app, Vec::new());
        let activator = button_rect(&output, text::STATUS_DETAILS_ACTION);
        for pressed in [true, false] {
            frame(&context, &mut app, click(activator.center(), pressed));
        }
        assert!(
            app.status_details.is_open(),
            "the activator opened the window"
        );
        let detail = app.status_cache.as_ref().unwrap().detail.clone();

        // The × of the title bar is the other way out of the window, so it has to return the
        // focus exactly as Escape does.
        let output = frame(&context, &mut app, Vec::new());
        let close = button_rect(&output, "Close window");
        assert!(
            !close.intersects(activator),
            "the × belongs to the window, not to the bar: {close:?} vs {activator:?}"
        );
        for pressed in [true, false] {
            frame(&context, &mut app, click(close.center(), pressed));
        }
        let output = frame(&context, &mut app, Vec::new());
        assert!(!app.status_details.is_open(), "the × closed the window");
        assert!(
            detail_shapes(&output, &detail).is_empty(),
            "the closed window paints no detail"
        );

        // The focus came back to the activator, so Enter reopens the window without a mouse.
        frame(&context, &mut app, vec![key(Key::Enter)]);
        let output = frame(&context, &mut app, Vec::new());
        assert!(
            app.status_details.is_open(),
            "Enter on the focused activator reopened the window"
        );
        assert!(detail_shapes(&output, &detail).is_empty());
    }
}
