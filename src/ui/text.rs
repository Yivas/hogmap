use std::ffi::OsString;

use hogmap::filter::FilterError;
use hogmap::index::{MetricSummary, SizeMetric, State};
use hogmap::scan::ScanDiagnostics;
use hogmap::scan_win::{self, ScanReport};
use hogmap::treemap::LayoutError;
use hogmap::volume::{CapacityIssue, CapacityMetadata, CapacitySource};
use std::time::SystemTime;

use super::logic::MetricOverflow;

pub const VIEW_NESTED: &str = "Nested";
pub const VIEW_FLAT: &str = "Flat";
pub const GROUP_BY: &str = "Group by";
pub const GROUP_NONE: &str = "None";
pub const GROUP_EXTENSION: &str = "Extension";
pub const GROUP_CLASS: &str = "Class";
pub const SHOW_GHOSTS: &str = "Show ghosts";
pub const CLEAR_GHOSTS: &str = "Clear ghosts";
pub const GHOST_UNAVAILABLE: &str = "Ghosts need a completed rescan of the same live root; snapshots and different roots cannot be compared.";
pub const NO_GHOSTS: &str = "No ghosts found in the latest same-root rescan.";
pub const GHOSTS_CLEARED: &str = "Ghosts cleared; showing the live map.";
pub const GHOST_ERROR: &str = "Could not build the ghost view";
pub const GHOST_TOTALS: &str = "Map includes ghosts at last listed sizes; its totals are not comparable with volume capacity. Clear ghosts to return to the live map.";
pub const GHOST_TOOLTIP: &str = "Ghost: not found in the latest scan; last known listed size.";
pub const WEAK_IDENTITY: &str =
    "Path comparison only: a file identity was unavailable, so this match is less reliable.";
pub const STALE_TOOLTIP: &str = "Changed since the scan; Rescan to refresh.";
pub const UNFOLD_LIMIT: &str =
    "No more levels to unfold: this folder already holds the drawn depth limit.";
pub const UNFOLD_NOTHING: &str = "Nothing new drawn inside: its cells would fall below the minimum area, it already shows everything it holds, or it holds nothing measurable.";
pub const OPTIONS: &str = "Options…";
pub const OPTIONS_SESSION: &str =
    "Changes apply immediately, for this session only. Area: 1–1,000,000 px²; header: 0–64 px.";
pub const MINIMUM_AREA: &str = "Minimum cell area";
pub const HEADER_HEIGHT: &str = "Header height";
pub const GROUP_SMALL: &str = "Group small siblings";
pub const CLOSE_OPTIONS: &str = "Close";

pub const WATCH_CHANGES: &str = "Watch for changes";
pub const WATCH_TIP: &str = "Session only. Local root notifications mark metadata stale; no automatic rescans. Stops on Stop or close; restarts after a rescan.";
pub const WATCH_STARTING: &str = "Starting watch… scan unchanged until notifications arrive.";
pub const WATCH_ACTIVE: &str = "Watching for changes; Rescan applies them.";
pub const WATCH_STOPPED: &str = "Watching stopped; metadata is not refreshed automatically.";
pub const WATCH_PANIC: &str = "Watch thread stopped unexpectedly; use Rescan.";
pub const WATCH_START_ERROR: &str = "Watch thread could not start; scan unchanged. Use Rescan.";
pub const WATCH_OVERFLOW: &str = "Watch overflow or notification limit: change count and affected paths unknown. Entire root is stale; Rescan to refresh.";
pub const RESCAN_FOLDER: &str = "Rescan this folder";
pub const RESCAN_FOLDER_TIP: &str = "Ctrl+F5. Requests this location; falls back visibly to a full rescan when the append-only index cannot merge safely.";
pub const RESCAN_FOLDER_APPEND_ONLY: &str = "Full rescan: this append-only index has no transactional subtree replacement; identity charges and corrections cannot be merged safely.";
pub const RESCAN_FOLDER_GHOSTS: &str =
    "Full rescan: a ghost view cannot be merged with a live subtree.";
pub const RESCAN_FOLDER_MEMBERS: &str =
    "Full rescan: grouped members are not one filesystem folder.";
pub const RESCAN_FOLDER_MISSING: &str =
    "Full rescan: this location does not resolve in the current root.";
pub const SCAN_NOTICES: &str = "Scan fallback and skip summary";
pub const PROGRESS_UNKNOWN_TOTAL: &str = "Total entry count is unknown: indeterminate activity, not a percentage of the volume. Counts are accepted records and immediate directory outcomes. Known bytes belong to the current scan root, not volume-used bytes.";
pub const ADD_BOOKMARK: &str = "Add bookmark…";
pub const BOOKMARKS: &str = "Bookmarks";
pub const BOOKMARK_NAME: &str = "Name (up to 128 characters)";
pub const SAVE_BOOKMARK: &str = "Add bookmark";
pub const REMOVE_BOOKMARK: &str = "Remove";
pub const CLEAR_BOOKMARKS: &str = "Clear all";
pub const NO_BOOKMARKS: &str = "No bookmarks. Add the current location from View.";
pub const BOOKMARK_MISSING: &str = "Bookmark location or members are absent from this scan. The bookmark is retained; choose another location or Rescan.";
pub const BOOKMARK_PRIVACY: &str = "Bookmarks save chosen names and paths in bookmarks.json beside preferences. Remove or Clear all to delete them.";
pub const BOOKMARK_STORAGE_UNAVAILABLE: &str =
    "Bookmark storage unavailable; no bookmarks were saved.";
pub const SILENCE_NOTICES: &str = "Silence";
pub const NOTICES_SESSION: &str = "Stops new notices, keeping existing entries. Last 256 notices, in memory only; detail is bounded to 2048 characters.";
pub fn notice_count(count: usize) -> String {
    format!("Notices ({count})")
}
pub fn watch_changes(count: u64) -> String {
    format!("Watch: {count} change notifications; affected folders are stale. Rescan to refresh.")
}
pub fn progress(progress: hogmap::scan::Progress, bytes: Option<u64>) -> String {
    format!(
        "{} entries seen · {} directories complete · {} failed · {} known root bytes · total entries unknown",
        progress.records,
        progress.directories_done,
        progress.directories_failed,
        bytes.map_or_else(|| "unknown".into(), |b| b.to_string())
    )
}
pub fn coverage(depth: usize, complete: usize, partial: usize, unknown: usize) -> String {
    format!(
        "Visible depth {depth}: {complete} complete, {partial} partial/stale/inaccessible, {unknown} pending/unknown. Counts describe visible entries (including grouped members), not bytes or a volume percentage. Directory completion covers immediate children only."
    )
}
pub fn bookmark_detail(bookmark: &hogmap::bookmarks::Bookmark) -> String {
    let root = bookmark
        .root
        .as_ref()
        .map_or_else(|| SAMPLE.into(), |root| root.display().to_string());
    location(
        &root,
        &bookmark.path,
        bookmark.members.as_ref().map(|members| Subset {
            members: members.len(),
            small: false,
        }),
    )
}

pub const TITLE: &str = "HogMap";
pub const FILE: &str = "File";
pub const OPEN_SNAPSHOT: &str = "Open snapshot…";
pub const SAVE_SNAPSHOT: &str = "Save snapshot…";
pub const EXPORT_VIEW: &str = "Export view as text…";
pub const EXPORT_PREVIEW: &str = "Text export preview";
pub const EXPORT_SAVE: &str = "Save text…";
pub const CANCEL: &str = "Cancel";
pub const EXPORT_PRIVACY: &str =
    "This file includes visible names and the active expression. Share only sanitized reports.";
