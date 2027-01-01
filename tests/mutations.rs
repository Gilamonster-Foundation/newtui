//! **Every guard here has a defect it is known to catch.**
//!
//! A guard is a claim about a defect that is not present. That claim is exactly
//! the shape a broken guard satisfies for free — the whole false-completeness
//! class this crate exists to refuse, living in the crate's own tests. Prose
//! mutation tables (a review's, a design doc's, a PR body's) do not close it:
//! nobody re-runs a table, and the one bug this crate has already shipped
//! landed ONE COMMIT after the fix that created the flag it broke.
//!
//! So: each entry below is a real edit to a real source file, applied to a
//! copy of this crate, with the name of the test that must go RED. If the
//! mutation stops applying (the code moved) or the test stops failing (the
//! guard rotted), this runner fails and says which.
//!
//! **Adding a guard? Mark it, and add its mutation here.** A guard declares
//! itself with `// GUARD: <the filter cargo test takes>` above its
//! declaration, and `every_registered_guard_is_pinned_by_a_mutation` requires
//! the marked set and the `expect_red` set to MATCH — every registered guard
//! has a mutation, every mutation names a registered guard, both directions
//! failing the build. That replaced a `checked >= 10` count, which closed
//! neither: an eleventh guard with no mutation stayed green, and so did a
//! deleted row.
//!
//! Not a mutation *testing* tool. It does not generate mutants or measure a
//! score; it pins the handful a human argued about, which is the part a
//! generated score cannot tell you.
//!
//! Excluded from `cargo test` by `test = false` in `Cargo.toml` (it shells out
//! to cargo, so running it inside every ordinary test run would nest builds).
//! `just mutations` runs it, and `just check` includes that.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// One defect, and the guard that must notice it.
struct Mutation {
    /// The defect, in the words a PR would use.
    defect: &'static str,
    /// File to edit, relative to the crate root.
    file: &'static str,
    /// Text to replace. Must occur EXACTLY ONCE — a stale needle that matches
    /// nothing would make the mutant identical to the original, and a guard
    /// that goes green on an unmutated copy proves nothing.
    from: &'static str,
    /// What to put there instead.
    to: &'static str,
    /// The test that must FAIL, as `cargo test` prints it.
    expect_red: &'static str,
    /// Extra cargo arguments. `--doc` for a doctest guard: `cargo test
    /// <filter>` SKIPS doctests entirely, silently, which would hand this
    /// runner a green from a section that never ran — the class again, in the
    /// tool built to pin the class.
    cargo_args: &'static [&'static str],
}

