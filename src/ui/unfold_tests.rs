//! Primary-click unfolding: headless frames with real pointer and key events, no window, no disk.
use super::*;
use hogmap::index::{Kind, Sizes};
use hogmap::scan::{Batch, DirectoryOutcome, NodeKey, ScanEvent, ScanEventKind, ScanRecord};

const SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

/// `Synthetic / alpha { beta { gamma }, inside.bin }, outside.bin`, drawn one level deep, so every
/// click has a closed folder to open and a file outside it to close it with.
fn app(context: &egui::Context) -> HogMap {
    let generation = ScanGeneration::new(7);
    let mut app = HogMap::with_reducer(context.clone(), ScanReducer::new(generation));
    let mut batch = Batch::new();
    for (key, parent, name, kind, allocated) in [
        (1, None, "Synthetic", Kind::Directory, None),
        (2, Some(1), "alpha", Kind::Directory, None),
        (3, Some(2), "beta", Kind::Directory, None),
        (4, Some(3), "gamma", Kind::File, Some(100)),
        (5, Some(2), "inside.bin", Kind::File, Some(100)),
        (6, Some(1), "outside.bin", Kind::File, Some(100)),
    ] {
        assert!(batch.push(ScanRecord {
            key: NodeKey::new(key),
            parent: parent.map(NodeKey::new),
            name: name.into(),
            kind,
            sizes: Sizes {
                logical: allocated.map(|n| n / 2),
                allocated,
            },
            identity: allocated.map(|_| hogmap::index::FileIdentity {
                volume: 1,
                file: key as u128,
            }),
        }));
    }
    for key in [1, 2, 3] {
        assert!(batch.push_outcome(DirectoryOutcome {
            key: NodeKey::new(key),
            code: None,
        }));
    }
    let (sender, receiver) = event_channel(4);
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Batch(batch),
        })
        .unwrap();
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Terminal(Terminal::Finished),
        })
        .unwrap();
    app.reducer.drain(&receiver, 4096);
    app.chooser.open = false;
    app.options.depth_levels = 1;
    app
}

fn frame(app: &mut HogMap, events: Vec<egui::Event>, time: f64) {
    let context = app.context.clone();
    let _ = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| app.map(ui),
    );
}

fn press(app: &mut HogMap, position: egui::Pos2, time: f64) {
    frame(app, vec![egui::Event::PointerMoved(position)], time);
    for pressed in [true, false] {
        frame(
            app,
            vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            }],
            time,
        );
    }
    // The click changes the chain; the map rebuilds on the frame after it.
    frame(app, vec![], time + 0.05);
}

fn click(app: &mut HogMap, position: egui::Pos2, time: f64) {
    press(app, position, time);
}

fn node(app: &HogMap, name: &str) -> NodeRef {
    NodeRef::Entry(
        app.reducer
            .index()
            .unwrap()
            .entries()
            .find(|(_, entry)| entry.name == std::ffi::OsStr::new(name))
            .unwrap()
            .0,
    )
}

fn id(app: &HogMap, name: &str) -> EntryId {
    match node(app, name) {
        NodeRef::Entry(id) => id,
        _ => unreachable!("named entries are entries"),
    }
}

fn drawn(app: &HogMap, node: NodeRef) -> bool {
    app.cache
        .as_ref()
        .is_some_and(|cache| cache.layout.placed.iter().any(|cell| cell.node == node))
}

fn point(app: &HogMap, node: NodeRef) -> egui::Pos2 {
    let cell = app
        .cache
        .as_ref()
        .unwrap()
        .layout
        .placed
        .iter()
        .find(|cell| cell.node == node)
        .unwrap();
    paint::rect(cell.header.unwrap_or(cell.rect)).center()
}

/// A point inside the folder's content, away from its band, so what sits under it changes when the
/// folder unfolded.
fn interior(app: &HogMap, node: NodeRef) -> egui::Pos2 {
    let cell = app
        .cache
        .as_ref()
        .unwrap()
        .layout
        .placed
        .iter()
        .find(|cell| cell.node == node)
        .unwrap();
    paint::rect(cell.content).center()
}