pub const FILE_DONE: &str = "File operation complete.";
pub const SNAPSHOT_NOT_LIVE: &str = "Snapshot · not live";
pub const SNAPSHOT_EVIDENCE: &str = "Snapshot file: historical, unverified metadata; no live filesystem checks. Capacity and continuity below are saved observations, not current measurements.";
pub const DIALOG_NO_OWNER: &str =
    "The file dialog has no active HogMap window. Return to HogMap and try again.";
pub const DIALOG_LONG_PATH: &str =
    "This file path exceeds the supported Windows path length. Choose a shorter destination.";
pub const DIALOG_NOT_FILESYSTEM: &str = "Choose a filesystem file, not a virtual shell item.";
#[cfg(not(windows))]
pub const DIALOG_WINDOWS_ONLY: &str = "Native file dialogs are available only on Windows.";
pub fn export_line_count(lines: usize) -> String {
    format!("First 20 lines · {lines} lines total")
}
pub fn snapshot_header(path: &std::path::Path) -> String {
    format!(
        "Snapshot: {} · not live",
        path.file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
    )
}
#[cfg(windows)]
pub fn file_dialog_error(stage: &str, code: i32) -> String {
    format!(
        "Windows file dialog: {stage} failed (HRESULT 0x{:08X}). Return to HogMap and try again.",
        code as u32
    )
}
pub const NEW_SCAN: &str = "New scan";
pub const SAMPLE_ACTION: &str = "Explore synthetic sample";
pub const CHOOSE_SPACE: &str = "Choose a drive or folder";
pub const FREE: &str = "Free";
pub const TOTAL: &str = "Total";
pub const USED_FREE: &str = "Used / free";
pub const DRIVES_UNAVAILABLE: &str = "No drives found. Enter an existing folder or drive root.";
pub const LISTING_DRIVES: &str = "Listing drives…";
pub const REFRESH_DRIVES: &str = "Refresh drives";
pub const DRIVE_THREAD_ERROR: &str =
    "The drive-listing thread could not start or stopped unexpectedly";
pub const PREPARING_SCAN: &str = "Checking path and volume…";
pub const STOPPING: &str = "Stopping…";
pub const NOT_DIRECTORY: &str = "This path is not a directory. Choose a folder or drive root.";
pub const PARENT_PATH: &str = "Use a path without parent (..) components.";
pub const PATH: &str = "Path";
pub const PATH_HINT: &str = "Enter a folder or drive root";
pub const START: &str = "Start";
pub const CLOSE: &str = "Close";
pub const DRIVE: &str = "Drive";
pub const RESCAN: &str = "Rescan";
pub const STOP: &str = "Stop";
pub const ACCOUNTING_NOTE: &str = "Apparent size · counted per name · not recoverable space";
/// Title and activator of the one window that holds the whole status text.
pub const STATUS_DETAILS: &str = "Status details";
pub const STATUS_DETAILS_ACTION: &str = "Details";
pub const SHOW_REPORT: &str = "Show report";
pub const HIDE_REPORT: &str = "Hide report";
pub const STATUS_DETAILS_HELP: &str = "PgUp / PgDn to scroll · Esc to close";
const BRIEF_ERROR_CHARS: usize = 40;
pub const READY: &str = "Ready";
pub const SHELL_MISSING: &str = "This item no longer exists. Rescan to refresh.";
pub const SHELL_CHANGED: &str = "The shell may have changed this item. Rescan to refresh.";
pub const SHELL_NO_ITEM: &str =
    "This cell has no single filesystem item. Choose a file or folder from a real scan.";
pub const NO_SPACE: &str = "No space selected";
pub const CHOOSE_HINT: &str = "Choose a drive or folder to begin, or explore the synthetic sample.";
pub const NO_SCAN: &str = "No scan started";
pub const COMPLETE_METADATA: &str = "Complete metadata";
pub const INCOMPLETE_METADATA: &str = "Incomplete metadata";
pub const NEW_SCAN_TIP: &str = "New scan · Ctrl+N";
pub const BACK_TIP: &str = "Back · Alt+Left";
pub const FORWARD_TIP: &str = "Forward · Alt+Right";
pub const UP_TIP: &str = "Up · Backspace";
pub const HOME_TIP: &str = "Home · Alt+Home";
pub const RESCAN_TIP: &str = "Rescan selected scan root or sample · F5";
pub const STOP_TIP: &str = "Stop scan, hard-link checks or watching · Esc";
pub const HIGHLIGHT_TIP: &str = "Focus filter expression · Ctrl+F";
pub const MORE_DETAIL: &str = "More detail";
pub const LESS_DETAIL: &str = "Less detail";
pub const MORE_DETAIL_TIP: &str =
    "More detail: one more level below the current folder · Ctrl++ or Ctrl+=";
pub const LESS_DETAIL_TIP: &str = "Less detail: one fewer level below the current folder · Ctrl+-";
pub const DEPTH_LEVELS: &str = "Levels below the current folder";
pub const SHOW_FREE: &str = "Free";
pub const SHOW_FREE_TIP: &str =
    "Show or hide the Free space cell in the map. It changes the drawing only, never the totals.";
pub const SHOW_PENDING: &str = "Not yet scanned";
pub const SHOW_PENDING_TIP: &str = "Show or hide the Not yet scanned estimate in the map. It changes the drawing only, never the progress.";
pub const EXIT: &str = "Exit";
pub const VIEW: &str = "View";
pub const ZOOM_IN: &str = "Zoom into selection";
pub const ZOOM_OUT: &str = "Zoom out";
pub const THEME_DARK: &str = "Dark";
pub const THEME_LIGHT: &str = "Light";
pub const STYLE_FLAT: &str = "Flat Colors";
pub const STYLE_CLASSES: &str = "File Classes";
pub const FILE_CLASSES: &str = "File classes…";
pub const CLASS_NAME: &str = "Class name";
pub const CLASS_EXTENSIONS: &str = "Extensions (space-separated, without dots)";
pub const CLASS_COLOR: &str = "Class colour";
pub const CLASS_NEW: &str = "New class";
pub const CLASS_SAVE: &str = "Apply class";
pub const CLASS_DELETE: &str = "Delete class";
pub const CLASS_CANCEL: &str = "Cancel deletion";
pub const CLEAR_FILTER: &str = "Clear filter";
pub const CLASS_SESSION: &str =
    "Session only. The first matching class in name order supplies the colour.";
pub const TAG_ACTIONS: [&str; 5] = [
    "Clear selection tag",
    "Tag 1 · Red",
    "Tag 2 · Yellow",
    "Tag 3 · Green",
    "Tag 4 · Blue",
];
pub const TAG_SHORTCUTS: [&str; 5] = ["Ctrl+0", "Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4"];
pub const CLASS_COLORS: [&str; 5] = ["Blue", "Green", "Purple", "Amber", "Rose"];