/// The table. At least one row per guard in this crate — a guard may have
/// several, when there is more than one way to break the thing it holds.
const MUTATIONS: &[Mutation] = &[
    Mutation {
        defect: "the title drag ignores the offset at the original press",
        file: "src/interface/dialog/session/pointer.rs",
        from: "let position = press.moved(x, y);",
        to: "let position = press.origin();",
        expect_red: "title_drag_keeps_the_grab_point_and_stays_in_its_owner",
        cargo_args: &["--test", "dialog"],
    },
    Mutation {
        defect: "the scrollbar thumb is painted but ignores pointer drags",
        file: "src/interface/dialog/session/pointer.rs",
        from: "Some(Drag::Thumb { index, bar }) => self.seek(index, bar.axis, bar.drag_to(x, y)),",
        to: "Some(Drag::Thumb { .. }) => {},",
        expect_red: "scrollbar_arrows_track_thumb_and_wheel_share_the_painted_coordinates",
        cargo_args: &["--test", "dialog"],
    },
    Mutation {
        defect: "completing a live job steals keyboard focus from the failure",
        file: "src/components/accordion/mod.rs",
        from: "if initial && !self.items.is_empty() {",
        to: "if !self.items.is_empty() {",
        expect_red: "failure_stays_anchored_while_other_jobs_finish",
        cargo_args: &["--test", "accordion"],
    },
    Mutation {
        defect: "a refresh treats an explicit close as permission to reopen on start",
        file: "src/components/accordion/spec.rs",
        from: "r.expanded = r.manual.unwrap_or(spec.expand_on_start);",
        to: "r.expanded = spec.expand_on_start;",
        expect_red: "manual_choices_belong_to_occurrences",
        cargo_args: &["--test", "accordion"],
    },
    Mutation {
        defect: "an opening key loses its override when the window was automatic",
        file: "src/components/accordion/input.rs",
        from: "self.readings[i].manual = Some(open);",
        to: "self.readings[i].manual = None;",
        expect_red: "small_live_accordions_exhaust_their_graphs",
        cargo_args: &["--test", "accordion_explorer"],
    },
    Mutation {
        defect: "a second close shortcut discards the pending edits",
        file: "src/components/doc_tabs.rs",
        from: "if key == Key::Enter {",
        to: "if matches!(key, Key::Enter | Key::Ctrl('w')) {",
        expect_red: "every_document_transition_protects_unsaved_work",
        cargo_args: &["--test", "doc_tabs"],
    },
    Mutation {
        defect: "an external conflict loses its strip marker",
        file: "src/widget/doc_tabs.rs",
        from: "if tab.stale {",
        to: "if false {",
        expect_red: "active_title_and_both_alerts_survive_every_width",
        cargo_args: &["--test", "doc_strip"],
    },
    Mutation {
        defect: "reload clobbers local edits on conflict",
        file: "newtui-markdown/src/lib.rs",
        from: "if decision == ExternalChange::Reload {",
        to: "if true {",
        expect_red: "external_writes_cannot_replace_a_dirty_buffer",
        cargo_args: &["-p", "newtui-markdown", "--test", "documents"],
    },
    Mutation {
        defect: "a hidden field leaks its prior draft into the root result",
        file: "src/components/compound_picker/mod.rs",
        from: "if !self.active {",
        to: "if false {",
        expect_red: "hidden_effort_cannot_leak_into_the_result",
        cargo_args: &["--test","compound_picker"],
    },
    Mutation {
        defect: "a dependency change silently selects the first zone",
        file: "src/components/compound_picker/mod.rs",
        from: "Control::Picker(p) => p.refresh(catalog),",
        to: "Control::Picker(p) => { p.refresh(catalog); p.browse(crate::Key::Down); },",
        expect_red: "changed_region_requires_deliberate_zone_reselection",
        cargo_args: &["--test","compound_dependencies"],
    },
    Mutation {
        defect: "Esc commits the form instead of discarding the draft",
        file: "src/components/compound_picker/input.rs",
        from: "return Flow::Close(false);",
        to: "return Flow::Close(true);",
        expect_red: "bounded_compound_forms_exhaust_their_graphs",
        cargo_args: &["--test","compound_explorer"],
    },
    Mutation {
        defect: "identical labels erase the off-focus child state",
        file: "src/components/compound_picker/presentation.rs",
        from: "Fingerprint::compound(self.view(), children)",
        to: "Fingerprint::compound(self.view(), { let _: Vec<Fingerprint> = children; Vec::new() })",
        expect_red: "identical_labels_retain_hidden_queries_and_choice_ids",
        cargo_args: &["--test","compound_explorer"],
    },
    Mutation {
        defect: "losing the draft silently selects the first dial stop",
        file: "src/components/dialer/mod.rs",
        from: "self.index = None;",
        to: "self.index = (!self.stops().is_empty()).then_some(0);",
        expect_red: "invalidating_a_draft_never_selects_another_stop",
        cargo_args: &["--test", "dialer"],
    },
    Mutation {
        defect: "off-focus dial positions with identical labels collapse into one state",
        file: "src/components/dialer/mod.rs",
        from: ".and(self.position().unwrap_or(0))",
        to: ".and(0)",
        expect_red: "unfocused_drafts_with_identical_labels_keep_their_identity",
        cargo_args: &["--test", "dialer"],
    },
    Mutation {
        defect: "Esc applies a dial draft",
        file: "src/components/dialer/mod.rs",
        from: "return Flow::Close(false);",
        to: "return Flow::Close(true);",
        expect_red: "bounded_dialers_exhaust_every_stop_mask",
        cargo_args: &["--test", "dialer"],
    },
    Mutation {
        defect: "filtering away every match hides the retained picker draft from exploration",
        file: "src/components/picker/presentation.rs",
        from: "self.draft.as_deref(),",
        to: "self.candidate_id(),",
        expect_red: "hidden_drafts_and_offscreen_catalog_data_are_fingerprinted",
        cargo_args: &["--test", "picker"],
    },
    Mutation {
        defect: "refresh silently accepts a replacement for a missing picker candidate",
        file: "src/components/picker/mod.rs",
        from: "self.draft = None;",
        to: "self.draft = self.catalog.choices().first().map(|c| c.id.clone());",
        expect_red: "refresh_never_accepts_a_new_occupant_of_the_old_index",
        cargo_args: &["--test", "picker"],
    },
    Mutation {
        defect: "the second Esc applies the picker instead of cancelling",
        file: "src/components/picker/presentation.rs",
        from: "return Flow::Close(false);",
        to: "return Flow::Close(true);",
        expect_red: "bounded_search_and_navigation_exhaust_the_reachable_graph",
        cargo_args: &["--test", "picker"],
    },
    Mutation {
        defect: "the linked host paints an empty counterpart anchor as an actual source row",
        file: "examples/support/linked.rs",
        from: "MappedLocation::Boundary(_) => None,",
        to: "MappedLocation::Boundary(_) => position.cursor,",
        expect_red: "tests::linked_host_uses_component_rows_and_never_marks_an_anchor_as_source",
        cargo_args: &["-p", "newtui-catalog", "--lib"],
    },
    Mutation {
        defect: "linked pane focus changes feed a rounded counterpart back into the original selection",
        file: "src/components/linked_panes.rs",
        from: "self.focus = side;",
        to: "self.focus = side; self.synchronize();",
        expect_red: "linked_cursors_follow_regions_without_losing_focus_roundtrips",
        cargo_args: &["--test", "linked_panes"],
    },
    Mutation {
        defect: "an arrow at a pane boundary changes the other selection despite no active movement",
        file: "src/components/linked_panes.rs",
        from: "if next == self.position(self.focus).cursor {",
        to: "if false {",
        expect_red: "saturated_navigation_preserves_the_other_selection_after_focus_changes",
        cargo_args: &["--test", "linked_panes"],
    },
    Mutation {
        defect: "a deleted counterpart boundary is misrepresented as an unrelated actual row",
        file: "src/components/linked_panes.rs",
        from: "MappedLocation::Boundary(target.start)",
        to: "MappedLocation::Row(target.start.saturating_sub(1))",
        expect_red: "missing_counterparts_keep_boundaries_instead_of_claiming_real_lines",
        cargo_args: &["--test", "linked_panes"],
    },
    Mutation {
        defect: "linked scroll offsets disappear from the default observable fingerprint",
        file: "src/components/linked_panes.rs",
        from: "                position.offset,",
        to: "                0,",
        expect_red: "linked_scroll_cursor_mode_and_correspondence_stay_in_the_fingerprint",
        cargo_args: &["--test", "linked_panes"],
    },
    Mutation {
        defect: "the numeric pane component queries the filesystem while handling a key",
        file: "src/components/linked_panes.rs",
        from: "        let position = self.position(self.focus);",
        to: "        let _ = std::fs::metadata(\".\"); let position = self.position(self.focus);",
        expect_red: "linked_panes_has_no_host_effect_entry_points",
        cargo_args: &["--test", "linked_panes"],
    },
    Mutation {
        defect: "an unfolded frame shows its whole body instead of a bounded window",
        file: "src/components/fold_list.rs",
        from: "item.rows.min(self.cap())",
        to: "item.rows",
        expect_red: "an_expanded_frame_never_shows_more_than_its_window",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "Down leaves an unfolded frame without scrolling the rows below its window",
        file: "src/components/fold_list.rs",
        from: "if !self.scroll_selected(1) {",
        to: "if true {",
        expect_red: "arrows_scroll_an_expanded_frame_before_leaving_it",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "a scrollbar thumb rests on the top of its track while rows are hidden above",
        file: "src/components/fold_list.rs",
        from: "scaled.clamp(1, track - 1)",
        to: "scaled",
        expect_red: "the_thumb_touches_an_end_only_when_the_content_does",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "selecting a frame below the viewport leaves the list where it was",
        file: "src/components/fold_list.rs",
        from: "} else if start.saturating_add(frame) > self.top.saturating_add(capacity) {",
        to: "} else if false {",
        expect_red: "the_selected_frame_stays_inside_the_viewport",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "the list's scroll position disappears from the observable fingerprint",
        file: "src/components/fold_list.rs",
        from: "Fingerprint::of_view(&self.view()).and(self.top)",
        to: "Fingerprint::of_view(&self.view())",
        expect_red: "fold_offsets_and_the_viewport_top_stay_in_the_fingerprint",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "the fold component queries the filesystem while handling a key",
        file: "src/components/fold_list.rs",
        from: "Key::Esc => return Flow::Close(false),",
        to: "Key::Esc => { let _ = std::fs::metadata(\".\"); return Flow::Close(false) }",
        expect_red: "fold_list_has_no_host_effect_entry_points",
        cargo_args: &["--test", "fold_list"],
    },
    Mutation {
        defect: "live chart captions advance while the plotted history stays frozen",
        file: "examples/support/fixtures.rs",
        from: "let history = stream.histories();",
        to: "let history = DemoStream::default().histories();",
        expect_red: "tests::animated_numeric_pieces_change_real_chart_cells_and_pause_exactly",
        cargo_args: &["-p", "newtui-catalog", "--lib"],
    },
    Mutation {
        defect: "butterfly history repeats the latest samples instead of advancing through time",
        file: "src/widget/butterfly_history.rs",
        from: "let left = sample_at_age(tx, age);",
        to: "let left = sample_at_age(tx, 0);",
        expect_red: "butterfly_history_preserves_time_order_and_newest_alignment",
        cargo_args: &["--test", "butterfly_history"],
    },
    Mutation {
        defect: "both butterfly wings read transmit history while receive data is ignored",
        file: "src/widget/butterfly_history.rs",
        from: "let right = sample_at_age(rx, age);",
        to: "let _ = rx; let right = sample_at_age(tx, age);",
        expect_red: "butterfly_history_keeps_independent_wings_on_a_shared_scale",
        cargo_args: &["--test", "butterfly_history"],
    },
    Mutation {
        defect: "a machine reading that is missing is shown as a measured zero",
        file: "src/widget/machine_card.rs",
        from: "value.filter(|value| value.is_finite())",
        to: "Some(value.filter(|value| value.is_finite()).unwrap_or(0.0))",
        expect_red: "machine_card_shows_a_missing_reading_differently_from_zero",
        cargo_args: &["--test", "machine_card"],
    },
    Mutation {
        defect: "memory shared by the CPU and GPU is charted a second time as GPU memory",
        file: "src/widget/machine_card.rs",
        from: "        sections.push((busy_title(\"GPU\", gpu.busy), busy_graph(gpu.busy)));",
        to: "        sections.push((busy_title(\"GPU\", gpu.busy), busy_graph(gpu.busy))); sections.push((memory_title(card), pool_graph(card.memory)));",
        expect_red: "machine_card_charts_a_shared_pool_exactly_once",
        cargo_args: &["--test", "machine_card"],
    },
    Mutation {
        defect: "diff cells retain their text but lose every source location",
        file: "src/widget/diff.rs",
        from: "sources.extend(rendered.sources);",
        to: "let _ = rendered.sources;",
        expect_red: "visible_diff_source_spans_retain_their_model_and_side_addresses",
        cargo_args: &["--test", "diff_sources"],
    },
    Mutation {
        defect: "a source span borrows its hunk index as its file index",
        file: "src/widget/diff.rs",
        from: "file: source.file,",
        to: "file: source.hunk,",
        expect_red: "visible_diff_source_spans_retain_their_model_and_side_addresses",
        cargo_args: &["--test", "diff_sources"],
    },
    Mutation {
        defect: "a layout line target forgets its old-file line number",
        file: "src/widget/diff.rs",
        from: "            old: self.old,",
        to: "            old: None,",
        expect_red: "diff_row_targets_survive_blank_clipped_and_metadata_rows",
        cargo_args: &["--test", "diff_layout"],
    },
    Mutation {
        defect: "an old-side pane keeps added lines that exist only in the new file",
        file: "src/widget/diff.rs",
        from: "(Row::Source(source), DiffSide::Old) => source.old.is_some(),",
        to: "(Row::Source(source), DiffSide::Old) => true,",
        expect_red: "independent_diff_panes_keep_side_addresses_and_windows",
        cargo_args: &["--test", "diff_layout"],
    },
    Mutation {
        defect: "a fold target omits the last context entry it hides",
        file: "src/widget/diff.rs",
        from: "..sources[end - data.context - 1].index + 1",
        to: "..sources[end - data.context - 1].index",
        expect_red: "diff_folds_keep_addresses_without_retaining_source",
        cargo_args: &["--test", "diff_layout"],
    },
    Mutation {
        defect: "the right pane retains a local start column in the full output row",
        file: "src/widget/diff.rs",
        from: "span.output_columns.start += left_width + 3;",
        to: "span.output_columns.start += 0;",
        expect_red: "visible_diff_source_spans_retain_their_model_and_side_addresses",
        cargo_args: &["--test", "diff_sources"],
    },
    Mutation {
        defect: "a valid content identifier is parsed but checked against the record's own identifier instead of the supplied address",
        file: "newtui-corpus/src/artifact.rs",
        from: ".ensure_content_id(&id)",
        to: ".ensure_content_id(&self.corpus.content_id().unwrap())",
        expect_red: "canonical_bytes_and_identity_are_owned_by_content_addressable",
        cargo_args: &["-p", "newtui-corpus", "--test", "artifact"],
    },
    Mutation {
        defect: "an incomplete corpus accepts transitions after the explorer's declared state cap",
        file: "newtui-corpus/src/validate.rs",
        from: "if open.len() as u64 >= self.domain.max_states {",
        to: "if false && open.len() as u64 >= self.domain.max_states {",
        expect_red: "a_capped_verdict_cannot_excuse_edges_after_the_state_limit",
        cargo_args: &["-p", "newtui-corpus", "--test", "artifact"],
    },
    Mutation {
        defect: "the recorder removes the first user's property instead of its known positional entry",
        file: "newtui-corpus/src/capture.rs",
        from: "report.properties.remove(recorder_index);",
        to: "report.properties.remove(0);",
        expect_red: "duplicate_named_properties_keep_positions_and_retirement",
        cargo_args: &["-p", "newtui-corpus", "--test", "capture"],
    },
    Mutation {
        defect: "the portable checker accepts a changed close flow because all views remain reachable",
        file: "newtui-corpus/src/conformance.rs",
        from: "if Flow::from(flow) != step.flow {",
        to: "if false && Flow::from(flow) != step.flow {",
        expect_red: "the_same_reachable_views_do_not_excuse_different_flows_or_intents",
        cargo_args: &["-p", "newtui-corpus", "--test", "conformance"],
    },
    Mutation {
        defect: "the BSP host retains pane labels and dividers but drops the existing widgets inside them",
        file: "examples/support/bsp.rs",
        from: "kind.output(sample, usize::from(pane.width))\n                        .expect(\"a pane owns a real widget\")",
        to: "WidgetOutput::new(vec![])",
        expect_red: "tests::bsp_host_renders_existing_widgets_inside_real_geometry",
        cargo_args: &["-p", "newtui-catalog", "--lib"],
    },
    Mutation {
        defect: "the catalog omits an exported layout primitive while component and widget inventories still match",
        file: "docs/CATALOG.md",
        from: "<!-- layout: bsp -->",
        to: "<!-- omitted layout: bsp -->",
        expect_red: "catalog_lists_every_component_export",
        cargo_args: &["--test", "catalog"],
    },
    Mutation {
        defect: "a unified new-side gutter borrows the old address on additions",
        file: "src/widget/diff.rs",
        from: "address(source.new, new_digits)",
        to: "address(source.old, new_digits)",
        expect_red: "diff_geometry_preserves_source_addresses",
        cargo_args: &["--test", "diff_widget"],
    },
    Mutation {
        defect: "source glyph replacement accounting disappears while sanitized cells still render",
        file: "src/widget/diff.rs",
        from: "escaped += replacements(text);",
        to: "escaped += 0;",
        expect_red: "diff_escapes_survive_tiny_rectangles",
        cargo_args: &["--test", "diff_widget"],
    },
    Mutation {
        defect: "widening the stored f32 ratio before multiplication loses a cell at decimal dial boundaries",
        file: "src/layout/bsp.rs",
        from: "let first_extent = (f32::from(available) * ratio).floor() as u16;",
        to: "let first_extent = (f64::from(available) * f64::from(ratio)).floor() as u16;",
        expect_red: "ten_available_cells_follow_the_stored_f32_proportion",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "BSP geometry reuses cell widths calculated for a 200-column area during a shrink",
        file: "src/layout/bsp.rs",
        from: "let first_extent = (f32::from(available) * ratio).floor() as u16;",
        to: "let first_extent = ((199.0 * ratio).floor() as u16).min(available);",
        expect_red: "bsp_ratio_resize_round_trip_and_paths_are_exact",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "a split path labels the first subtree as the second and no longer locates its divider",
        file: "src/layout/bsp.rs",
        from: "            path.push(false);",
        to: "            path.push(true);",
        expect_red: "bsp_ratio_resize_round_trip_and_paths_are_exact",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "BSP children consume the divider cell, overlapping the declared split border",
        file: "src/layout/bsp.rs",
        from: "    let divider = extent.min(1);",
        to: "    let divider = 0;",
        expect_red: "bounded_bsp_ratios_are_exhaustively_clean",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "ratio edits always store one half instead of the host's bounded selection",
        file: "src/layout/bsp.rs",
        from: "        *stored_ratio = ratio;",
        to: "        *stored_ratio = 0.5; let _ = ratio;",
        expect_red: "bounded_bsp_ratios_are_exhaustively_clean",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "changed-pane projection reports every pane, forcing reflow even when geometry is identical",
        file: "src/layout/bsp.rs",
        from: "        .filter(|id| before.get(id) != after.get(id))",
        to: "        .filter(|_| true)",
        expect_red: "changed_projection_reports_only_changed_added_or_removed_ids",
        cargo_args: &["--test", "layout"],
    },
    Mutation {
        defect: "Shrink loses its MIN_ROWS floor, so a modal can shrink past its own hint line",
        file: "src/layout/modal.rs",
        from: "self.requested = granted.saturating_sub(1).max(MIN_ROWS);",
        to: "self.requested = granted.saturating_sub(1);",
        expect_red: "never_below_the_minimum_and_never_granted_past_the_screen",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "a drag to zero or one row is requested as-is instead of floored at MIN_ROWS",
        file: "src/layout/modal.rs",
        from: "self.requested = rows.max(MIN_ROWS);",
        to: "self.requested = rows;",
        expect_red: "never_below_the_minimum_and_never_granted_past_the_screen",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "a second zoom leaves the modal filling the screen instead of restoring its height",
        file: "src/layout/modal.rs",
        from: "                    self.requested = previous;",
        to: "                    self.requested = FILL; let _ = previous;",
        expect_red: "zoom_fills_and_a_second_zoom_restores_the_prior_height",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "Grow steps from the request, banking rows past the clamped screen",
        file: "src/layout/modal.rs",
        from: "self.requested = granted.saturating_add(1).max(MIN_ROWS);",
        to: "self.requested = self.requested.saturating_add(1).max(MIN_ROWS);",
        expect_red: "grow_and_shrink_step_one_row_from_what_is_on_screen_and_leave_zoom",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "a drag while zoomed keeps the zoom, so the next zoom restores a stale height",
        file: "src/layout/modal.rs",
        from: "            SizeKey::To(rows) => {\n                self.before_zoom = None;",
        to: "            SizeKey::To(rows) => {",
        expect_red: "a_drag_sets_the_exact_height_floored_and_leaves_zoom",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "apply reports a change on every key, so the host relayouts on a no-op",
        file: "src/layout/modal.rs",
        from: "(self.requested != before).then_some(self.requested)",
        to: "{ let _ = before; Some(self.requested) }",
        expect_red: "a_shrink_at_the_minimum_changes_nothing",
        cargo_args: &["--test", "modal"],
    },
    Mutation {
        defect: "the modal host steps from its request rather than the height the screen granted",
        file: "examples/support/modal.rs",
        from: "self.size.apply(intent, self.granted());",
        to: "self.size.apply(intent, self.size.requested());",
        expect_red: "tests::modal_host_sizes_from_the_granted_height_and_zoom_round_trips",
        cargo_args: &["-p", "newtui-catalog", "--lib"],
    },
    Mutation {
        defect: "the live catalog draws its chrome but drops the widget cells",
        file: "newtui-catalog/src/lib.rs",
        from: "Paragraph::new(ratatui_lines(&output, |tone| palette.tone(tone))),",
        to: "Paragraph::new({ let _ = output; \"\" }),",
        expect_red: "tests::actual_host_preserves_widget_cells_across_fixtures_and_viewports",
        cargo_args: &["-p", "newtui-catalog", "--lib"],
    },
    Mutation {
        defect: "an unmapped host key is printed as Escape, hiding which event a counterexample delivered",
        file: "src/key.rs",
        from: "Self::Other => f.write_str(\"Other\")",
        to: "Self::Other => f.write_str(\"Esc\")",
        expect_red: "key::tests::every_named_key_has_a_distinct_rendering_and_escape_identity",
        cargo_args: &[],
    },
    Mutation {
        defect: "an undeclared host label glyph disappears into whitespace \
                 instead of leaving a visible, single-column replacement",
        file: "src/widget/output.rs",
        from: "    } else {\n        '?'\n    }",
        to: "    } else {\n        ' '\n    }",
        expect_red: "undeclared_label_glyphs_are_visibly_replaced",
        cargo_args: &[],
    },
    Mutation {
        defect: "gauge ignores its numeric inputs and always renders half full",
        file: "src/widget/gauge.rs",
        from: "    let level = ratio(value, maximum);",
        to: "    let level = 0.5;\n    let _ = (value, maximum);",
        expect_red: "gauge_fill_is_monotone_in_value",
        cargo_args: &[],
    },
    Mutation {
        defect: "the widget alphabet declares an emoji that takes two columns",
        file: "src/widget/output.rs",
        from: "(0x2713, 0x2718),",
        to: "(0x2705, 0x2718),",
        expect_red: "every_declared_glyph_is_one_column",
        cargo_args: &["--test", "alphabet"],
    },
    Mutation {
        defect: "the widget alphabet declares combining marks that take no column",
        file: "src/widget/output.rs",
        from: "(0x0400, 0x0482),",
        to: "(0x0400, 0x0489),",
        expect_red: "every_declared_glyph_is_one_column",
        cargo_args: &["--test", "alphabet"],
    },
    Mutation {
        defect: "a word split across checklist rows loses the character after the split",
        file: "src/widget/checklist.rs",
        from: "let (take, skip) = space.map_or((room, 0), |space| (space, 1));",
        to: "let (take, skip) = space.map_or((room, 1), |space| (space, 1));",
        expect_red: "wrapping_keeps_every_character_in_order",
        cargo_args: &["--test", "checklist"],
    },
    Mutation {
        defect: "a short checklist shows its first rows and scrolls the active step out of view",
        file: "src/widget/checklist.rs",
        from: "let start = body.focus.min(",
        to: "let start = 0.min(",
        expect_red: "a_short_viewport_keeps_the_header_and_the_active_step",
        cargo_args: &["--test", "checklist"],
    },
    Mutation {
        defect: "a checklist hides rows above and below its viewport without a notice",
        file: "src/widget/checklist.rs",
        from: "(start + after > 0).then_some(",
        to: "(start + after > usize::MAX - 1).then_some(",
        expect_red: "a_short_viewport_keeps_the_header_and_the_active_step",
        cargo_args: &["--test", "checklist"],
    },
    Mutation {
        defect: "a checklist with no column for step text drops the text without a fallback notice",
        file: "src/widget/checklist.rs",
        from: "(0, Some(\"marks\"))",
        to: "(0, None)",
        expect_red: "a_checklist_too_narrow_for_text_says_so",
        cargo_args: &["--test", "checklist"],
    },
    Mutation {
        defect: "sparkline keeps the oldest visible samples instead of the newest",
        file: "src/widget/sparkline.rs",
        from: "    let data: Vec<f64> = values.iter().rev().take(width).rev().copied().collect();",
        to: "    let data: Vec<f64> = values.iter().take(width).copied().collect();",
        expect_red: "sparkline_preserves_sample_order_and_right_alignment",
        cargo_args: &[],
    },
    Mutation {
        defect: "a real widget returns no lines, making an `all`-based width \
                 assertion vacuously green unless the rectangle's height is \
                 part of the same domain guard",
        file: "src/widget/sparkline.rs",
        from: "    WidgetOutput::new(lines)\n}",
        to: "    WidgetOutput::new(vec![])\n}",
        expect_red: "every_widget_survives_the_full_numeric_domain_and_degenerate_rectangles",
        cargo_args: &[],
    },
    Mutation {
        defect: "an empty widget passes width checking because `all` over no \
                 lines is true, despite a non-empty requested height",
        file: "src/widget/output.rs",
        from: "        if self.lines.len() != height {",
        to: "        if false {",
        expect_red: "widget::output::tests::an_empty_result_cannot_pass_a_nonempty_height",
        cargo_args: &[],
    },
    Mutation {
        defect: "a widget line may occupy fewer display columns than the \
                 rectangle promised to its host",
        file: "src/widget/output.rs",
        from: "            if actual != width {",
        to: "            if false {",
        expect_red: "widget::output::tests::every_line_must_use_the_declared_width",
        cargo_args: &[],
    },
    Mutation {
        defect: "the closed single-column alphabet accepts every glyph, so \
                 an emoji makes the character count lie about display width",
        file: "src/widget/output.rs",
        from: "text.chars().find(|glyph| !is_declared_glyph(*glyph))",
        to: "text.chars().find(|_| false)",
        expect_red: "widget::output::tests::the_single_column_alphabet_is_closed",
        cargo_args: &[],
    },
    Mutation {
        defect: "the end-of-search assignment overwrites a depth truncation \
                 (the bug fixed in 5307cd7)",
        file: "src/explore.rs",
        from: "report.exhausted &= queue.is_empty()",
        to: "report.exhausted = queue.is_empty()",
        expect_red: "tests::a_depth_capped_search_is_a_sample_and_admits_it",
        cargo_args: &[],
    },
    Mutation {
        defect: "the fingerprint's identity is a FLATTENED STRING again — the \
                 structural boundary between a view and a caller's seed \
                 removed, so a separator that is content merges two states \
                 and the walk drops everything reachable only through the \
                 second",
        file: "src/component.rs",
        from: "        Self {
            base: FingerprintBase::View(view.clone()),
            extra: Vec::new(),
        }",
        to: "        Self::of(Fingerprint {
            base: FingerprintBase::View(view.clone()),
            extra: Vec::new(),
        })",
        expect_red: "tests::a_state_the_fingerprint_merges_is_a_state_the_walk_drops",
        cargo_args: &[],
    },
    Mutation {
        defect: "`and` is an UNFRAMED ACCUMULATOR again — folds run together, \
                 so `.and(\"y\").and(\"z\")` is the same state as \
                 `.and(\"y\\u{1d}z\")`",
        file: "src/component.rs",
        from: "        self.extra.push(more.to_string());",
        to: "        if let Some(last) = self.extra.last_mut() {
            last.push('\\u{1d}');
            last.push_str(&more.to_string());
        } else {
            self.extra.push(more.to_string());
        }",
        expect_red: "component::tests::structural_fingerprints_keep_their_boundaries",
        cargo_args: &[],
    },
    Mutation {
        defect: "a closing state's view is dropped from the corpus, which then \
                 calls itself complete (bug 3a — what the deleted second walk \
                 shipped)",
        file: "src/explore.rs",
        from: "if recorded.insert(after.clone()) {
                        report.views.push(after.clone());
                    }
                    report.terminal_states += 1;",
        to: "report.terminal_states += 1;",
        expect_red: "tests::the_corpus_holds_the_states_that_closed",
        cargo_args: &[],
    },
    Mutation {
        defect: "the verdict stops reading `exhausted`, so a capped run is \
                 Clean — bug 3c's weak assertion, back inside the crate",
        file: "src/explore.rs",
        from: "if !self.exhausted {",
        to: "if false {",
        expect_red: "tests::a_capped_search_is_a_sample_and_admits_it",
        cargo_args: &[],
    },
    Mutation {
        defect: "a walk that was supplied no property is Clean (P6)",
        file: "src/explore.rs",
        from: "if self.properties.is_empty() {",
        to: "if false {",
        expect_red: "tests::a_run_that_checked_nothing_is_not_a_clean_bill",
        cargo_args: &[],
    },
    Mutation {
        defect: "a SUPPLIED property that was never once in its domain no \
                 longer refuses the walk — the second blocking finding: \
                 `properties_checked` meant supplied, and nonzero was treated \
                 as evidence",
        file: "src/explore.rs",
        from: "if self.properties.iter().any(|p| p.applicable == 0) {",
        to: "if false {",
        expect_red: "tests::a_property_the_alphabet_never_reaches_is_not_a_clean_bill",
        cargo_args: &[],
    },
    Mutation {
        defect: "NotApplicable is counted as applicable, which collapses the \
                 three answers back into the two a `Result` could carry and \
                 makes every supplied property look like it judged something",
        file: "src/explore.rs",
        from: "PropertyOutcome::NotApplicable => {}",
        to: "PropertyOutcome::NotApplicable => coverage.applicable += 1,",
        expect_red: "tests::a_property_the_alphabet_never_reaches_is_not_a_clean_bill",
        cargo_args: &[],
    },
    Mutation {
        defect: "a walk that applied no key is Clean (P6, the empty alphabet)",
        file: "src/explore.rs",
        from: "if self.transitions == 0 {",
        to: "if false {",
        expect_red: "tests::a_walk_over_an_empty_alphabet_is_not_a_clean_bill",
        cargo_args: &[],
    },
    Mutation {
        defect: "the README's worked example stops holding — the shape it \
                 shipped in: a row with dial chrome and no cursor on it",
        file: "README.md",
        from: ".adjustable().selected())",
        to: ".adjustable())",
        expect_red: "TheReadmeIsCompiledAndRun",
        cargo_args: &["--doc"],
    },
    Mutation {
        defect: "a shipped property whose body cannot fail — P7's \
                 `Named::new(name, |_| Ok(()))`, back in the set in the shape \
                 the new outcome type gives it",
        file: "src/property.rs",
        from: "    /// **At most one row is selected, and a non-empty component selects one.**",
        to: "    #[must_use]\n    pub fn a_no_op() -> Named<impl Fn(&Observation<'_>) -> PropertyOutcome> {\n        Named::new(\"a no-op\", |_| PropertyOutcome::Held)\n    }\n\n    /// **At most one row is selected, and a non-empty component selects one.**",
        expect_red: "property::tests::every_shipped_property_rejects_something",
        cargo_args: &[],
    },
    Mutation {
        defect: "a named lookup returns only the FIRST match, hiding the \
                 second behind the very name collision R5 stopped silencing",
        file: "src/explore.rs",
        from: "            .filter(|v| v.property == property)
            .collect()",
        to: "            .find(|v| v.property == property)
            .into_iter()
            .collect()",
        expect_red: "tests::a_named_lookup_returns_every_violation_with_that_name",
        cargo_args: &[],
    },
    Mutation {
        defect: "property retirement keyed on the NAME STRING, so two claims \
                 sharing a name silence each other (R5)",
        file: "src/explore.rs",
        from: "if reported.contains(&index) {",
        to: "if reported.iter().any(|i| properties[*i].name() == property.name()) {",
        expect_red: "tests::two_properties_with_one_name_are_both_checked",
        cargo_args: &[],
    },
    Mutation {
        defect: "a DEFAULT feature drags a dependency into every consumer — \
                 one string moved, and `newtui = \"0.1\"` resolves 50-odd \
                 crates including a terminal backend",
        file: "Cargo.toml",
        from: "default = []",
        to: "default = [\"ratatui\"]",
        expect_red: "the_shipped_closure_is_empty",
        cargo_args: &[],
    },
    Mutation {
        defect: "a BUILD dependency, which runs with the building user's full \
                 authority before a line of this crate compiles",
        file: "Cargo.toml",
        from: "[dev-dependencies]",
        to: "[build-dependencies]\nserde_json = \"1\"\n\n[dev-dependencies]",
        expect_red: "the_shipped_closure_is_empty",
        cargo_args: &[],
    },
    Mutation {
        defect: "the replay comparison is GONE — a reconstruction that lands \
                 in a different state than discovery recorded is accepted, \
                 and the walk judges a machine it never explored",
        file: "src/explore.rs",
        from: "        if departed.is_none() && arrived != departure.expected {",
        to: "        if departed.is_none() && false {",
        expect_red: "tests::a_replay_that_lands_elsewhere_is_not_a_clean_bill",
        cargo_args: &[],
    },
    Mutation {
        defect: "the replay's FLOWS are discarded again — a component that \
                 closes partway through a replay is not noticed, and every \
                 remaining key is delivered to a closed component",
        file: "src/explore.rs",
        from: "            if matches!(component.handle(*replayed), Flow::Close(_)) {
                departed = Some(DivergenceReason::ClosedDuringReplay { at });
                break;
            }",
        to: "            let _ = at;
            component.handle(*replayed);",
        expect_red: "tests::a_replay_that_closes_early_is_caught_as_such",
        cargo_args: &[],
    },
    Mutation {
        defect: "a diverged departure is RECORDED and then judged anyway — \
                 the outgoing keys are applied to the wrong machine, and any \
                 violation is attributed to a path that does not reach it",
        file: "src/explore.rs",
        from: "                        break;
                    }
                };",
        to: "                        let mut carried = factory();
                        for replayed in &departure.path {
                            carried.handle(*replayed);
                        }
                        carried
                    }
                };",
        expect_red: "tests::a_diverged_departure_judges_nothing",
        cargo_args: &[],
    },
    Mutation {
        defect: "the settings panel turns Escape into an accepted close",
        file: "src/components/settings_panel.rs",
        from: "Key::Esc => return self.finish(false, false),",
        to: "Key::Esc => return self.finish(true, false),",
        expect_red: "bounded_settings_panel_is_exhaustively_clean",
        cargo_args: &[],
    },
    Mutation {
        defect: "an accepted intent is installed while the settings panel \
                 remains open, so the default view fingerprint hides state \
                 that can receive another key",
        file: "src/components/settings_panel.rs",
        from: "        Flow::Close(true)\n    }\n}\n\nimpl Component for SettingsPanel",
        to: "        Flow::Stay\n    }\n}\n\nimpl Component for SettingsPanel",
        expect_red: "every_open_state_has_no_intent_hidden_from_view",
        cargo_args: &[],
    },
    Mutation {
        defect: "the catalogue omits the settings panel while the public \
                 export remains",
        file: "docs/CATALOG.md",
        from: "<!-- component: settings_panel -->",
        to: "<!-- omitted component: settings_panel -->",
        expect_red: "catalog_lists_every_component_export",
        cargo_args: &[],
    },
    Mutation {
        defect: "the catalogue omits a widget while its public builder export \
                 remains",
        file: "docs/CATALOG.md",
        from: "<!-- widget: sparkline -->",
        to: "<!-- omitted widget: sparkline -->",
        expect_red: "catalog_lists_every_component_export",
        cargo_args: &[],
    },
    Mutation {
        defect: "a catalogue entry names a demo recording that does not exist",
        file: "docs/CATALOG.md",
        from: "<!-- demo: gauge = gauge -->",
        to: "<!-- demo: gauge = missing-gauge -->",
        expect_red: "catalog_lists_every_component_export",
        cargo_args: &[],
    },
    Mutation {
        defect: "the live catalog replaces a shipped widget identifier with an invented one",
        file: "examples/support/fixtures.rs",
        from: "id: \"sparkline\",",
        to: "id: \"omitted-sparkline\",",
        expect_red: "catalog_lists_every_component_export",
        cargo_args: &["--features", "ratatui", "--test", "catalog"],
    },
    Mutation {
        defect: "the recorder host draws the widget's correctly sized interior as blank space",
        file: "examples/demo.rs",
        from: "        frame.render_widget(Paragraph::new(lines).block(self.chart_block()), chart_area);",
        to: "        frame.render_widget(\n            Paragraph::new(vec![Line::raw(\" \".repeat(width))]).block(self.chart_block()),\n            chart_area,\n        );",
        expect_red: "every_recorded_demo_has_visible_content",
        cargo_args: &["--features", "ratatui", "--test", "demo_content"],
    },
    Mutation {
        defect: "a catalogue snippet calls an API that does not exist, while \
                 the prose inventory remains otherwise intact",
        file: "docs/CATALOG.md",
        from: ".explore(|| SettingsPanel::new(seed.clone()), &refs);",
        to: ".explore_missing(|| SettingsPanel::new(seed.clone()), &refs);",
        expect_red: "TheCatalogIsCompiledAndRun",
        cargo_args: &["--doc"],
    },
    Mutation {
        defect: "a Python catalogue example asserts the wrong setting value, \
                 while the prose remains otherwise intact",
        file: "docs/CATALOG.md",
        from: "assert panel.view().rows[0].value == \"steady\"",
        to: "assert panel.view().rows[0].value == \"auto\"",
        expect_red: "python_documentation_examples_run",
        cargo_args: &["-p", "newtui-py", "--test", "bridge"],
    },
    Mutation {
        defect: "a Python handle exception is discarded, allowing the report \
                 to describe the walk without saying its component failed",
        file: "newtui-py/src/explore.rs",
        from: "            Err(error) => {\n                self.fail(\"handle\", &error);\n                Flow::Close(false)\n            }",
        to: "            Err(_error) => Flow::Close(false),",
        expect_red: "python_callback_exceptions_are_reported",
        cargo_args: &["-p", "newtui-py", "--test", "bridge"],
    },
    Mutation {
        defect: "the Python face calls an incomplete Rust report violated, so \
                 a consumer cannot distinguish an invalid walk from a broken \
                 property",
        file: "newtui-py/src/explore.rs",
        from: "            CoreVerdict::Incomplete { reason, .. } => Self {\n                kind: \"incomplete\",",
        to: "            CoreVerdict::Incomplete { reason, .. } => Self {\n                kind: \"violated\",",
        expect_red: "python_report_preserves_three_valued_verdict",
        cargo_args: &["-p", "newtui-py", "--test", "bridge"],
    },
    Mutation {
        defect: "a property whose domain the alphabet never reached is \
                 labelled held in Python, erasing the evidence that makes a \
                 completeness claim meaningful",
        file: "newtui-py/src/explore.rs",
        from: "        let outcome = if coverage.applicable == 0 {\n            \"not_applicable\"",
        to: "        let outcome = if coverage.applicable == 0 {\n            \"held\"",
        expect_red: "python_report_preserves_three_valued_verdict",
        cargo_args: &["-p", "newtui-py", "--test", "bridge"],
    },
];

