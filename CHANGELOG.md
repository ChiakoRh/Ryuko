# Changelog

All notable changes to Ryuko. The format follows Keep a Changelog; versions use
semantic versioning.

## 0.7.0 - 2026-12-25

CUI moved to 1.6.0 since the 0.6.0 vendor, and every new public function is
wrapped. Parity is now 564 of 564 in `cui.h`.

### Added

- `Ui::add_system_font_fallback`: load the system's CJK font as a fallback of
  the text roles; `AppDesc::load_system_cjk`,
  `Context::headless_with_system_cjk` and `cui_ctx_desc.load_system_cjk`.
- Window state: `App::fullscreen`, `AppDesc::fullscreen`, `App::wake`,
  `App::set_sw_threads` and `App::native_display`.
- `Strings::day_first`: day before month in the date strings.
- `TabsOpts::badges` and `TabsOpts::size`.
- `GraphEdgeStyle` (`Solid`, `Dashed`, `Dotted`) and the new `GraphEdge`
  fields `weight`, `label`, `style` and `tone`.
- `FlameResult::has_hover_time` / `hover_time`, `TraceResult::hovered_track`,
  `has_hover_time` / `hover_time`, and `TraceOpts::gutter_width`.

### Changed

- Vendored CUI is release `v1.6.0` at upstream `29d34e4` plus local `0de6b8c`,
  the OpenMono sixth font role cherry-picked from `d37fc91` (itself from
  `4968a0a`). Includes CUI 1.6.0's macOS fullscreen fixes.
- `cui_input_text` strips ASCII control characters; regex and the software
  renderer gained upstream fixes.

## 0.6.0 - 2026-12-14

CUI moved 28 upstream commits since the last vendor, and every new public
function is wrapped. Parity is now 563 of 563 in `cui.h`.

### Added

- `Ui::image_load_memory`: a PNG or JPEG straight from a byte slice, for images
  that arrive over the network.
- `FlameOpts::clock_epoch` and `FlameOpts::utc`, and the same on `TraceOpts`:
  the ruler reads wall-clock time ("14:00", "Sat, Nov 15") instead of
  durations.
- `App::set_live_frame` and `App::clear_live_frame`: the frame CUI runs while
  the system holds the loop during a window resize, so content follows the new
  size. Panics are stashed and re-raised by the next `App::frame`.
- `App::set_intercept_close` and `App::close_requested`: ask before closing a
  window with unsaved work, then quit deliberately.

### Changed

- Vendored CUI is upstream `084e6f3` plus local `4968a0a`, the OpenMono sixth
  font role cherry-picked from `a86276d`.
- The software renderer inside CUI gained a work-stealing thread pool and
  faster primitives; table group rows now consume the fold keys instead of
  querying focus, so `Table::group_row` takes Left, Right, Enter and Space.
- Bindings regenerated from the new headers.

## 0.5.0 - 2026-12-08

CUI moved 61 upstream commits since the last vendor, and every new public
function is wrapped. Parity is now 562 of 562 in `cui.h`.

### Added

- Click-on-press: `Ui::set_click_on_press`, `Ui::click_on_press` and
  `Ui::click_on_press_scope`, so actions can fire on press while drag
  controls still wait for release.
- `Table::group_row` and `TableGroupRowOpts`: foldable group header rows whose
  child rows appear only while the group is open.
- Window backdrop: the `Backdrop` enum (`None`, `Translucent`, `Blur`,
  `BlurAlways`, `Window`, `Sidebar`, `Popover`), `AppDesc::backdrop` and
  `backdrop_opacity`, plus `App::set_backdrop`, `backdrop`,
  `set_backdrop_opacity`, `backdrop_opacity`, `set_custom_title_bar`,
  `custom_title_bar` and `App::run_with_backdrop`.

### Changed

- The vendored CUI is now upstream `5f1f2f0` plus one local commit, `51c205b`
  (the OpenMono sixth font role, cherry-picked from `a86276d`). `a86276d` was
  never on upstream `origin/master`; the previous vendor was that local commit.
- `ryuko-sys` compiles `cui_win32_composition.c` on Windows and links `d3d11`
  and `dxgi`, matching CUI's DirectComposition window path.
- Bindings regenerated from the new header.

### Verification

- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`, including 18 parity tests
- `python tools/coverage.py --missing`: 562 of 562, 0 never called
- `python tools/check_site.py`: 140 components, 12 guides, shots and images agree
- 140 of 140 demos paint in the WebAssembly smoke test

## 0.4.0 - 2026-12-05

The parity release: every public function in `cui.h` now has a safe Rust
counterpart, and the site renders every catalog demo live.

### Added

- Full `cui.h` parity, 557 of 557 functions. No public CUI function is left
  without a safe wrapper.
- `board` and `board_menu`: a panning, zooming canvas of free-standing items
  and links, with item rectangles updated in place and events for deletion,
  link creation, activation and edited labels. Options: `BoardOpts`,
  `BoardItemOpts`, `BoardLinkOpts`, `BoardPath`, `BoardDash`, `BoardCap`.
- `title_bar` and `title_bar_hit_test`, plus `TitleBarOpts` and `TitleBarHit`,
  for windows that draw their own caption and window buttons.
- `Ui::theme() -> Theme`: read and change the 35 semantic colors, tone colors,
  radii, control heights, text and heading sizes, motion and font scale.
- Host hooks: `Renderer` with `TextureFormat`, `Platform` with clipboard,
  cursor, IME placement and window-frame services, and `Context::set_renderer`,
  `set_platform` and `set_input_hook` for apps that own the window loop.
- Focus and frame helpers: `focus`, `focus_id`, `clear_focus`, `frame_strdup`,
  `frame_alloc`, and `state_box` with a free hook.
- `json_selected`, `command_palette_query`, `QueryType::op_name` / `ops`,
  `regex_search` with `RegexMatch`, `RegexGroup` and `RegexError`,
  `Table::reveal_row` and `Row::text_fmt`.
- Formatted output wrappers: `Ui::text_fmt`, `Terminal::printf`,
  `Log::append`, `Log::append_fmt` and `Log::append_at`.

### Changed

- `tools/coverage.py` also reads the C shim, so a variadic bridge cannot hide a
  missing CUI call. It now reports 557 of 557 reached.
- `CanvasOpts` uses `cui_canvas` directly when both options are off and
  `cui_canvas_ex` otherwise.
- The site catalog stores the workspace version from `Cargo.toml` instead of a
  hardcoded string, so a release cannot leave the page behind.

### Site and docs

- `board` and `title-bar` join the catalog, bringing it to 140 demos, each with
  light and dark screenshots and a live WebAssembly scene.
- `docs/reference.md` covers the new APIs; the migration guide no longer lists
  functions as unwrapped.
- CUI upstream was checked at `0b8113f`: its `cui.h` declares no functions
  beyond the pinned snapshot, so parity needs no new wrapper. Internal-only CUI
  changes are a separate, deliberate re-vendor.

### Verification

- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`, including 15 headless parity tests
- `python tools/coverage.py --missing`: 557 of 557, 0 never called
- `python tools/check_site.py`: 140 components, 12 guides, shots and images agree
- 140 of 140 demos paint in the WebAssembly smoke test

## 0.3.0 - 2026-12-04

### Added

- The file layer: `path_bar` and `path_bar_menu`, `file_browser`, `file_picker`,
  `dropzone`, `avatar_upload`, the free `fs_list`, `path_has_extension`, and the
  emoji set (`emoji`, `emoji_supported`, `emoji_picker`, the two font loaders).
- The creative layer: the instruments (`knob`, `fader`, `level_meter`,
  `readout`, `dot_display`, `radial_gauge`), curves and gradients, the signature
  pad, and the canvas chrome (event track, format bar, canvas controls, selection
  ring and bar).
- The reporting plots: `waffle`, `split_bar`, `candlestick`, `dot_chart`,
  `time_histogram` and `uptime`.
- The chat and agent views: messages, the composer, reasoning, tool calls, the
  plan, the context meter, the model picker and prompt suggestions.
- `Canvas::text_font` draws text in any font role.
- `FontRole::MonoOpen`, the sixth embedded role.

### Tools and tests

- `tools/build_fonts.py`, `tools/gen_emoji.py`, `tools/gen_bidi.py`,
  `tools/gen_joining.py`, `tools/check_shape_size.py` and `tools/check_site.py`.
- `golden`, `fuzz`, `soak`, `bench` and `rtl` test suites.
- Six whole apps in `examples`: `dashboard`, `todo`, `notes`, `settings`,
  `mail` and `finance`.

### Changed

- CUI is vendored at `a86276d`, which embeds OpenMono as a sixth font.
- The docs grew a guide per family: forms, layout, data, charts, dev tools,
  chat, creative, files, theming, integration and migration.

## 0.2.0 - 2026-12-03

### Added

- Chat, agent, creative and instrument widgets, and the calendar views.
- Gallery demos for every component, each rendered light and dark for the site.

## 0.1.0 - 2026-12-02

### Added

- `ryuko` and `ryuko-sys`: a safe Rust API over CUI 1.5.0.
- The frame model: `App` for a window, `Context` for headless tests.
- The first 300 components: forms, navigation, data, dev tools and charts, each
  with an option struct mirroring its C `*_opts`.