pub fn missing_class(name: &str) -> String {
    format!(
        "Class '{name}' is missing; the filter still uses its previous definition. Restore the class or clear the filter."
    )
}
pub fn confirm_class_delete(name: &str, expression: &str) -> String {
    format!(
        "Delete class '{name}'? Active expression: {expression}. The filter will keep its previous definition until you restore the class or clear the filter."
    )
}
pub fn tag_names(bits: u8) -> String {
    let names: Vec<_> = TAG_ACTIONS[1..]
        .iter()
        .enumerate()
        .filter(|(slot, _)| bits & (1 << slot) != 0)
        .map(|(_, name)| *name)
        .collect();
    names.join(", ")
}
pub const METRIC_LOGICAL: &str = "Logical size";
pub const METRIC_ALLOCATED: &str = "Allocated size";
pub const HELP: &str = "Help";
pub const ABOUT: &str = "About HogMap";
pub const BACK: &str = "Back";
pub const FORWARD: &str = "Forward";
pub const UP: &str = "Up";
pub const HOME: &str = "Home";
pub const FILTER: &str = "Expression";
pub const HIGHLIGHT_MODE: &str = "Highlight";
pub const FILTER_MODE: &str = "Filter";
pub const FILTER_MODE_TIP: &str = "Highlight keeps full geometry. Filter hides non-matches; undecided files stay visible. Ctrl+Shift+F switches mode. Session only.";
pub const FILTER_HINT: &str = r"*.bin;\temp;s>1mb;d<16k;m<2d;:attr:hidden;:class:images;:red";
pub fn filter_mode(filtered: bool) -> String {
    format!(
        "Filter mode: {}",
        if filtered {
            FILTER_MODE
        } else {
            HIGHLIGHT_MODE
        }
    )
}
pub const SAMPLE: &str = "Synthetic sample";
pub const WAITING: &str = "Waiting for metadata…";
pub const PARTIAL: &str = "Partial";
pub const RESOLVING_CONFLICTS: &str = "Checking hard-link conflicts…";
pub const APPLYING_CONFLICTS: &str = "Updating hard-link charges…";
pub const CONFLICT_CHECK_PENDING: &str = "Hard-link checks wait for scan completion.";
pub const NO_CONFLICTS: &str = "Hard-link check: no conflicting identities.";
pub const CONFLICT_CHECK_UNAVAILABLE: &str =
    "Hard-link check unavailable; unresolved conflicts are retained.";
pub const REREAD_PANIC: &str =
    "The hard-link check thread stopped unexpectedly; unresolved conflicts are retained";
pub const REREAD_START_ERROR: &str = "Could not start the hard-link check thread";

/// The metric inside a sentence. Allocated bytes are what Windows reports per file, so the map
/// calls them observed: they are not a physical attribution or recoverable space.
fn metric_bytes(metric: SizeMetric) -> &'static str {
    match metric {
        SizeMetric::Logical => "logical",
        SizeMetric::Allocated => "observed allocated",
    }
}

fn metric_title(metric: SizeMetric) -> &'static str {
    match metric {
        SizeMetric::Logical => "Logical",
        SizeMetric::Allocated => "Allocated",
    }
}

/// Map metric and filter metrics are independent.
pub fn map_metric(metric: SizeMetric) -> &'static str {
    match metric {
        SizeMetric::Logical => "Map: logical size",
        SizeMetric::Allocated => {
            "Map: observed allocated size · s / bare size = logical; d = allocated"
        }
    }
}

pub fn empty_map(metric: SizeMetric) -> String {
    format!(
        "No known {} bytes to draw. Unknown sizes are not zero.",
        metric_bytes(metric)
    )
}

pub fn about(metric: SizeMetric) -> String {
    format!(
        "Read-only Windows folder and drive scanning. No release yet.\nRight-click a real file or folder for Windows' classic shell menu; Shift requests extended commands. Windows and installed shell extensions own these actions and their confirmations, including any Delete action. HogMap implements no changes to analyzed items and never invokes a command automatically. Rename may be absent or unsupported without Explorer's editable view. The menu can block or crash through third-party extensions. Rescan after changes; the index is not refreshed automatically.\nApparent size (map) counts each listed name: known bytes plus the signed charge correction. The charged record uses the authoritative size; aliases retain listed sizes, without full per-name correction or an error bound. Apparent size can exceed disk capacity.\nMap areas and cell sizes use apparent {} bytes per listed name, not unique bytes per identity. The estimated difference instead subtracts unique allocated bytes after authoritative hard-link corrections, not the map's apparent total. Repeated hard-link names = apparent allocated bytes minus unique allocated bytes. Map + free + reserve + estimated difference can exceed disk capacity by those repeated-name bytes. View switches between logical size (the default) and observed allocated size.\nAllocated size is what Windows reports for each file, not physical attribution or recoverable space.\nFilter syntax: * and ? name masks; \\temp folder components; | excludes masks; s>1mb or >1mb logical, d<16k allocated; c/m/a age with s/m/h/d/w; + or - :attr:hidden, :class:images and :red / :1..:4 / :tag:. Positive masks, classes and tags OR; exclusions and other conditions AND. Age reference is fixed when applied. Highlight dims non-matches and keeps full geometry. Filter hides non-matches and reports matched, undecided and full snapshot bytes separately; volume cells are omitted. Unknown decisions stay visible, never counted as matches. Select a file or folder, then Ctrl+1/2/3/4 assigns tag 1 Red/2 Yellow/3 Green/4 Blue; Ctrl+0 clears it, including inheritance. View lists these actions. Numbered marks and accessible cell names identify effective tags. View → File classes… adds/edits extensions and fixed colours or deletes classes, reparsing the active expression after each change. Deleting a class in use asks for confirmation; a missing-class warning offers Clear filter. View → Flat Colors / File Classes or Ctrl+T changes file fills, never geometry. Fuzzy keywords are not implemented.\nZero-size and unknown-size items have no map area; unknown is not zero.\nAt an unzoomed whole-volume root, independently known Free space is drawn in either size view, during scanning and after eligible final observations. Running capacity is provisional; Not yet scanned · estimate is a residual, not measured inaccessible space. Logical tree bytes and volume-capacity bytes are comparable only in order of magnitude. Reserved by Windows retains its allocated/Finished gates. These cells have no file actions. The map is not a complete disk partition: final estimated difference is diagnostic text only, never an inaccessible-space block. More/Less detail changes the number of levels drawn below the current folder, from one to 64 with three by default and relative to the zoom; the minimum cell area is a separate control in Options, and neither is saved. Free and Not yet scanned have their own switches in the toolbar and View, which change only the drawing.\nVolume free/total are global Windows filesystem values, not limited by per-user quotas.\nThe synthetic sample is generated in memory, not scanned.\nAutomatic preferences save only window geometry and theme. View → Add bookmark explicitly saves a named location to a separate bounded bookmarks.json containing chosen paths; Remove and Clear all delete entries. View → Watch for changes is session-only and marks changed folders stale; it never rescans automatically. Rescan this folder (Ctrl+F5) falls back visibly to a full rescan because the index cannot safely merge a subtree. Notices is a bounded in-memory console; Silence stops new entries. File → Save snapshot… (Ctrl+S) explicitly saves metadata, tags, origin observations and the metric to a versioned .hogmap file. File → Open snapshot… (Ctrl+O) opens it without checking stored paths: the header says not live, shell actions and Rescan are disabled. Save/Open wait until scanning and hard-link checks stop. File → Export view as text… (Ctrl+E) previews the drawn cells and current zoom/filter before saving plain text; unknown sizes are not zero. File shortcuts do not intercept expression typing. Snapshots and exports contain private names and paths; share only sanitized files. No file contents, filters, navigation, classes or map style are stored in snapshots.",
        metric_bytes(metric)
    )
}

pub fn scan_state(state: super::logic::ScanState) -> &'static str {
    match state {
        super::logic::ScanState::Scanning => "Scanning",
        super::logic::ScanState::Finished => "Finished",
        super::logic::ScanState::Cancelled => "Cancelled",
        super::logic::ScanState::Failed => "Failed",
    }
}
pub const LAYOUT_ERROR: &str = "Cannot lay out this map";
pub const NEITHER_SIZE_DRAWABLE: &str = "Neither logical nor allocated size can be drawn.";