#[test]
fn every_guard_has_a_defect_it_provably_catches() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let arena = root.join("target/mutations");
    // One target directory for every mutant: the dependency builds are shared,
    // and it is not the outer `cargo test`'s, so the two never contend for a
    // build lock.
    let shared_target = arena.join(".target");

    let mut checked = 0;
    for mutation in MUTATIONS {
        let mutant = arena.join(mutation.expect_red.replace("::", "-"));
        let _ = std::fs::remove_dir_all(&mutant);
        copy_crate(&root, &mutant);

        let path = mutant.join(mutation.file);
        let original = std::fs::read_to_string(&path).expect("the file to mutate is readable");
        assert_eq!(
            original.matches(mutation.from).count(),
            1,
            "the mutation for `{}` does not apply to {} any more — it matched \
             {} times, not once. The code moved; move the needle with it, \
             because a mutant identical to the original goes green for free.",
            mutation.defect,
            mutation.file,
            original.matches(mutation.from).count(),
        );
        std::fs::write(&path, original.replacen(mutation.from, mutation.to, 1))
            .expect("the mutant is writable");

        // `--no-default-features` for every mutant: nothing in `src/` is
        // feature-gated, and it keeps the default-feature mutation from
        // compiling a whole terminal backend to run a test that shells out to
        // `cargo tree` anyway.
        let output = Command::new(env!("CARGO"))
            .args(["test", "--no-default-features"])
            .args(mutation.cargo_args)
            .arg(mutation.expect_red)
            .current_dir(&mutant)
            .env("CARGO_TARGET_DIR", &shared_target)
            .output()
            .expect("cargo test runs in the mutant");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        // A filter that matches no test runs zero tests and exits 0, so this
        // also catches a renamed guard.
        assert!(
            !output.status.success(),
            "`{}` is GREEN under this defect:\n  {}\nIt does not catch what it \
             claims to. Either the guard is decoration or the mutation is \
             wrong.\n\n{printed}",
            mutation.expect_red,
            mutation.defect,
        );
        // Non-zero is not enough: a compile error is also non-zero, and would
        // pass a red for a green in disguise. `expect_red` is matched inside
        // the harness's own result line rather than anywhere in the output, so
        // a mention in a panic message does not count — and a doctest, whose
        // printed name carries a line number, still matches.
        let by_the_named_guard = printed.lines().any(|line| {
            line.starts_with("test ")
                && line.contains(mutation.expect_red)
                && line.trim_end().ends_with("... FAILED")
        });
        assert!(
            by_the_named_guard,
            "the mutant for `{}` failed, but not by failing `{}` — so what went \
             red is not the guard:\n\n{printed}",
            mutation.defect, mutation.expect_red,
        );
        checked += 1;
        std::fs::remove_dir_all(&mutant).expect("the mutant is removable");
    }

    assert_eq!(checked, MUTATIONS.len(), "the loop did not reach every row");
}