fn fixture(context: &egui::Context) -> HogMap {
    theme::apply(context, Theme::Dark);
    let mut app = app(context);
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);
    app
}

#[test]
fn a_primary_click_unfolds_the_folder_inside_its_own_cell() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let alpha = node(&app, "alpha");
    assert!(!drawn(&app, node(&app, "beta")), "it starts closed");
    let at = point(&app, alpha);
    click(&mut app, at, 0.1);
    assert_eq!(app.selected, Some(alpha), "the click also selects");
    assert_eq!(app.unfolded, vec![(id(&app, "alpha"), 1)]);
    assert!(
        drawn(&app, node(&app, "beta")),
        "the content appears inside the clicked cell"
    );
    assert_eq!(
        app.history.current(),
        Location::default(),
        "unfolding is not navigating"
    );
}

#[test]
fn a_click_on_a_folder_inside_keeps_going_down() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let alpha = node(&app, "alpha");
    let at = point(&app, alpha);
    click(&mut app, at, 0.1);
    let beta = node(&app, "beta");
    let inner = point(&app, beta);
    click(&mut app, inner, 0.4);
    assert_eq!(
        app.unfolded,
        vec![(id(&app, "alpha"), 1), (id(&app, "beta"), 1)],
        "the inner folder unfolds once and keeps its parent"
    );
    assert!(drawn(&app, node(&app, "gamma")));
    assert_eq!(app.selected, Some(beta));
}

#[test]
fn a_file_inside_the_chain_keeps_it_unfolded() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    let inside = point(&app, node(&app, "inside.bin"));
    click(&mut app, inside, 0.4);
    assert_eq!(
        app.unfolded,
        vec![(id(&app, "alpha"), 1)],
        "a file inside is not outside the chain"
    );
    assert_eq!(app.selected, Some(node(&app, "inside.bin")));
}

#[test]
fn a_click_outside_closes_what_was_unfolded() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    let outside = point(&app, node(&app, "outside.bin"));
    click(&mut app, outside, 0.4);
    assert!(app.unfolded.is_empty(), "a click outside closes the chain");
    assert_eq!(app.selected, Some(node(&app, "outside.bin")));
    assert!(!drawn(&app, node(&app, "beta")));
}

#[test]
fn a_click_on_the_drawn_root_closes_the_chain_instead_of_deepening_it() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    let root_cell = NodeRef::Entry(app.reducer.index().unwrap().root());
    let band = point(&app, root_cell);
    click(&mut app, band, 0.4);
    assert!(
        app.unfolded.is_empty(),
        "the root of the drawing is never a chain entry"
    );
    assert_eq!(app.selected, Some(root_cell));
}

#[test]
fn a_double_click_navigates_and_closes_the_chain() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let alpha = node(&app, "alpha");
    // Press inside the folder, not on its band: once it unfolds, that point belongs to a child, so
    // a second click there only navigates because it resolves against the recorded target. Pressing
    // the band would land on the same control and the test would pass without the guard.
    let inner = interior(&app, alpha);
    press(&mut app, inner, 0.1);
    assert!(!app.unfolded.is_empty(), "the first click unfolds");
    press(&mut app, inner, 0.2);
    assert!(app.unfolded.is_empty(), "navigation clears the chain");
    let expected = id(&app, "alpha");
    assert_eq!(
        app.history.current(),
        Location::directory(app.reducer.index().unwrap(), expected),
        "it opens the folder that was clicked, not the child now under the pointer"
    );
}

#[test]
fn a_file_inside_any_chain_entry_keeps_the_whole_chain() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    let inner = point(&app, node(&app, "beta"));
    click(&mut app, inner, 0.4);
    let chain = vec![(id(&app, "alpha"), 1), (id(&app, "beta"), 1)];
    assert_eq!(app.unfolded, chain);
    // `inside.bin` hangs from `alpha`, not from the deepest entry: the user decided that a file
    // inside the chain keeps it visible because it is not outside.
    let file = point(&app, node(&app, "inside.bin"));
    click(&mut app, file, 0.7);
    assert_eq!(app.unfolded, chain, "a file inside the chain keeps it");
}

