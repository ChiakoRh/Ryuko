use std::cell::RefCell;
use std::rc::Rc;

use ryuko::{
    Align, BoxOpts, ButtonOpts, CanvasOpts, CheckOpts, Context, Date, EditDocument, GridColumn,
    GridOpts, GridState, InputEvent, InputEventKind, InputOpts, MonthCalendarOpts, MonthEvent,
    MouseButton, Platform, Rect, RichEditorOpts, Role, ScrollPhase, SemanticState, Size,
    TextBuffer, ThemeMode, Tone, WindowFrame,
};

fn frame(ctx: &mut Context, f: impl FnOnce(&mut ryuko::Ui)) {
    ctx.frame(1.0 / 60.0, f);
}

#[test]
fn new_input_methods_reach_hooks_and_the_focused_field() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = events.clone();
    let mut ctx = Context::headless(500, 320);
    ctx.set_reduced_motion(true);
    ctx.set_input_hook(Some(
        move |_route: &ryuko::InputRoute, event: &InputEvent| {
            seen.borrow_mut()
                .push((event.kind, event.phase, event.scale));
            false
        },
    ));

    let mut text = TextBuffer::new("hello");
    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            ui.focus("name");
            ui.input(
                "name",
                &mut text,
                InputOpts::new()
                    .label("Name")
                    .badge("new")
                    .badge_tone(Tone::Info),
            );
        });
    }

    ctx.input_scroll_phase(ScrollPhase::Fingers);
    ctx.input_scroll(0.0, 2.0);
    ctx.input_scroll_phase(ScrollPhase::Momentum);
    ctx.input_pinch(1.25);
    ctx.input_selection(1, 3);
    frame(&mut ctx, |ui| {
        ui.focus("name");
        ui.input("name", &mut text, InputOpts::new());
    });

    ctx.input_replace(1, 2, "A");
    frame(&mut ctx, |ui| {
        ui.focus("name");
        ui.input("name", &mut text, InputOpts::new());
    });
    assert_eq!(text.as_str(), "hAlo", "input_replace did not apply");

    ctx.input_replace_sel(0, 0, ">", 1, 1);
    frame(&mut ctx, |ui| {
        ui.focus("name");
        ui.input("name", &mut text, InputOpts::new());
    });
    assert_eq!(text.as_str(), ">hAlo", "input_replace_sel did not apply");

    let seen = events.borrow();
    assert!(seen.iter().any(|e| e.0 == InputEventKind::ScrollPhase));
    assert!(seen.iter().any(|e| e.0 == InputEventKind::Pinch));

    let routed = Rc::new(RefCell::new(Vec::new()));
    let routed_seen = routed.clone();
    let mut ctx = Context::headless(200, 120);
    frame(&mut ctx, |ui| {
        ui.dispatch_input(InputEvent::scroll_phase(ScrollPhase::Cancelled), |_, e| {
            routed_seen.borrow_mut().push((e.kind, e.phase, e.scale));
            false
        });
        ui.dispatch_input(InputEvent::pinch(0.9), |_, e| {
            routed_seen.borrow_mut().push((e.kind, e.phase, e.scale));
            false
        });
    });
    let routed = routed.borrow();
    assert!(routed
        .iter()
        .any(|e| e.0 == InputEventKind::ScrollPhase && e.1 == ScrollPhase::Cancelled));
    assert!(routed
        .iter()
        .any(|e| e.0 == InputEventKind::Pinch && (e.2 - 0.9).abs() < f32::EPSILON));
}

#[test]
fn semantics_lists_built_components() {
    let mut ctx = Context::headless(400, 240);
    ctx.set_reduced_motion(true);
    let mut checked = false;
    let mut text = TextBuffer::new("field text");
    ctx.semantics_enable(true);

    for _ in 0..3 {
        frame(&mut ctx, |ui| {
            ui.row(BoxOpts::new().gap(8.0).align(Align::Baseline), |ui| {
                ui.button(
                    "Save",
                    ButtonOpts::new().variant(ryuko::ButtonVariant::Primary),
                );
                ui.checkbox("Enabled", &mut checked, CheckOpts::new());
                ui.input("notes", &mut text, InputOpts::new().label("Notes"));
            });
        });
    }

    let nodes = ctx.semantics();
    assert!(!nodes.is_empty(), "no semantics nodes were reported");
    assert_eq!(nodes.len() as i32, ctx.semantics_count());
    assert!(nodes
        .iter()
        .any(|node| node.role == Role::Button && node.name.as_deref() == Some("Save")));
    let checkbox = nodes
        .iter()
        .find(|node| node.role == Role::Checkbox)
        .expect("no checkbox node");
    assert!(checkbox.state.contains(SemanticState::CHECKED) || !checked);
    let field = nodes
        .iter()
        .find(|node| node.role == Role::TextField)
        .expect("no text field node");
    assert_eq!(field.value.as_deref(), Some("field text"));
    assert!(field.bounds.w > 0.0 && field.bounds.h > 0.0);
    assert!(ctx.semantics_at(-1).is_none());
    assert!(ctx.semantics_at(nodes.len() as i32).is_none());
    ctx.semantics_enable(false);
}