/// **Every registered guard has a mutation, and every mutation names a
/// registered guard.** Both directions, both failing the build.
///
/// What this replaces was `assert!(checked >= 10)`, and a count is exactly the
/// shape this crate exists to refuse: a developer can add an eleventh guard
/// with no mutation behind it and stay green, which is the claim — *every
/// guard here has a defect it is known to catch* — passing unchanged with the
/// thing it claims absent. The identifiers have to MATCH, not be counted.
///
/// A guard declares itself with `// GUARD: <the filter cargo test takes>`
/// above its declaration, and this compares that set against the `expect_red`
/// of every row. A guard whose mutation was deleted fails here; a mutation
/// naming a guard that was renamed or removed fails here; and a marker whose
/// filter has drifted from the name below it fails here too, so a rename
/// cannot rot the registry quietly.
///
/// **What it does not close, plainly:** the marker is opt-in, so a new guard
/// whose author writes no marker is still invisible. That is the residue, and
/// it is smaller than the count's — a count closed neither direction. The
/// module comment states the discipline; this test enforces it for everything
/// that has ever been declared.
///
/// It cannot fail open. The scan feeds one side of an equality whose other
/// side is a non-empty table, so a scan that reads nothing fails with every
/// mutation unregistered rather than passing vacuously — and it asserts it read
/// a non-empty file anyway.
#[test]
fn every_registered_guard_is_pinned_by_a_mutation() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let registered = registered_guards(&root);
    let pinned: BTreeSet<&str> = MUTATIONS.iter().map(|m| m.expect_red).collect();

    let unpinned: Vec<&str> = registered
        .iter()
        .filter(|guard| !pinned.contains(guard.as_str()))
        .map(String::as_str)
        .collect();
    assert!(
        unpinned.is_empty(),
        "registered as guards, with no mutation that shows them failing: \
         {unpinned:?}. A guard nobody has seen fail is a claim about a defect \
         that is not present, which is the shape a broken guard satisfies for \
         free. Add the defect it catches to MUTATIONS."
    );

    let unregistered: Vec<&str> = pinned
        .iter()
        .filter(|guard| !registered.contains(**guard))
        .copied()
        .collect();
    assert!(
        unregistered.is_empty(),
        "named by a mutation and not registered in any source file: \
         {unregistered:?}. Either the guard was renamed or removed — in which \
         case the row is pinning nothing — or its `// GUARD:` marker is \
         missing."
    );
}

