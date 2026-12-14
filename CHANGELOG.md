# Changelog

All notable changes to HogMap are recorded here. Section names follow Keep a Changelog and the
version line follows Semantic Versioning. Nothing has been published yet, so every entry sits
under Unreleased; each version section will be added with its `YYYY-MM-DD` date when one ships.

## Unreleased

### Added

- Unfold a folder inside its own rectangle with a primary click, one more level per click
- Unfold with Enter or Space on a focused folder, exactly as a primary click does
- Keep the unfolded content when a file inside it is selected
- Close the unfolded content with a click outside it, on the map background or on the drawn root
- Close the unfolded content with Escape, before that key stops a scan
- Close the unfolded content when the view turns Flat or grouped, or after a rescan or snapshot
- Announce in the status line when a click cannot draw any new cell

### Changed

- Stop promising "Click to unfold" on the drawn root and in flat or grouped views, which answer no such click
- Move full status details from the status hover to a Status details window opened via Details, starting with a compact summary and expanding to a scrollable report, with Escape leaving the expression field if focused, then closing Status details, then closing unfolded folders, and finally cancelling
- List the expanded Status details report one datum per row with an always-visible scrollbar, keeping the accounting note in About and the status bar's accessible text, and raise light-theme contrast for disabled controls and selected menu items to measured AA levels
