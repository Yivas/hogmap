# Contributing

HogMap has an in-memory core, a read-only Windows metadata scanner and a desktop window that can scan folders or drive roots. No release is available yet. Read the [README](README.md) and [core contract](docs/core.md) before proposing a change.

## What is useful now

- **Ideas and requirements.** What the analyzer has to do to be worth using, and what it must never do.
- **Objections to the plan.** A goal that cannot be met, a size rule that would report the wrong number, an interaction that would not survive a slow disk.
- **Filesystem cases.** Volumes, filesystems and folder shapes that scanners usually get wrong: junctions, hardlinks, compressed or deduplicated folders, cloud placeholders, restricted directories.
- **Corrections to these documents.** A broken link, a claim that is no longer true, a sentence that confuses.

## Open an issue first

Issues are open and are the place to start. Open one before writing a pull request so the scope can be agreed before the implementation. Small documentation fixes need no prior issue.

For a core bug, include the commit, Rust version and a small synthetic test that demonstrates the problem. For a GUI bug, reproduce it in the synthetic sample when possible. For a scanner bug, describe a small, sanitized fixture, filesystem, Windows build and visible status/error code. Never attach a real disk inventory.

## Build and tests

The development toolchain is Rust 1.94.1 with rustfmt and clippy. Run from the repository root:

```text
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
cargo build --locked
```

CI runs those checks on Windows with the exact toolchain. The in-memory modules use std only; the Windows engine uses windows-sys 0.61.2, and optional eframe 0.35.0 belongs to the default `desktop` feature and the binary. Most tests use metadata in memory. Windows scanner tests create and remove small temporary fixtures, including known-length files and hardlinks, and query drive metadata; they do not scan whole volumes. Set build/cache/temporary locations in your own shell session if needed; no machine-specific paths are committed.