/// Every `.rs` file beneath `src/` and `tests/`, in a deterministic order.
///
/// **Recursive, and that is load-bearing.** This used to be one `read_dir` per
/// directory, which reads only the immediate children: a module in
/// `src/component/vi.rs` — the shape this crate is heading for as components
/// are extracted — was not scanned, and every guard in it was silently
/// unregistered. The scan would still pass, because an unregistered guard is
/// invisible in exactly the direction the registry cannot see. A discovery
/// walk that quietly covers less than it says is the class this file exists to
/// pin, in the file that pins it.
///
/// `target/` is excluded: a mutant copy of this crate lives there, and scanning
/// it would register every guard twice under a path that is not source.
///
/// Symlinks are not followed — a link pointing at an ancestor is the ordinary
/// way a recursive walk becomes an infinite one, and no source file in this
/// crate needs to be reached through one.
///
/// `tests/mutations.rs` is skipped: its `expect_red` strings are the other side
/// of the comparison, and a scan that read them would agree with itself.
fn rust_sources(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending: Vec<PathBuf> = [
        "src",
        "tests",
        "newtui-py/src",
        "newtui-py/tests",
        "newtui-catalog/src",
        "newtui-catalog/examples",
        "newtui-catalog/tests",
        "newtui-corpus/src",
        "newtui-corpus/tests",
        "newtui-markdown/src",
        "newtui-markdown/tests",
        "newtui-markdown/examples",
        "newtui-markdown/scrybe-ratatui/src",
        "examples/support",
    ]
    .iter()
    .map(|dir| root.join(dir))
    .filter(|dir| dir.is_dir())
    .collect();

    while let Some(dir) = pending.pop() {
        let entries = std::fs::read_dir(&dir)
            .unwrap_or_else(|err| panic!("{} is readable: {err}", dir.display()));
        for entry in entries {
            let path = entry.expect("a source entry").path();
            // `symlink_metadata` does NOT traverse the link, so a link to an
            // ancestor is seen as a link and skipped rather than descended.
            let kind = std::fs::symlink_metadata(&path)
                .unwrap_or_else(|err| panic!("{} is stat-able: {err}", path.display()))
                .file_type();
            if kind.is_symlink() {
                continue;
            }
            let name = path.file_name().and_then(std::ffi::OsStr::to_str);
            if kind.is_dir() {
                if name != Some("target") {
                    pending.push(path);
                }
            } else if path.extension().and_then(std::ffi::OsStr::to_str) == Some("rs")
                && name != Some("mutations.rs")
            {
                found.push(path);
            }
        }
    }

    // The walk order depends on the filesystem; the result must not.
    found.sort();
    found
}