/// `other_available` requires representable accounting and apparent bytes in the other metric.
pub fn layout_error(metric: SizeMetric, error: LayoutError, other_available: bool) -> String {
    let reason = match error {
        LayoutError::SizeOverflow => "the byte total overflowed",
        LayoutError::UnknownRoot => "the location is not in this scan",
        LayoutError::InvalidRect => "the map area is invalid",
        LayoutError::InvalidParams => "the layout parameters are invalid",
    };
    let mut text = format!("{LAYOUT_ERROR} by {} size: {reason}.", metric_bytes(metric));
    if other_available {
        text.push_str(&format!(
            " {} size is available in View.",
            metric_title(super::logic::other_metric(metric))
        ));
    } else if error == LayoutError::SizeOverflow {
        text.push(' ');
        text.push_str(NEITHER_SIZE_DRAWABLE);
    }
    text
}

/// The strong label beside the location: coverage of the shown metric, or its overflow.
pub fn completeness(totals: &Result<MetricSummary, MetricOverflow>) -> String {
    match totals {
        Ok(summary) if summary.complete => COMPLETE_METADATA.into(),
        Ok(_) => INCOMPLETE_METADATA.into(),
        Err(overflow) => format!("{} totals overflowed", metric_title(overflow.metric)),
    }
}

fn overflow_detail(overflow: MetricOverflow) -> String {
    let other = metric_title(super::logic::other_metric(overflow.metric));
    let other = if overflow.other_available {
        format!("{other} size is available in View")
    } else {
        format!("{other} totals overflowed too. {NEITHER_SIZE_DRAWABLE}")
    };
    format!(
        "{} byte totals overflowed and are not shown | {other}",
        metric_title(overflow.metric)
    )
}
pub const START_ERROR: &str = "HogMap could not open its window";
pub const PRODUCER_ERROR: &str = "Could not start the scan thread";
pub const PRODUCER_PANIC: &str = "The scan thread stopped unexpectedly";
pub const MISSING_TERMINAL: &str =
    "The scan stopped without a final status; results are incomplete";
pub const ELLIPSIS: &str = "…";

/// The documented meaning of a producer-defined code; Win32 errors have none here.
fn scan_code_text(code: u32) -> Option<&'static str> {
    match code {
        scan_win::SKIP_REPARSE_CODE => {
            Some("Not followed: symbolic link, junction or other reparse point")
        }
        scan_win::SKIP_CLOUD_CODE => Some("Not opened: cloud tag or recall attributes"),
        scan_win::UNSUPPORTED_PLATFORM_CODE => {
            Some("Windows scanning is unavailable on this platform")
        }
        scan_win::WORKER_FAILED_CODE => {
            Some("A directory worker could not start or stopped unexpectedly")
        }
        scan_win::PENDING_MEMORY_LIMIT_CODE => {
            Some("Scan incomplete: pending-directory memory budget reached")
        }
        _ => None,
    }
}

pub fn scan_code(code: u32) -> String {
    scan_code_text(code).map_or_else(|| format!("error {code}"), str::to_owned)
}

pub fn drive_error(code: u32) -> String {
    // A producer code reads as its meaning; a Win32 error is printed once, as `code N`.
    let detail = scan_code_text(code).map_or_else(|| format!("code {code}"), str::to_owned);
    format!("Cannot list drives: {detail}. Enter an existing folder or drive root.")
}

pub fn path_error(error: &std::io::Error) -> String {
    let detail = error
        .raw_os_error()
        .map_or_else(|| error.kind().to_string(), |code| scan_code(code as u32));
    format!("Cannot access this path: {detail}. Choose an existing directory.")
}

pub fn scan_failure(code: u32) -> String {
    format!("Scan failed: {}", scan_code(code))
}

pub fn directory_failure(code: u32) -> String {
    format!("Incomplete metadata: {}", scan_code(code))
}

pub fn scan_report(report: &ScanReport) -> String {
    let fallback = report
        .last_fallback_code
        .map_or_else(String::new, |code| format!(" (last: {})", scan_code(code)));
    format!(
        "Fallback directories: {}{fallback} | Reparse skips: {} | Cloud/recall skips: {} | Invalid names: {} | Pending-memory limit hits: {} | Max queue depth: {} | Max local stack depth: {} | Cancellation wakeups: {}",
        report.fallback_directories,
        report.reparse_skips,
        report.cloud_skips,
        report.invalid_names,
        report.pending_memory_limit_hits,
        report.max_queue_depth,
        report.max_local_stack_depth,
        report.cancellation_wakeups
    )
}

pub fn state(state: State) -> &'static str {
    match state {
        State::Pending => "Pending",
        State::Complete => "Complete",
        State::Partial => PARTIAL,
        State::Inaccessible => "Inaccessible",
        State::Stale => "Stale",
    }
}

pub fn size(bytes: u64, unknown: bool) -> String {
    let suffix = if unknown { " + unknown" } else { "" };
    let (value, unit) = if bytes >= 1024 * 1024 * 1024 {
        (bytes as f64 / (1024_f64.powi(3)), "GiB")
    } else if bytes >= 1024 * 1024 {
        (bytes as f64 / (1024_f64.powi(2)), "MiB")
    } else if bytes >= 1024 {
        (bytes as f64 / 1024.0, "KiB")
    } else {
        return format!("{bytes} B{suffix}");
    };
    format!("{value:.1} {unit}{suffix}")
}

pub fn filter_error(error: FilterError) -> &'static str {
    match error {
        FilterError::TooLong => "Filter exceeds 4096 bytes. Previous valid filter is still active.",
        FilterError::TooManyConditions => {
            "Filter exceeds 64 conditions. Previous valid filter is still active."
        }
        FilterError::EmptyCondition => {
            "Empty filter condition. Previous valid filter is still active."
        }
        FilterError::UnsupportedSyntax => {
            "Unsupported filter syntax. Previous valid filter is still active."
        }
        FilterError::InvalidSize => {
            "Use an integer size such as s>100mb or d<16k. Previous valid filter is still active."
        }
        FilterError::InvalidDuration => {
            "Use an integer age with s/m/h/d/w, such as m<10s. Previous valid filter is still active."
        }
        FilterError::UnknownAttribute => {
            "Unknown attribute; use :attr:hidden, for example. Previous valid filter is still active."
        }
        FilterError::UnknownClass => "Unknown class. Previous valid filter is still active.",
        FilterError::UnknownTag => {
            "Unknown tag; use :1..:4, :red, :yellow, :green, :blue or :tag:. Previous valid filter is still active."
        }
    }
}

pub fn filter_totals(totals: hogmap::filter::FilterTotals, full: Option<MetricSummary>) -> String {
    let bytes = |value: Option<u64>| {
        value.map_or_else(
            || "overflow / unavailable".into(),
            |bytes| size(bytes, false),
        )
    };
    format!(
        "Filtered matches: {} | Undecided: {} ({} unknown sizes) | Full snapshot: {}",
        bytes(totals.matched_bytes),
        bytes(totals.undecided_bytes),
        totals.unknown_size_files,
        bytes(full.and_then(|summary| summary.apparent_bytes().ok()))
    )
}

/// Format the apparent total without narrowing or concealing arithmetic overflow.
fn apparent_size(summary: &MetricSummary) -> String {
    summary
        .apparent_bytes()
        .map_or_else(|_| "overflowed".into(), |bytes| size(bytes, false))
}

/// An aggregate's members opened as the map. `small` holds while the map uses the metric that
/// grouped them; after a metric switch the same members are only known to be grouped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subset {
    pub members: usize,
    pub small: bool,
}

