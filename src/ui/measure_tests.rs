//! Cost of a primary click on the map, measured headless on a synthetic fixture.
//!
//! A click that changes the unfolded chain changes the view key, so the next frame rebuilds the
//! whole map. This suite measures that rebuild —filters, layout, coverage and label preparation,
//! which the app already records— with real pointer events, in interleaved rounds, and reports the
//! median and the minimum of both ends of the gesture: unfolding a folder and closing the chain
//! again. It is ignored by default because it builds a large fixture:
//!
//! ```text
//! HOGMAP_MEASURE_FILES=1000000 HOGMAP_MEASURE_ROUNDS=12 \
//!   cargo test --release --locked --bin hogmap -- --ignored --nocapture click_layout
//! ```

use super::*;
use hogmap::synthetic::{SyntheticSpec, run_synthetic};

const SIZE: egui::Vec2 = egui::vec2(1914.0, 1035.0);

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value: &usize| *value > 0)
        .unwrap_or(default)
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
}

/// The synthetic sample with `files` entries, already drained into the reducer and laid out once.
fn synthetic_app(context: &egui::Context, files: usize) -> HogMap {
    let depth = env_usize("HOGMAP_MEASURE_DEPTH", 8);
    let minimum_area = std::env::var("HOGMAP_MEASURE_MIN_AREA")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| *value > 0.0)
        .unwrap_or(4.0);
    let generation = ScanGeneration::new(31);
    let mut app = HogMap::with_reducer(context.clone(), ScanReducer::new(generation));
    let (sender, receiver) = event_channel(1 << 16);
    let cancellation = ScanCancellation::new();
    let spec = SyntheticSpec {
        root_name: "Synthetic".into(),
        directories: (files / 100).max(2) as u32,
        files: files as u32,
        inaccessible_directories: 2,
        hardlink_pairs: 12,
        unknown_size_files: 8,
        progress_every: 0,
    };
    let flag = cancellation.clone();
    let producer = std::thread::spawn(move || run_synthetic(generation, 7, spec, sender, &flag));
    // The channel is bounded, so the producer blocks until the reducer drains: keep draining until
    // it has finished and nothing is left queued, then join.
    while !producer.is_finished() || receiver.has_pending() {
        app.reducer.drain(&receiver, usize::MAX);
        std::thread::yield_now();
    }
    app.reducer.drain(&receiver, usize::MAX);
    producer.join().expect("synthetic producer");
    let indexed = app.reducer.index().map_or(0, |index| index.len());
    assert!(
        indexed > files,
        "fixture has {indexed} entries for {files} files"
    );
    app.chooser.open = false;
    // A deep, fine map is what makes a click expensive: the defaults leave a million entries in a
    // couple of hundred cells, which measures nothing. The protocol records these settings.
    app.options.depth_levels = depth;
    app.options.minimum_area = minimum_area;
    app
}

/// Median and minimum of a set of durations in milliseconds.
fn median_and_min(samples: &mut [Duration]) -> (f64, f64) {
    samples.sort();
    let median = if samples.len().is_multiple_of(2) {
        let middle = samples.len() / 2;
        (samples[middle - 1] + samples[middle]) / 2
    } else {
        samples[samples.len() / 2]
    };
    (
        median.as_secs_f64() * 1000.0,
        samples[0].as_secs_f64() * 1000.0,
    )
}

#[test]
#[ignore = "builds a large synthetic fixture; run it explicitly"]
fn click_layout_cost_of_unfolding_and_closing() {
    let files = env_usize("HOGMAP_MEASURE_FILES", 200_000);
    let rounds = env_usize("HOGMAP_MEASURE_ROUNDS", 12);
    let context = egui::Context::default();
    theme::apply(&context, Theme::Dark);
    let mut app = synthetic_app(&context, files);
    frame(&mut app, vec![], 0.0);
    frame(&mut app, vec![], 0.01);

    let index = app.reducer.index().expect("index");
    // A drawn folder that already shows children is the one whose click costs a real rebuild: the
    // click adds a level under it. Picking the first directory in the index would hit one that the
    // fixture left inside an aggregate.
    let folder_cell = app
        .cache
        .as_ref()
        .expect("map")
        .layout
        .placed
        .iter()
        .find(|cell| {
            cell.expanded
                && matches!(cell.node, NodeRef::Entry(id) if Some(id) != Some(index.root()))
                && index
                    .get(match cell.node {
                        NodeRef::Entry(id) => id,
                        _ => index.root(),
                    })
                    .is_some_and(|entry| entry.kind == hogmap::index::Kind::Directory)
        })
        .map(|cell| paint::rect(cell.header.unwrap_or(cell.rect)).center())
        .expect("a drawn folder below the root");
    let root_cell = NodeRef::Entry(index.root());
    let root_point = {
        let cache = app.cache.as_ref().expect("map");
        let cell = cache
            .layout
            .placed
            .iter()
            .find(|cell| cell.node == root_cell)
            .expect("root cell");
        paint::rect(cell.header.unwrap_or(cell.rect)).center()
    };

    // Warm-up: one full gesture so font atlases, caches and the allocator are warm before the
    // measured rounds; the wiki protocol discards it.
    press(&mut app, folder_cell, 0.1);
    frame(&mut app, vec![], 0.2);
    press(&mut app, root_point, 0.3);
    frame(&mut app, vec![], 0.4);
    assert!(app.unfolded.is_empty());

    let mut unfold = Vec::with_capacity(rounds);
    let mut close = Vec::with_capacity(rounds);
    let mut unfold_frames = Vec::with_capacity(rounds);
    let mut time = 1.0;
    for _ in 0..rounds {
        press(&mut app, folder_cell, time);
        let started = Instant::now();
        frame(&mut app, vec![], time + 0.01);
        let elapsed = started.elapsed();
        assert!(!app.unfolded.is_empty(), "the click unfolded the folder");
        unfold.push(app.last_layout_cost);
        unfold_frames.push(elapsed);

        press(&mut app, root_point, time + 0.2);
        let started = Instant::now();
        frame(&mut app, vec![], time + 0.21);
        let elapsed = started.elapsed();
        assert!(
            app.unfolded.is_empty(),
            "the click on the root closed the chain"
        );
        close.push(app.last_layout_cost);
        unfold_frames.push(elapsed);
        time += 1.0;
    }

    let (unfold_median, unfold_min) = median_and_min(&mut unfold);
    let (close_median, close_min) = median_and_min(&mut close);
    let (frame_median, frame_min) = median_and_min(&mut unfold_frames);
    println!(
        "click_layout files={} rounds={} depth={} min_area={} entries={} placed={} unfold_median_ms={:.3} unfold_min_ms={:.3} close_median_ms={:.3} close_min_ms={:.3} rebuild_frame_median_ms={:.3} rebuild_frame_min_ms={:.3}",
        files,
        rounds,
        app.options.depth_levels,
        app.options.minimum_area,
        app.reducer.index().map_or(0, |index| index.len()),
        app.cache
            .as_ref()
            .map_or(0, |cache| cache.layout.placed.len()),
        unfold_median,
        unfold_min,
        close_median,
        close_min,
        frame_median,
        frame_min,
    );
}