/// Every `// GUARD:` marker in the crate's own sources.
///
/// The marker names the guard as `cargo test` takes it, and must sit directly
/// above the declaration it names — checked, so that renaming the test without
/// the marker fails here instead of silently deregistering the guard.
fn registered_guards(root: &Path) -> BTreeSet<String> {
    const MARKER: &str = "// GUARD: ";
    // Keyed by filter, valued by where it was registered, so that the same
    // guard claimed from two files is a named collision rather than a silent
    // set-insert that drops one of them.
    let mut registered: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut files = 0;

    for path in rust_sources(root) {
        let text = std::fs::read_to_string(&path).expect("a source file is readable");
        assert!(
            !text.trim().is_empty(),
            "{} is empty, so anything this scan concludes from it is vacuous",
            path.display()
        );
        files += 1;

        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let Some((_, rest)) = line.split_once(MARKER) else {
                continue;
            };
            let filter = rest
                .split_whitespace()
                .next()
                .expect("a guard marker names the test it registers");
            // The declaration it sits above, past any attributes.
            let declared = lines[at + 1..]
                .iter()
                .take(4)
                .find_map(|line| declared_item(line))
                .unwrap_or_else(|| {
                    panic!(
                        "the marker for `{filter}` in {} is not above a \
                         declaration",
                        path.display()
                    )
                });
            assert_eq!(
                filter.rsplit("::").next().expect("a non-empty filter"),
                declared,
                "the marker in {} registers `{filter}` but sits above \
                 `{declared}` — a rename must not deregister a guard quietly",
                path.display()
            );
            if let Some(first) = registered.insert(filter.to_string(), path.clone()) {
                panic!(
                    "`{filter}` is registered twice, in {} and in {} — one \
                     mutation cannot pin two guards, and a set-insert would \
                     have dropped one of them without a word",
                    first.display(),
                    path.display()
                );
            }
        }
    }

    assert!(files > 0, "no source file was scanned");
    assert!(
        !registered.is_empty(),
        "no guard is registered anywhere, so this scan means nothing"
    );
    registered.into_keys().collect()
}