#[test]
fn a_directory_tooltip_only_promises_the_gestures_that_work() {
    let directory = text::tooltip(
        "Folder",
        "1.0 KiB",
        "Complete",
        SizeMetric::Logical,
        true,
        true,
    );
    assert!(directory.contains("Click to unfold"));
    assert!(directory.contains("Double-click to open"));
    let root = text::tooltip(
        "Folder",
        "1.0 KiB",
        "Complete",
        SizeMetric::Logical,
        true,
        false,
    );
    assert!(
        !root.contains("Click to unfold"),
        "the drawn root never unfolds"
    );
    assert!(
        root.contains("Double-click to open"),
        "but a double click on it still opens it"
    );
}

#[test]
fn closing_the_chain_with_a_file_says_nothing_about_empty_folders() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    let outside = point(&app, node(&app, "outside.bin"));
    click(&mut app, outside, 0.4);
    assert!(app.unfolded.is_empty());
    assert!(
        app.menu_notice.is_none(),
        "closing the chain is a visible result, not an ignored click"
    );
}

/// `Synthetic / wide { a.bin … l.bin }, other.bin`: `wide` is large enough to be drawn, and none of
/// its twelve children can clear the minimum cell area.
fn crowded(context: &egui::Context) -> HogMap {
    let generation = ScanGeneration::new(11);
    let mut app = HogMap::with_reducer(context.clone(), ScanReducer::new(generation));
    let mut batch = Batch::new();
    assert!(batch.push(ScanRecord {
        key: NodeKey::new(1),
        parent: None,
        name: "Synthetic".into(),
        kind: Kind::Directory,
        sizes: Sizes::default(),
        identity: None,
    }));
    assert!(batch.push(ScanRecord {
        key: NodeKey::new(2),
        parent: Some(NodeKey::new(1)),
        name: "wide".into(),
        kind: Kind::Directory,
        sizes: Sizes::default(),
        identity: None,
    }));
    for key in 3..15 {
        assert!(batch.push(ScanRecord {
            key: NodeKey::new(key),
            parent: Some(NodeKey::new(2)),
            name: format!("f{key}.bin").as_str().into(),
            kind: Kind::File,
            sizes: Sizes {
                logical: Some(50),
                allocated: Some(100),
            },
            identity: Some(hogmap::index::FileIdentity {
                volume: 1,
                file: key as u128,
            }),
        }));
    }
    assert!(batch.push(ScanRecord {
        key: NodeKey::new(15),
        parent: Some(NodeKey::new(1)),
        name: "other.bin".into(),
        kind: Kind::File,
        sizes: Sizes {
            logical: Some(600),
            allocated: Some(1200),
        },
        identity: Some(hogmap::index::FileIdentity {
            volume: 1,
            file: 15,
        }),
    }));
    for key in [1, 2] {
        assert!(batch.push_outcome(DirectoryOutcome {
            key: NodeKey::new(key),
            code: None,
        }));
    }
    let (sender, receiver) = event_channel(4);
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Batch(batch),
        })
        .unwrap();
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Terminal(Terminal::Finished),
        })
        .unwrap();
    app.reducer.drain(&receiver, 4096);
    app.chooser.open = false;
    app.options.depth_levels = 1;
    // Wide still clears this, each of its twelve children cannot.
    app.options.minimum_area = 60_000.0;
    app
}

#[test]
fn a_folder_whose_children_cannot_fit_says_so() {
    let context = egui::Context::default();
    theme::apply(&context, Theme::Dark);
    let mut app = crowded(&context);
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);
    let wide = node(&app, "wide");
    let at = point(&app, wide);
    click(&mut app, at, 0.1);
    assert_eq!(
        app.menu_notice.as_deref(),
        Some(text::UNFOLD_NOTHING),
        "the click could not draw a single child cell, and the status line says why"
    );
}