fn subset_count(subset: Subset) -> String {
    if subset.small {
        aggregate_name(subset.members)
    } else {
        let noun = if subset.members == 1 {
            "grouped item"
        } else {
            "grouped items"
        };
        format!("{} {noun}", subset.members)
    }
}

/// The dataset root, native path components and, when the map is opened inside an aggregate,
/// the member count that the map draws.
pub fn location(root: &str, components: &[OsString], subset: Option<Subset>) -> String {
    let mut text = String::from(root);
    for component in components {
        text.push_str(" / ");
        text.push_str(&component.to_string_lossy());
    }
    if let Some(subset) = subset {
        text.push_str(" · ");
        text.push_str(&subset_count(subset));
    }
    text
}

pub fn status(
    state: &str,
    location: &str,
    totals: &Result<MetricSummary, MetricOverflow>,
    diagnostics: &ScanDiagnostics,
) -> String {
    let protocol = diagnostics.stale_generation_events
        + diagnostics.unknown_parent_records
        + diagnostics.duplicate_key_records
        + diagnostics.invalid_records
        + diagnostics.unknown_directory_events
        + diagnostics.duplicate_directory_outcomes
        + diagnostics.events_after_terminal
        + u64::from(diagnostics.missing_terminal);
    let failure = diagnostics
        .last_directory_failure_code
        .map_or_else(String::new, |code| {
            format!(" | {}", directory_failure(code))
        });
    let totals = match totals {
        Ok(summary) => {
            let metric = metric_bytes(summary.metric);
            let completeness = if summary.complete {
                "Complete"
            } else {
                "Incomplete"
            };
            let conflicts = if summary.conflicting_identities == 1 {
                "ID"
            } else {
                "IDs"
            };
            // Identity gaps are confidence indicators, reported apart from coverage.
            format!(
                "{} | Apparent size (map): {} {metric} | {} unique per identity | Each listed name counts; can exceed disk capacity | {completeness}: {} unknown {metric} sizes, {} inaccessible, {} partial | Identity: {} without ID, {} conflicting {conflicts}",
                files(summary.files),
                apparent_size(summary),
                size(summary.unique_bytes, false),
                summary.unknown_size_files,
                diagnostics.directory_failures,
                diagnostics.partial_directories,
                files(summary.identity_missing_files),
                summary.conflicting_identities
            )
        }
        Err(overflow) => overflow_detail(*overflow),
    };
    format!("{state} | {location} | {totals} | {protocol} protocol diagnostics{failure}")
}

pub fn master_status(
    state: &str,
    entries: usize,
    totals: &Result<MetricSummary, MetricOverflow>,
    elapsed: std::time::Duration,
) -> String {
    let seconds = elapsed.as_secs();
    let bytes = match totals {
        Ok(summary) => format!(
            "Apparent size (map): {} {}",
            apparent_size(summary),
            metric_bytes(summary.metric)
        ),
        Err(overflow) => format!("{} total overflowed", metric_title(overflow.metric)),
    };
    format!(
        "{state}  ·  {entries} entries seen  ·  {bytes}  ·  {}:{:02} elapsed",
        seconds / 60,
        seconds % 60
    )
}

/// `text` cut at a character boundary with an ellipsis, so a bounded summary stays bounded.
fn clip(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((at, _)) => format!("{}{ELLIPSIS}", &text[..at]),
        None => text.to_owned(),
    }
}

/// Keep hover to one line. The bar already shows the counts and elapsed time. A scan failure
/// leads, then a layout failure, then the state the bar itself shows.
pub fn status_details_brief(
    master: &str,
    error: Option<&str>,
    layout_error: Option<&str>,
) -> String {
    let message = [error, layout_error]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|message| !message.is_empty())
        .unwrap_or_else(|| master.split('·').next().unwrap_or_default().trim());
    // Trailing spaces would otherwise sit between the first line and its ellipsis.
    let first = message.lines().next().unwrap_or_default().trim_end();
    let mut brief = clip(first, BRIEF_ERROR_CHARS);
    if first.len() < message.len() && !brief.ends_with(ELLIPSIS) {
        brief.push_str(ELLIPSIS);
    }
    format!("{brief} · {STATUS_DETAILS_ACTION}")
}

/// Rows that every report repeats without saying anything about the scan it describes. They are
/// dropped while still whole, because the accounting note carries separators of its own.
const REPORT_FILLER: [&str; 3] = [
    ACCOUNTING_NOTE,
    "Each listed name counts; can exceed disk capacity",
    "Not a complete disk partition",
];
/// Tail of the composition sentence that `composition_status` appends after its difference.
const REPORT_FILLER_PREFIX: &str = "The map counts each listed name. Map + free + reserve";

fn is_report_filler(row: &str) -> bool {
    REPORT_FILLER.contains(&row) || row.starts_with(REPORT_FILLER_PREFIX)
}

/// The detail as rows to read one datum at a time.
///
/// The bar chains its sentences with ` | ` and ` · ` so the report stays one text for the
/// accessible label. The window splits them back apart, so each row carries one figure, one count
/// or one note instead of a paragraph that chains several of them.
pub fn detail_rows(detail: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for (index, line) in detail.lines().enumerate() {
        // The bar already shows its own line, with the count, the size and the elapsed time, so
        // repeating it here only adds a duplicate figure the reader has to skip.
        if index == 0 && line.contains(" entries seen ") && line.contains(" elapsed") {
            continue;
        }
        if is_report_filler(line.trim()) {
            continue;
        }
        for field in line.split(" | ") {
            for row in field.split(" · ") {
                let row = row.trim();
                if !row.is_empty() && !is_report_filler(row) {
                    rows.push(row.to_owned());
                }
            }
        }
    }
    rows
}

pub fn selection(path: &str, bytes: u64, unknown: bool, metric: SizeMetric, opens: bool) -> String {
    format!(
        "Selected: {path} · Apparent size: {} {}{}",
        size(bytes, unknown),
        metric_bytes(metric),
        if opens {
            " · Double-click to open"
        } else {
            ""
        }
    )
}

pub fn capacity_value(value: Option<u64>) -> String {
    value.map_or_else(|| "unknown".into(), |bytes| size(bytes, false))
}

pub fn match_count(matches: usize, unknown: usize) -> String {
    format!("{matches} matches · {unknown} unknown")
}

pub fn drive_capacity(free: Option<u64>, total: Option<u64>) -> String {
    format!(
        "{} free / {} total",
        capacity_value(free),
        capacity_value(total)
    )
}

/// Detail shared by the chooser and header; wall-clock changes never invent a capture age.
pub fn capacity_detail(metadata: Option<&CapacityMetadata>, now: SystemTime) -> String {
    let Some(metadata) = metadata else {
        return "No global filesystem capacity observation is available.".into();
    };
    let source = match metadata.source {
        CapacitySource::WindowsActualGlobalFilesystem => {
            "Windows GetDiskSpaceInformationW: global filesystem values, not limited by per-user quotas"
        }
    };
    let age = match now.duration_since(metadata.captured_at) {
        Ok(age) => {
            let seconds = age.as_secs();
            if seconds < 60 {
                format!("Queried {seconds} s ago")
            } else if seconds < 3600 {
                format!("Queried {} min ago", seconds / 60)
            } else if seconds < 86400 {
                format!("Queried {} h ago", seconds / 3600)
            } else if seconds < 2 * 86400 {
                "Queried 1 day ago".into()
            } else {
                format!("Queried {} days ago", seconds / 86400)
            }
        }
        Err(_) => "Query age unavailable: system clock changed".into(),
    };
    let issue = match metadata.issue {
        None => "Capacity observed".into(),
        Some(CapacityIssue::QueryFailed(code)) => format!(
            "Capacity unknown: Windows query failed (HRESULT 0x{:08X})",
            code as u32
        ),
        Some(CapacityIssue::InvalidAllocationUnit) => {
            "Capacity unknown: invalid filesystem allocation unit".into()
        }
        Some(CapacityIssue::SizeOverflow) => {
            "Capacity unknown: filesystem byte count overflowed".into()
        }
        Some(CapacityIssue::IncoherentFreeSpace) => {
            "Capacity unknown: reported free space exceeds total capacity".into()
        }
    };
    format!("{source}. {age}. {issue}.")
}