/// A guard in a nested module is discovered.
///
/// The regression for a non-recursive `read_dir`. Under the old scan a
/// directory beneath `src/` failed the `.rs` extension test and was skipped
/// whole, so `src/component/vi.rs` — the shape this crate takes as soon as a
/// component is extracted into its own module — could carry any number of
/// `// GUARD:` markers and register none of them.
///
/// It is checked against a FIXTURE rather than this crate's own tree, because
/// a scan of a flat tree cannot tell the two implementations apart: with no
/// nested source file in the repository, the recursive and non-recursive walks
/// return the same set, and a test over the real tree would pass under the bug
/// it exists to catch.
#[test]
fn a_guard_in_a_nested_module_is_registered() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/guard-scan");
    let _ = std::fs::remove_dir_all(&fixture);
    std::fs::create_dir_all(fixture.join("src/component")).expect("the fixture is writable");
    std::fs::create_dir_all(fixture.join("tests")).expect("the fixture is writable");

    // A flat file with a marker, so the fixture is not vacuous in the other
    // direction: a walk that found NOTHING would trip the empty-scan assert
    // rather than the one this test is about.
    std::fs::write(
        fixture.join("src/lib.rs"),
        "// GUARD: tests::a_flat_guard\n#[test]\nfn a_flat_guard() {}\n",
    )
    .expect("the fixture is writable");
    std::fs::write(
        fixture.join("src/component/vi.rs"),
        "// GUARD: tests::a_nested_guard\n#[test]\nfn a_nested_guard() {}\n",
    )
    .expect("the fixture is writable");
    std::fs::write(fixture.join("tests/leaf.rs"), "// nothing to register\n")
        .expect("the fixture is writable");

    let registered = registered_guards(&fixture);

    assert!(
        registered.contains("tests::a_nested_guard"),
        "a `// GUARD:` marker in src/component/vi.rs was not registered — the \
         scan is not walking nested directories, so every guard in an \
         extracted component is invisible to the registry. Found: \
         {registered:?}"
    );
    assert!(
        registered.contains("tests::a_flat_guard"),
        "the flat marker was not registered either, so this fixture proves \
         nothing about nesting: {registered:?}"
    );

    std::fs::remove_dir_all(&fixture).expect("the fixture is removable");
}