#[test]
fn escape_closes_the_chain_before_its_other_jobs() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    assert!(!app.unfolded.is_empty());
    let context = app.context.clone();
    let _ = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(0.5),
            events: vec![egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::default(),
            }],
            ..Default::default()
        },
        |_ui| app.shortcuts(&context),
    );
    assert!(app.unfolded.is_empty(), "Escape closes the chain");
    assert!(
        !app.cancelled,
        "it stops nothing when there is nothing to unfold"
    );
}

#[test]
fn a_folder_without_a_header_band_is_not_counted_as_its_own_child() {
    // Without a header the folder's content equals its rectangle, so a containment test alone would
    // count the folder itself and the D4 notice could never fire (header height 0 is a valid
    // option). The folder is excluded by identity instead.
    let context = egui::Context::default();
    let mut app = crowded(&context);
    app.options.header_height = 0.0;
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);
    let wide = id(&app, "wide");
    let index = app.reducer.index().unwrap();
    let layout = &app.cache.as_ref().unwrap().layout;
    assert_eq!(
        drawn_below(layout, index, wide),
        0,
        "none of its children is drawn, and the folder does not count as one"
    );
}

#[test]
fn asking_again_for_a_level_that_cannot_be_drawn_still_says_so() {
    let context = egui::Context::default();
    theme::apply(&context, Theme::Dark);
    let mut app = crowded(&context);
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);
    let wide = node(&app, "wide");
    let at = point(&app, wide);
    click(&mut app, at, 0.1);
    assert_eq!(app.menu_notice.as_deref(), Some(text::UNFOLD_NOTHING));
    // A second click on the same folder asks for one more level that still cannot be drawn: it must
    // be explained too, not only the first one.
    click(&mut app, at, 0.4);
    assert_eq!(app.menu_notice.as_deref(), Some(text::UNFOLD_NOTHING));
}

#[test]
fn a_click_that_removes_levels_never_claims_nothing_happened() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let alpha = point(&app, node(&app, "alpha"));
    click(&mut app, alpha, 0.1);
    let beta = point(&app, node(&app, "beta"));
    click(&mut app, beta, 0.4);
    assert_eq!(
        app.unfolded,
        vec![(id(&app, "alpha"), 1), (id(&app, "beta"), 1)]
    );
    // Clicking `alpha` again truncates `beta` and raises `alpha`: fewer levels are drawn than
    // before, which is a visible change, so the status line must stay quiet.
    click(&mut app, alpha, 0.7);
    assert_eq!(app.unfolded, vec![(id(&app, "alpha"), 2)]);
    assert!(app.menu_notice.is_none());
}

/// `Synthetic / top { a { a1 }, b { b1 } }`: two sibling folders at the same depth, so a chain can
/// replace one for the other without changing its length.
fn siblings(context: &egui::Context) -> HogMap {
    let generation = ScanGeneration::new(13);
    let mut app = HogMap::with_reducer(context.clone(), ScanReducer::new(generation));
    let mut batch = Batch::new();
    for (key, parent, name, kind, allocated) in [
        (1, None, "Synthetic", Kind::Directory, None),
        (2, Some(1), "top", Kind::Directory, None),
        (3, Some(2), "a", Kind::Directory, None),
        (4, Some(3), "a1.bin", Kind::File, Some(100)),
        (5, Some(2), "b", Kind::Directory, None),
        (6, Some(5), "b1.bin", Kind::File, Some(100)),
    ] {
        assert!(batch.push(ScanRecord {
            key: NodeKey::new(key),
            parent: parent.map(NodeKey::new),
            name: name.into(),
            kind,
            sizes: Sizes {
                logical: allocated.map(|n| n / 2),
                allocated,
            },
            identity: allocated.map(|_| hogmap::index::FileIdentity {
                volume: 1,
                file: key as u128,
            }),
        }));
    }
    for key in [1, 2, 3, 5] {
        assert!(batch.push_outcome(DirectoryOutcome {
            key: NodeKey::new(key),
            code: None,
        }));
    }
    let (sender, receiver) = event_channel(4);
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Batch(batch),
        })
        .unwrap();
    sender
        .send(ScanEvent {
            generation,
            event: ScanEventKind::Terminal(Terminal::Finished),
        })
        .unwrap();
    app.reducer.drain(&receiver, 4096);
    app.chooser.open = false;
    app.options.depth_levels = 1;
    app
}