To launch the window on Windows, run `cargo run --locked`. It opens the drive/path chooser; it does not automatically scan a disk. Select a listed drive or enter an existing directory such as `C:\` or `C:\scan-fixture`, then choose Start. Drive listing runs in the background with a “Listing drives…” state; reopening uses the session cache, and Refresh drives explicitly updates it. Path and volume checks also run off the UI thread before scanning starts. The path must exist and be a directory; observed symlinks, junctions and reparse ancestors are rejected, and the engine also checks before traversal. It reads directory metadata only and never opens file contents or modifies the selected tree. Use a small local fixture first. Mapped drives and network paths can cause filesystem I/O to a server. The binary also accepts `--scan <path>`, `--open <snapshot>`, `--filter <expression>`, `--metric logical|allocated`, `--theme dark|light` and `--help`. `--scan` and `--open` are mutually exclusive, a repeated flag is an error, and a bad argument, a rejected scan path or an unreadable snapshot exits with code 2 before any window is created; `--help` exits 0. Paths on the command line are visible to other processes, nothing is shell-expanded or executed, and the [command-line contract](docs/core.md#command-line) lists each message.

File → Explore synthetic sample is separate and touches no analyzed files. New scan (Ctrl+N) reopens the chooser; Rescan (F5) repeats the selected scan root or sample with fresh navigation, not the zoomed folder. Stop scan requests cancellation immediately while queued events continue to drain; synchronous Windows I/O has no cancellation deadline. Replacement and normal close show “Stopping…” and poll for completion without joining an unfinished thread on the UI thread. Repeated replacements coalesce; a new producer waits for the old one to return rather than accumulating threads. The volume header shows actual queried free/total bytes, or unknown, separately from map bytes. View → Logical size / Allocated size chooses what the map weighs; logical is the default, and the choice lasts for the session without being saved. The allocated view uses `Index::summary_for(SizeMetric)` and `layout_with_metric`/`layout_members_with_metric`: observed allocated bytes with their own per-identity charge, unknown sizes, missing identities and conflicts, not physical or recoverable space. Totals are labelled Apparent size: `known_bytes + resolution_delta_bytes`. The charged record uses the authoritative size; aliases retain listed sizes, without full per-name correction or an error bound. Apparent size can exceed disk capacity; unique bytes per identity remain secondary detail. Cell areas and sizes use the same apparent total in both views: each known name contributes, and the tree/free/reserve scale is shared. `MetricSummary::apparent_bytes()` checks `known + delta = unique + shared` as u64; existing unique/shared fields remain identity-accounting facts, not area weights. Filter s/bare size conditions use listed logical bytes; d uses listed allocated bytes in both views. At a finished, unzoomed, proven whole-volume root in Allocated size, known final Free space and Reserved by Windows cells share the scanned tree's byte scale. The map is not a complete disk partition: estimated difference is text only, without an inaccessible-space block or implicit blank area. Real scans collect origin observations in RAM and resolve only conflicting hardlink identities on a cancellable generation-tagged worker after Finished. Stop/Escape and rescan/close also manage that worker without joining blocked I/O; listed sizes and logical filters remain unchanged. See the [composition contract](docs/core.md#measured-volume-components-without-an-inaccessible-space-block). The left status hover and the Details button show the status state before the first ·, or the first non-empty line of a scan error (or, if none, a layout error), up to 40 characters with an ellipsis when cut or when additional lines are omitted, followed by · Details. Activating Details (click, Enter or Space) opens the non-modal Status details window as a compact summary with the status figures, any error and focus on Show report, which switches to the one-datum-per-row full report with an always-visible scrollbar and focus (scrolled with the wheel or Page Up/Page Down) while Hide report returns to the summary. That report keeps all numeric detail (counts, sizes, identity, engine counters, volume and origin) alongside completeness, the latest directory failure and the counts-only engine report once it returns, while the accounting note lives in About and in the status bar's AccessKit label, and the volume-composition sentences keep their own rows. Ordinary inaccessible directories do not leave a red fatal-error message. A known zero-free capacity is displayed as zero, not unknown. Capacity comes from Windows GetDiskSpaceInformationW Actual allocation-unit fields for the global filesystem, not caller-quota totals. Query or conversion failure leaves both byte values unknown with a typed reason. The chooser and header retain the source and exact query-completion time in memory; their hover and accessible capacity details show source, query age and any failure reason. These observations are not an atomic snapshot with the file scan and are not persisted; [capacity semantics and unverified quota/pool limits](docs/core.md#windows-metadata-engine) remain separate from future map reconciliation. Watch for changes, the notices panel and Add bookmark / Bookmarks live in the same View menu; the watcher starts only after a scan finishes, and Rescan this folder always repeats a full scan and says why.

Select with a click, enter a directory or small-item aggregate with a double-click, and navigate with Back/Forward/Up/Home. Backspace goes up, Alt+Left/Right moves through history and Escape leaves the expression field if focused, otherwise closes Status details (returning focus to Details), then closes unfolded folders, before cancelling a scan. The expression field accepts the [documented filter grammar](docs/core.md#name-and-logical-size-filter): masks, folders, sizes, ages, attributes, classes and temporary tags. Invalid input keeps the previous valid expression. Highlight keeps full geometry; Filter excludes non-matches while retaining undecided files and separately labelled matched/undecided/full snapshot totals. Use the mode selector or Ctrl+Shift+F. Mode and expression are not saved. View lists Ctrl+1/2/3/4 tag assignment and Ctrl+0 clear, File classes… for session definitions, Flat Colors / File Classes (Ctrl+T) for paint style, Nested/Flat (Ctrl+Shift+V), Group by, Show/Clear ghosts and Options… for the minimum cell area, header height and small-sibling grouping. Class edits reparse the last valid filter; deletion in use requires confirmation and leaves a visible warning until the class is restored or the filter cleared. Explicit snapshots retain tags; classes and style remain session-only. Fuzzy keywords are not implemented.

Only the window geometry and the chosen theme are saved automatically in eframe's application-data directory, plus the separate `bookmarks.json` that View → Add bookmark… writes there: it holds the chosen names and paths and nothing else, and Remove, Clear all or deleting the file removes them. File → Save snapshot… (Ctrl+S) explicitly stores metadata, native names, the root path, tags, metric and normalized historical volume evidence. Open snapshot… (Ctrl+O) loads bounded version-1 files without visiting their stored paths; loaded views say not live and disable shell actions/Rescan. Save/Open wait for scanning and hard-link checks to stop. Export view as text… (Ctrl+E) previews the current drawn tree, zoom and active filter before saving. File shortcuts leave expression typing alone. Files contain private inventory data; share synthetic examples only. Limits, errors, synchronous-I/O caveats and the exact formats are in the [file contract](docs/core.md#snapshot-files-version-1). Startup errors returned by eframe print to stderr and exit with code 1; no native message box is implemented. Logical/folder/zoomed views have no volume cells. Unknown components are omitted with explanations; known zero is not unknown. An inaccessible-space block is not implemented; the running not-yet-scanned estimate is separate from inaccessible bytes. Real-provider cloud behavior, graphics-driver fallback and full DPI/accessibility acceptance are still pending; see the engine's [unverified limits](docs/core.md#windows-metadata-engine).

## Measuring the scanner

On Windows, run the headless example against an authorized local directory:

```text
cargo run --release --locked --example scan_bench -- "C:\scan-fixture" --workers 2
```

It reads metadata only and prints counts and timings, never scanned paths or names. Workers may be 1–16; zero or omitting the option uses the storage policy, capped by available parallelism: four for no-seek storage and provisionally four for seek-penalty/unknown storage. The SSD choice comes from a completed local repeated-tree worker curve; the HDD choice is underpowered and confounded by unequal roots and uncontrolled cache state. Neither is a public benchmark or a promise for another machine. The reported `workers`, `seek_penalty` and `mft_ordered` show the effective choice. Only positively identified NTFS seek-penalty volumes order pending work by MFT record number; other volumes retain the existing DFS/shared-stealing behavior. See the [engine contract](docs/core.md#windows-metadata-engine) for validation checks and limits. The headless consumer blocks for events and drains continuously without layout or painting. `--unthrottled-drain` (also `--unthrottled`) explicitly selects this default. `--ui-cadence` instead uses a 33 ms cadence and approximately 4 ms drain budget for a diagnostic comparison, not a GUI responsiveness test.

Use `--time-limit-seconds 90` for a fixed observation window (1–590 seconds). It requests cancellation at the limit, keeps draining to the single terminal and labels the result `run_partial=1`; it cannot interrupt synchronous Windows I/O. Keep an external hard timeout and memory limit as a safety net. Every five seconds, progress includes cumulative counts and window entries/s and directories/s, so a killed run still has a labelled lower-bound observation. Partial rates count received directory records, including discovered but unenumerated directories; they are not completed-directory rates. Producer wall time includes backpressure. Per-worker accumulated API/wait times overlap; do not add them to infer elapsed scan time. The first received batch includes the root-only publication, not necessarily a populated subtree.

The index-memory breakdown includes stored-record, name-byte-arena and whole-name boundary-table capacities, the optional-identity side vector and an approximate per-identity accounting-table allocation, including the full key and value size rather than the key alone; the reducer also reports its index/key estimates just before releasing producer keys. It excludes allocator headers, thread/runtime overhead and other process allocations, and is not a measured peak. Measure process memory externally. Compact storage has representation ceilings, not a safe total-memory budget: whole-volume scans can still hit a process-memory guard and trigger paging on the system drive. A bounded event channel and pending-work budget do not prevent that. Stop rather than raising a guard to finish a large run. When sampling process CPU time externally, record whether it is final process time or a last-live-sample lower bound; exclude the printed sample hold from the wall-time denominator, and do not confuse CPU/wall with per-core CPU percentage. Pending-path charges and peak node counts are separate estimates, not peak working set. Report resource-limit hits, inaccessible/partial directories, protocol diagnostics and cache state with all timing results. `--hold-for-sample` adds a 1500 ms pause after `scan_done=1` for external memory sampling; that pause is excluded from scan timings.

For an in-memory scaling check, replace the root with `--synthetic-million`:

```text
cargo run --release --locked --example scan_bench -- --synthetic-million --hold-for-sample
```

It streams exactly one million synthetic entries without a full producer plan or filesystem I/O. It retains the index, treemap layout and highlight results; with the default desktop feature, it also runs the actual egui paint preparation and retains cells/font cache. It opens no native window and creates no GL context. The local memory observation in the [core contract](docs/core.md#metadata-index) is not a public benchmark or certification of the full application's memory target; native/GPU allocations and interactive cache replacement are not exercised.

For repeatable small trees, use one warm-up and one measured run, recording hardware, permissions and cache state; a warm-up does not prove every metadata page stayed cached. For HDD comparisons without cache clearing, use disjoint comparable subtrees and fixed observation limits, recording early completions and differences in directory density. Such runs are first-observed, not certified cold; different scheduling orders can also visit different populations within a partial window. Start with a small fixture, use an external timeout and memory limit for larger roots, and never publish a real disk inventory. These measurements do not establish GUI responsiveness, physical attribution or equality with Windows volume-used bytes.

## Documentation site

The wiki lives in `wiki/`, uses the default VitePress theme and is published at <https://yivas.github.io/hogmap/>. It describes implemented behavior separately from planned application features. Keep the [core contract](docs/core.md) as the primary technical reference instead of maintaining competing copies.

The documentation tool versions are pinned in `wiki/package.json` and its lockfile. With the declared Node version and documentation dependencies available, run from the repository root:

```text
npm --prefix wiki run build
npm --prefix wiki run preview
```

Preview binds only to `127.0.0.1:4175`; open <http://127.0.0.1:4175/hogmap/>. Building the site is separate from building the Rust core. The Pages runner restores the locked dependencies with lifecycle scripts disabled, audits them and builds the site; no application release or tag is created by publishing documentation.

## Keep private data out

Issues and pull requests are public and permanent. Do not include:

- credentials, tokens or account identifiers;
- personal paths, user names or machine names;
- disk or file inventories, or folder listings;
- screenshots that show folder or file names.

Describe the shape of the problem instead. The folder structure, the file type, the filesystem and the size range are usually enough.

## Security reports

A vulnerability goes through the private channel described in [SECURITY.md](SECURITY.md), not a public issue.

## Pull request flow

1. Find or open the issue that describes the change.
2. Keep the pull request to one subject, and explain what it changes for a reader of these documents or for a future user of the tool.
3. Keep every claim about status accurate. A tested core is not a tested application, and no version, speed or compatibility claim may run ahead of its evidence.
4. Push to a branch in your fork and open the pull request against `main`.

Reviews are done by the maintainer. No review time is promised, and a pull request can be declined because the design is still open.

## Code of conduct

Participation follows [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