/// The name declared by a `fn` or `struct` line, if it is one.
fn declared_item(line: &str) -> Option<&str> {
    let line = line.trim();
    let line = line
        .strip_prefix("pub(crate) ")
        .or_else(|| line.strip_prefix("pub "))
        .unwrap_or(line);
    let rest = line
        .strip_prefix("fn ")
        .or_else(|| line.strip_prefix("struct "))?;
    Some(
        rest.split(|c: char| !c.is_alphanumeric() && c != '_')
            .next()
            .unwrap_or(rest),
    )
}

/// Copy the crate into `dest` — sources, manifest and lockfile, and nothing
/// else. Explicitly not `target/` (recursive, enormous) and not this file (a
/// mutant that ran its own mutation runner would nest without end).
fn copy_crate(root: &Path, dest: &Path) {
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "README.md",
        "docs/CATALOG.md",
        "demos/layouts/dialog.yaml",
        "demos/layouts/session.json",
        "demos/layouts/session.yaml",
        "demos/layouts/session-scroll.yaml",
        // #70. The catalog compares all authoring forms and both views at compile time.
        "demos/runbooks/session.md",
        "demos/runbooks/session-sections.md",
        "demos/runbooks/session-diagram.md",
        "demos/runbooks/deployment.md",
        "demos/runbooks/deployment-sections.md",
        "demos/runbooks/deployment-diagram.md",
        "demos/runbooks/views.md",
        "demos/layouts/deployment.json",
        "demos/layouts/deployment.yaml",
        "examples/demo.rs",
        "examples/python/README.md",
        "newtui-py/Cargo.toml",
        "newtui-catalog/Cargo.toml",
        "newtui-corpus/Cargo.toml",
        "newtui-markdown/Cargo.toml",
        "newtui-markdown/scrybe-ratatui/Cargo.toml",
        "newtui-corpus/README.md",
        "newtui-corpus/fixtures/dial.json",
        "newtui-corpus/fixtures/dial.cbor",
        // The Mermaid member runs its own mutations; the arena only needs a
        // loadable workspace member, so copy it without scanning its guards.
        "newtui-mermaid/Cargo.toml",
        "newtui-mermaid/src/lib.rs",
        "newtui-mermaid/src/projection.rs",
    ] {
        let parent = dest
            .join(file)
            .parent()
            .expect("every copied file has a parent")
            .to_path_buf();
        std::fs::create_dir_all(parent).expect("the mutant arena is writable");
        std::fs::copy(root.join(file), dest.join(file)).expect("crate file is copyable");
    }
    for source in rust_sources(root) {
        let relative = source
            .strip_prefix(root)
            .expect("a discovered source belongs to this crate");
        let target = dest.join(relative);
        std::fs::create_dir_all(target.parent().expect("a source has a parent"))
            .expect("the mutant arena is writable");
        std::fs::copy(source, target).expect("a source file is copyable");
    }
}