pub fn files(count: usize) -> String {
    let noun = if count == 1 { "file" } else { "files" };
    format!("{count} {noun}")
}

pub fn aggregate_name(count: usize) -> String {
    let noun = if count == 1 {
        "small item"
    } else {
        "small items"
    };
    format!("{count} {noun}")
}
pub fn aggregate_tooltip(count: usize, size: &str, metric: SizeMetric) -> String {
    format!(
        "{} · Apparent size: {size} {}\nEach listed name counts; not physical attribution. Unique totals are in the status detail.\nDouble-click to open",
        aggregate_name(count),
        metric_bytes(metric)
    )
}

/// Keeps the parent's name and marks the map as a subset of its members.
pub fn subset_name(name: &str, subset: Subset) -> String {
    format!("{name} · {}", subset_count(subset))
}
pub fn header(name: &str, size: &str) -> String {
    format!("{name} - {size}")
}
pub fn label(name: &str, size: &str) -> String {
    format!("{name}\n{size}")
}
pub fn tooltip(
    name: &str,
    size: &str,
    state: &str,
    metric: SizeMetric,
    directory: bool,
    unfolds: bool,
) -> String {
    let mut text = format!("{name}\n{size} {}\n{state}", metric_bytes(metric));
    if directory {
        // The drawn root opens on a double click but never unfolds, so the two lines are decided
        // apart instead of by one flag.
        if unfolds {
            text.push_str("\nClick to unfold");
        }
        text.push_str("\nDouble-click to open");
    }
    text
}

pub fn preparing_conflicts(count: usize) -> String {
    format!("Preparing metadata checks for {count} conflicting identities…")
}

pub fn conflict_report(report: &scan_win::ConflictRereadReport) -> String {
    let state = if report
        .issues
        .contains_key(&scan_win::ConflictRereadIssue::Cancelled)
    {
        "cancelled"
    } else {
        "finished"
    };
    format!(
        "Hard-link check {state}: {} candidates, {} attempted, {} resolved, {} unresolved. Charge corrections: logical {:+} B; allocated {:+} B. Issues: {:?}. Apparent size = listed known bytes + charge corrections. The charged record uses the authoritative size; aliases retain listed sizes. No full per-name correction or error bound.",
        report.candidate_identities,
        report.attempted_identities,
        report.resolved_identities,
        report.unresolved_identities,
        report.logical_delta_bytes,
        report.allocated_delta_bytes,
        report.issues
    )
}

fn eligibility_issue(issue: &hogmap::composition::EligibilityIssue) -> String {
    use hogmap::composition::EligibilityIssue as Issue;
    match issue {
        Issue::NotObserved => "no origin observations".into(),
        Issue::LogicalView => "choose Allocated size for volume composition".into(),
        Issue::Zoomed => "volume composition is hidden while zoomed".into(),
        Issue::NotFinished => "the whole-volume scan is not finished".into(),
        Issue::ScopeUnavailable(cause) => format!("volume scope unavailable ({cause:?})"),
        Issue::NotWholeVolume => "the scan root is not a proven whole volume".into(),
        Issue::ValidationUnavailable(cause) => {
            format!("root endpoint validation unavailable ({cause:?})")
        }
        Issue::RootIdentityUnproven => {
            "root identity is changed or unproven at the endpoints".into()
        }
        Issue::RootPathUnproven => "root path is changed or unproven at the endpoints".into(),
        Issue::CapacityUnavailable(endpoint, cause) => format!(
            "{} origin-bound capacity unavailable ({cause:?})",
            endpoint_name(*endpoint)
        ),
        Issue::CapacityFailed(endpoint, cause) => {
            format!("{} capacity failed ({cause:?})", endpoint_name(*endpoint))
        }
        Issue::UnknownCapacity(endpoint) => format!(
            "{} total/free capacity is unknown",
            endpoint_name(*endpoint)
        ),
        Issue::ReserveFailed(endpoint, cause) => format!(
            "{} Windows storage reserve failed ({cause:?})",
            endpoint_name(*endpoint)
        ),
        Issue::UnknownReserve(endpoint) => format!(
            "{} Windows storage reserve is unknown",
            endpoint_name(*endpoint)
        ),
        Issue::AllocatedOverflow => "allocated byte arithmetic overflowed".into(),
        Issue::UnresolvedConflicts(count) => format!("{count} unresolved identity conflicts"),
        Issue::KnownSizeWithoutIdentity(count) => {
            format!("{count} known allocated sizes without identity")
        }
        Issue::SerialMismatch(count) => format!("{count} directory volume serial mismatches"),
        Issue::DifferentGuidUnproven(count) => {
            format!("{count} different volume names with an unproven relation")
        }
        Issue::FilesystemUnavailable(cause) => {
            format!("root-handle filesystem type unavailable ({cause:?})")
        }
        Issue::NotNtfs => "the root-handle filesystem is not NTFS".into(),
        Issue::NonPositiveDifference => {
            "at least one endpoint difference is zero or negative; accounting discrepancy, not area"
                .into()
        }
    }
}

fn endpoint_name(endpoint: hogmap::composition::Endpoint) -> &'static str {
    match endpoint {
        hogmap::composition::Endpoint::Before => "before-scan",
        hogmap::composition::Endpoint::After => "after-scan",
    }
}

fn signed_size(bytes: i128) -> String {
    match u64::try_from(bytes.unsigned_abs()) {
        Ok(magnitude) => format!(
            "{}{}",
            if bytes < 0 { "−" } else { "" },
            size(magnitude, false)
        ),
        Err(_) => format!("{bytes} B"),
    }
}

pub fn composition_status(
    evaluation: &hogmap::composition::CompositionEvaluation,
    allocated: Option<MetricSummary>,
) -> String {
    let difference = match evaluation.differences {
        Some(values) => format!(
            "Estimated difference (not drawn): before {}, after {}",
            signed_size(values.before),
            signed_size(values.after)
        ),
        None => "Estimated difference unavailable".into(),
    };
    let reasons = evaluation
        .issues
        .iter()
        .map(eligibility_issue)
        .collect::<Vec<_>>()
        .join("; ");
    let unique = allocated.map_or_else(
        || "unavailable".into(),
        |summary| size(summary.unique_bytes, false),
    );
    // shared = apparent - unique stays known even when the apparent area exceeds u64.
    let repeated = allocated.map_or_else(
        || "unavailable".into(),
        |summary| size(summary.shared_bytes, false),
    );
    format!(
        "{difference} · Uses unique allocated bytes: {unique} · Repeated hard-link names (apparent − unique): {repeated} · Not a complete disk partition · The map counts each listed name. Map + free + reserve + estimated difference can exceed disk capacity by these repeated-name bytes.{}",
        if reasons.is_empty() {
            String::new()
        } else {
            format!(" · {reasons}")
        }
    )
}