#[test]
fn rich_editor_and_platform_edit_document() {
    let docs = Rc::new(RefCell::new(Vec::<Option<EditDocument>>::new()));
    let got = docs.clone();
    let mut ctx = Context::headless(640, 520);
    ctx.set_reduced_motion(true);
    ctx.set_platform(
        Platform::new()
            .window_frame(|| {
                Some(WindowFrame {
                    maximized: false,
                    resizable: true,
                    system_buttons: true,
                    system_buttons_rect: Rect {
                        x: 8.0,
                        y: 8.0,
                        w: 52.0,
                        h: 12.0,
                    },
                })
            })
            .edit_document(move |doc| got.borrow_mut().push(doc)),
    );

    let mut html = TextBuffer::with_capacity("<p>Hello <strong>world</strong></p>", 4096);
    let mut result = None;
    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            result = Some(
                ui.rich_editor(
                    "doc",
                    &mut html,
                    RichEditorOpts::new()
                        .height(200.0)
                        .placeholder("Write here")
                        .no_source_toggle(true),
                ),
            );
        });
    }
    let result = result.expect("rich editor did not return a result");
    assert_eq!(result.block_count, 1);
    assert_eq!(result.word_count, 2);
    assert!(result.html_length > 0);
    assert!(!html.as_str().is_empty());

    let mut text = TextBuffer::new("abc");
    let mut rect = Rect::default();
    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            ui.input("ime", &mut text, InputOpts::new());
            rect = ui.last_rect();
        });
    }
    let (x, y) = rect.center();
    ctx.mouse_move(x, y);
    ctx.mouse_button(MouseButton::Left, true);
    frame(&mut ctx, |ui| {
        ui.input("ime", &mut text, InputOpts::new());
    });
    ctx.mouse_button(MouseButton::Left, false);
    frame(&mut ctx, |ui| {
        ui.input("ime", &mut text, InputOpts::new());
    });
    let docs = docs.borrow();
    assert!(
        docs.iter()
            .flatten()
            .any(|doc| doc.text == "abc" && !doc.password),
        "no edit document was published: {docs:?}"
    );
}

#[test]
fn baseline_clearable_movable_spacing_and_pinch() {
    let mut ctx = Context::headless(640, 480);
    ctx.set_reduced_motion(true);
    ctx.set_theme(ThemeMode::Dark);
    frame(&mut ctx, |ui| {
        ui.theme().set_spacing(1.5);
        assert_eq!(ui.theme().spacing(), 1.5);
    });

    let mut state = GridState::new(2);
    state.sort.clearable = true;
    let columns = [GridColumn::new("Name").sortable(true)];
    let rows = ["a", "b"];
    let mut month = Date::new(2026, 12, 1);
    let events = [MonthEvent {
        title: "Ship".to_string(),
        start: Date::new(2026, 12, 3),
        end: Date::new(2026, 12, 3),
        time: 0.0,
        all_day: true,
        tone: Tone::Success,
    }];
    let mut selected = Date::new(2026, 12, 3);

    for _ in 0..2 {
        frame(&mut ctx, |ui| {
            ui.row(BoxOpts::new().align(Align::Baseline).gap(6.0), |ui| {
                ui.button("Small", ButtonOpts::new().size(ryuko::ControlSize::Sm));
                ui.button("Large", ButtonOpts::new().size(ryuko::ControlSize::Lg));
            });
            ui.data_grid(
                "grid",
                &columns,
                rows.len() as i32,
                &mut state,
                GridOpts::new().height(Size::Px(120.0)),
                |ui, row, _| {
                    ui.grid_cell_text(rows[row as usize]);
                },
            );
            let out = ui.month_calendar(
                "month",
                &mut month,
                &events,
                Some(&mut selected),
                MonthCalendarOpts::new()
                    .cell_height(72.0)
                    .movable(true)
                    .today(Date::new(2026, 12, 3)),
            );
            assert_eq!(out.moved, None);
            assert_eq!(out.moved_days, 0);

            ui.canvas(
                "zoom",
                Size::Px(200.0),
                Size::Px(160.0),
                CanvasOpts::new(),
                |canvas| {
                    let rect = canvas.rect();
                    canvas.pinch_region("zoom-area", rect);
                    let _ = canvas.pinch_take("zoom-area");
                },
            );
            let id = ui.make_id("zoom");
            ui.pinch_region(
                id,
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 200.0,
                    h: 160.0,
                },
            );
            let _ = ui.pinch_take(id);
        });
    }
    assert!(state.sort.clearable);
}