#[test]
fn swapping_an_entry_for_its_sibling_never_claims_nothing_happened() {
    let context = egui::Context::default();
    theme::apply(&context, Theme::Dark);
    let mut app = siblings(&context);
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);
    let top = point(&app, node(&app, "top"));
    // Far enough apart not to pair as a double click, which would navigate instead.
    click(&mut app, top, 0.1);
    click(&mut app, top, 0.6);
    assert_eq!(app.unfolded, vec![(id(&app, "top"), 2)]);
    // Raising the level drew a1 and b1, a generation below `top`'s direct children: the click
    // added something, so nothing may claim it did not.
    assert!(
        app.menu_notice.is_none(),
        "a level drawn one generation down is still a new level"
    );
    let a = point(&app, node(&app, "a"));
    click(&mut app, a, 1.1);
    assert_eq!(app.unfolded, vec![(id(&app, "top"), 2), (id(&app, "a"), 1)]);
    // `b` replaces `a`: the chain keeps its length but the map redraws a whole branch, so the click
    // changed something and nothing may claim otherwise.
    let b = point(&app, node(&app, "b"));
    click(&mut app, b, 1.6);
    assert_eq!(app.unfolded, vec![(id(&app, "top"), 2), (id(&app, "b"), 1)]);
    assert!(app.menu_notice.is_none());
}

#[test]
fn a_double_click_in_flat_view_opens_the_folder_under_the_pointer() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    app.flat = true;
    frame(&mut app, vec![], 0.1);
    frame(&mut app, vec![], 0.2);
    // A click on a file first leaves a click target behind; the flat view has no levels to unfold,
    // so the folder click below must still take the target, or the double click resolves to the
    // file and opens nothing.
    let outside = point(&app, node(&app, "outside.bin"));
    click(&mut app, outside, 0.5);
    let alpha = point(&app, node(&app, "alpha"));
    press(&mut app, alpha, 1.0);
    press(&mut app, alpha, 1.1);
    assert_eq!(
        app.history.current(),
        Location::directory(app.reducer.index().unwrap(), id(&app, "alpha"))
    );
}

#[test]
fn closing_the_chain_moves_a_selection_that_lost_its_cell_to_the_folder_still_drawn() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let alpha = point(&app, node(&app, "alpha"));
    click(&mut app, alpha, 0.1);
    let beta = point(&app, node(&app, "beta"));
    click(&mut app, beta, 0.5);
    assert_eq!(app.selected, Some(node(&app, "beta")));
    let context = app.context.clone();
    let _ = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(1.0),
            events: vec![egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::default(),
            }],
            ..Default::default()
        },
        |_ui| app.shortcuts(&context),
    );
    assert!(app.unfolded.is_empty());
    // The rebuild that follows closes the chain and leaves the selection on `beta`, which is no
    // longer drawn: it has to move up to the folder that still is.
    frame(&mut app, vec![], 1.2);
    assert!(
        !drawn(&app, node(&app, "beta")),
        "beta is out of the drawing"
    );
    assert_eq!(
        app.selected,
        Some(node(&app, "alpha")),
        "the selection moved to the nearest folder still drawn"
    );
}

#[test]
fn a_flat_view_closes_the_chain() {
    let context = egui::Context::default();
    let mut app = fixture(&context);
    let at = point(&app, node(&app, "alpha"));
    click(&mut app, at, 0.1);
    app.flat = true;
    frame(&mut app, vec![], 0.4);
    assert!(
        app.unfolded.is_empty(),
        "a flat view has no levels to unfold"
    );
}