pub fn volume_cell(part: hogmap::composition::VolumePart, bytes: u64) -> String {
    let name = match part {
        hogmap::composition::VolumePart::Free => "Free space",
        hogmap::composition::VolumePart::Reserve => "Reserved by Windows",
    };
    format!("{name}\n{}", size(bytes, false))
}

pub fn volume_cell_detail(
    part: hogmap::composition::VolumePart,
    bytes: u64,
    detail: &str,
) -> String {
    let meaning = match part {
        hogmap::composition::VolumePart::Free => "Global available bytes, not a file.",
        hogmap::composition::VolumePart::Reserve => "Measured storage reserve, not a file.",
    };
    let _ = detail;
    format!("{} ({bytes} B)\n{meaning}", volume_cell(part, bytes))
}

pub fn observation_detail(observations: &scan_win::ScanOriginObservations) -> String {
    let offset = |at: SystemTime| match at.duration_since(observations.started_at) {
        Ok(elapsed) => format!("{} ms", elapsed.as_millis()),
        Err(elapsed) => format!("−{} ms (clock changed)", elapsed.duration().as_millis()),
    };
    let sample =
        |value: Result<hogmap::volume::OriginCapacitySample, hogmap::volume::OriginIssue>| {
            value.map_or_else(
                |issue| format!("unavailable ({issue:?})"),
                |sample| {
                    format!(
                        "{}; storage reserve {}; offset {}",
                        drive_capacity(sample.free_bytes, sample.total_bytes),
                        sample
                            .storage_reserve_bytes
                            .map_or_else(|| "unknown".into(), |bytes| size(bytes, false)),
                        offset(sample.metadata.captured_at)
                    )
                },
            )
        };
    let free_change = observations
        .before
        .ok()
        .zip(observations.after.ok())
        .and_then(|(before, after)| before.free_bytes.zip(after.free_bytes))
        .map_or_else(
            || "unknown".into(),
            |(before, after)| format!("{:+} B", i128::from(after) - i128::from(before)),
        );
    let counts = &observations.directories;
    format!(
        "Capacity before: {}. Capacity after: {}. Free-space change: {free_change}. Enumeration ended: {}. Endpoint readings are not an atomic snapshot or bounds on intermediate changes; conflict rereads happen afterwards. Namespace diagnostics: {} serial checks unavailable, {} GUID checks unavailable, {} not queried. NTFS metadata, resident files, snapshots and named streams are not separately attributed.",
        sample(observations.before),
        sample(observations.after),
        observations
            .enumeration_finished_at
            .map_or_else(|| "unknown".into(), offset),
        counts.serial64_unavailable,
        counts.unavailable,
        counts.not_queried
    )
}

#[cfg(test)]
mod tests {
    use super::super::logic::metric_totals;
    use super::*;
    use hogmap::index::{FileIdentity, Index, Kind, Sizes};

    #[test]
    fn scan_codes_distinguish_safety_skips_from_windows_errors() {
        assert_eq!(
            scan_code(scan_win::SKIP_REPARSE_CODE),
            "Not followed: symbolic link, junction or other reparse point"
        );
        assert_eq!(
            scan_code(scan_win::SKIP_CLOUD_CODE),
            "Not opened: cloud tag or recall attributes"
        );
        assert_eq!(
            scan_code(scan_win::UNSUPPORTED_PLATFORM_CODE),
            "Windows scanning is unavailable on this platform"
        );
        assert_eq!(
            scan_code(scan_win::WORKER_FAILED_CODE),
            "A directory worker could not start or stopped unexpectedly"
        );
        assert_eq!(scan_code(5), "error 5");
    }

    #[test]
    fn error_messages_keep_code_meanings_at_the_ui_boundary() {
        assert_eq!(
            scan_failure(scan_win::WORKER_FAILED_CODE),
            "Scan failed: A directory worker could not start or stopped unexpectedly"
        );
        assert_eq!(directory_failure(5), "Incomplete metadata: error 5");
        assert_eq!(scan_code(9876), "error 9876");
        assert_eq!(
            drive_error(5),
            "Cannot list drives: code 5. Enter an existing folder or drive root."
        );
        assert_eq!(
            drive_error(scan_win::UNSUPPORTED_PLATFORM_CODE),
            "Cannot list drives: Windows scanning is unavailable on this platform. Enter an existing folder or drive root."
        );
        let message = path_error(&std::io::Error::from_raw_os_error(5));
        assert_eq!(
            message,
            "Cannot access this path: error 5. Choose an existing directory."
        );
        let detail = status(
            "Finished",
            "Fixture",
            &Ok(hogmap::index::Index::new("Fixture".into())
                .unwrap()
                .summary_for(SizeMetric::Logical)
                .unwrap()),
            &ScanDiagnostics {
                last_directory_failure_code: Some(scan_win::SKIP_CLOUD_CODE),
                directory_failures: 1,
                ..Default::default()
            },
        );
        assert!(detail.contains("Not opened: cloud tag or recall attributes"));
    }

    fn fixture(files: &[(&str, Sizes, Option<u128>)]) -> Index {
        let mut index = Index::new("Fixture".into()).unwrap();
        let root = index.root();
        for (name, sizes, identity) in files {
            index
                .insert(
                    root,
                    (*name).into(),
                    Kind::File,
                    *sizes,
                    identity.map(|file| FileIdentity { volume: 1, file }),
                    State::Complete,
                )
                .unwrap();
        }
        index.set_state(root, State::Complete).unwrap();
        index
    }

    fn sizes(logical: Option<u64>, allocated: Option<u64>) -> Sizes {
        Sizes { logical, allocated }
    }

    #[test]
    fn status_describes_the_selected_metric_and_never_hides_its_overflow() {
        let quiet = ScanDiagnostics::default();
        let index = fixture(&[
            ("zero.bin", sizes(Some(0), Some(0)), Some(1)),
            ("first.bin", sizes(Some(100), Some(4096)), Some(2)),
            ("link.bin", sizes(Some(100), Some(8192)), Some(2)),
            ("loose.bin", sizes(Some(10), Some(4096)), None),
            ("fallback.bin", sizes(Some(50), None), None),
        ]);
        let allocated = metric_totals(&index, SizeMetric::Allocated);
        assert_eq!(
            status("Finished", "Fixture", &allocated, &quiet),
            "Finished | Fixture | 5 files | Apparent size (map): 16.0 KiB observed allocated | 8.0 KiB unique per identity | Each listed name counts; can exceed disk capacity | Incomplete: 1 unknown observed allocated sizes, 0 inaccessible, 0 partial | Identity: 1 file without ID, 1 conflicting ID | 0 protocol diagnostics"
        );
        assert_eq!(completeness(&allocated), INCOMPLETE_METADATA);
        let logical = metric_totals(&index, SizeMetric::Logical);
        assert_eq!(
            status("Finished", "Fixture", &logical, &quiet),
            "Finished | Fixture | 5 files | Apparent size (map): 260 B logical | 160 B unique per identity | Each listed name counts; can exceed disk capacity | Complete: 0 unknown logical sizes, 0 inaccessible, 0 partial | Identity: 2 files without ID, 0 conflicting IDs | 0 protocol diagnostics"
        );
        assert_eq!(completeness(&logical), COMPLETE_METADATA);

        let allocated_overflow = fixture(&[
            ("max.bin", sizes(Some(10), Some(u64::MAX)), None),
            ("one.bin", sizes(Some(20), Some(1)), None),
        ]);
        let totals = metric_totals(&allocated_overflow, SizeMetric::Allocated);
        assert_eq!(
            status("Finished", "Fixture", &totals, &quiet),
            "Finished | Fixture | Allocated byte totals overflowed and are not shown | Logical size is available in View | 0 protocol diagnostics"
        );
        assert_eq!(
            master_status("Ready", 3, &totals, std::time::Duration::from_secs(61)),
            "Ready  ·  3 entries seen  ·  Allocated total overflowed  ·  1:01 elapsed"
        );

        let mut resolved = fixture(&[
            ("charged", sizes(Some(100), Some(100)), Some(9)),
            ("alias", sizes(Some(200), Some(200)), Some(9)),
        ]);
        resolved
            .apply_authoritative_sizes(
                FileIdentity { volume: 1, file: 9 },
                sizes(Some(80), Some(80)),
            )
            .unwrap();
        let totals = metric_totals(&resolved, SizeMetric::Allocated);
        let detail = status("Finished", "Fixture", &totals, &quiet);
        assert!(
            detail.contains(
                "Apparent size (map): 280 B observed allocated | 80 B unique per identity"
            ),
            "{detail}"
        );
        assert_eq!(
            master_status("Ready", 3, &totals, std::time::Duration::ZERO),
            "Ready  ·  3 entries seen  ·  Apparent size (map): 280 B observed allocated  ·  0:00 elapsed"
        );
        let mut overflow = resolved.summary_for(SizeMetric::Allocated).unwrap();
        overflow.resolution_delta_bytes = i128::MAX;
        assert_eq!(apparent_size(&overflow), "overflowed");

        let both_overflow = fixture(&[
            ("max.bin", sizes(Some(u64::MAX), Some(u64::MAX)), None),
            ("one.bin", sizes(Some(1), Some(1)), None),
        ]);
        for metric in [SizeMetric::Logical, SizeMetric::Allocated] {
            let detail = status(
                "Finished",
                "Fixture",
                &metric_totals(&both_overflow, metric),
                &quiet,
            );
            assert!(detail.contains("totals overflowed too"), "{detail}");
            assert!(!detail.contains("available"), "{detail}");
        }
    }

    #[test]
    fn location_text_joins_root_path_and_resolved_members() {
        let path = [OsString::from("media"), OsString::from("2024")];
        assert_eq!(location("Sample", &path, None), "Sample / media / 2024");
        let small = |members| Subset {
            members,
            small: true,
        };
        assert_eq!(
            location("Sample", &path, Some(small(1))),
            "Sample / media / 2024 · 1 small item"
        );
        assert_eq!(
            location("Sample", &path, Some(small(4))),
            "Sample / media / 2024 · 4 small items"
        );
        // After a metric switch the same members are no longer known to be the small ones.
        assert_eq!(
            location(
                "Sample",
                &path,
                Some(Subset {
                    members: 4,
                    small: false
                })
            ),
            "Sample / media / 2024 · 4 grouped items"
        );
    }

    #[test]
    fn status_hover_keeps_one_short_line_and_prioritizes_errors() {
        assert_eq!(
            status_details_brief("Ready · 4 entries", None, None),
            "Ready · Details"
        );
        let short = status_details_brief("Ready", Some("Scan failed: error 5\nMore details"), None);
        assert_eq!(short, "Scan failed: error 5… · Details");
        assert_eq!(
            status_details_brief("Ready", Some("   "), None),
            "Ready · Details"
        );
        // A long message is cut at a character boundary and marked, never the whole detail.
        let noisy = "ñ".repeat(BRIEF_ERROR_CHARS + 40);
        let brief = status_details_brief("Ready", Some(&noisy), None);
        assert_eq!(
            brief,
            format!("{}… · Details", "ñ".repeat(BRIEF_ERROR_CHARS))
        );
        // A layout failure the bar reports in its detail also leads over the state the bar
        // already shows, and an empty scan error hands that lead on instead of hiding it.
        assert_eq!(
            status_details_brief("Ready · 4 entries", None, Some("Cannot lay out this map")),
            "Cannot lay out this map · Details"
        );
        assert_eq!(
            status_details_brief(
                "Ready",
                Some("Scan failed"),
                Some("Cannot lay out this map")
            ),
            "Scan failed · Details"
        );
        assert_eq!(
            status_details_brief("Ready", Some("  "), Some("Cannot lay out this map")),
            "Cannot lay out this map · Details"
        );
        // The first line's trailing spaces never sit between the line and its ellipsis.
        assert_eq!(
            status_details_brief("Ready", Some("Scan failed: error 5   \nMore details"), None),
            "Scan failed: error 5… · Details"
        );
    }

    #[test]
    fn detail_rows_read_the_report_one_datum_at_a_time() {
        // A detail shaped by the same producers the bar uses: the master line, the accounting
        // note, the status sentence, the scan report, the composition sentence and a rescan
        // reason.
        let detail = format!(
            "Finished  ·  2 entries seen  ·  Apparent size (map): 878.9 KiB logical  ·  0:01 elapsed\n\
             {ACCOUNTING_NOTE}\n\
             Finished | Fixture | 2 files | Apparent size (map): 878.9 KiB logical | 878.9 KiB unique per identity | Each listed name counts; can exceed disk capacity | Complete: 0 unknown logical sizes, 0 inaccessible, 0 partial | Identity: 0 files without ID, 0 conflicting IDs | 0 protocol diagnostics\n\
             Fallback directories: 2 (last: Not opened: cloud tag or recall attributes) | Reparse skips: 0 | Cloud/recall skips: 1 | Invalid names: 0 | Pending-memory limit hits: 0 | Max queue depth: 4 | Max local stack depth: 4 | Cancellation wakeups: 2\n\
             Estimated difference (not drawn): before −1.0 KiB, after 2.0 KiB · Uses unique allocated bytes: 900.0 KiB · Repeated hard-link names (apparent − unique): 0 B · Not a complete disk partition · The map counts each listed name. Map + free + reserve + estimated difference can exceed disk capacity by these repeated-name bytes.\n\
             Full rescan: this append-only index has no transactional subtree replacement; identity charges and corrections cannot be merged safely."
        );
        let rows = detail_rows(&detail);
        assert_eq!(
            rows,
            [
                "Finished",
                "Fixture",
                "2 files",
                "Apparent size (map): 878.9 KiB logical",
                "878.9 KiB unique per identity",
                "Complete: 0 unknown logical sizes, 0 inaccessible, 0 partial",
                "Identity: 0 files without ID, 0 conflicting IDs",
                "0 protocol diagnostics",
                "Fallback directories: 2 (last: Not opened: cloud tag or recall attributes)",
                "Reparse skips: 0",
                "Cloud/recall skips: 1",
                "Invalid names: 0",
                "Pending-memory limit hits: 0",
                "Max queue depth: 4",
                "Max local stack depth: 4",
                "Cancellation wakeups: 2",
                "Estimated difference (not drawn): before −1.0 KiB, after 2.0 KiB",
                "Uses unique allocated bytes: 900.0 KiB",
                "Repeated hard-link names (apparent − unique): 0 B",
                "Full rescan: this append-only index has no transactional subtree replacement; identity charges and corrections cannot be merged safely.",
            ]
        );
        // No filler reaches a row, and the accounting note never leaves its fragments behind.
        assert!(!rows.iter().any(|row| row.is_empty()));
        assert!(!rows.iter().any(|row| row == ACCOUNTING_NOTE));
        assert!(
            !rows
                .iter()
                .any(|row| row == "Each listed name counts; can exceed disk capacity")
        );
        assert!(
            !rows
                .iter()
                .any(|row| row == "Not a complete disk partition")
        );
        assert!(
            !rows
                .iter()
                .any(|row| row.starts_with("The map counts each listed name"))
        );
        assert!(!rows.iter().any(|row| row.contains("counted per name")));
    }
}
