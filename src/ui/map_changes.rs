use super::super::*;
use crate::resource::pawn_map::{
    MapChange, MapChangeKind, PawnObjectMode, current_map_changes, generate_pawn_map,
};

const ROW_HEIGHT: f32 = 52.0;
const FILTERS: [Option<MapChangeKind>; 3] = [
    None,
    Some(MapChangeKind::Added),
    Some(MapChangeKind::Removed),
];
const FORMATS: [PawnObjectMode; 2] = [PawnObjectMode::Native, PawnObjectMode::Streamer];
const FORMAT_LABELS: [&str; 2] = ["CreateObject", "CreateDynamicObject"];
const ACTION_LABELS: [&str; 3] = ["Copy Pawn", "Export Pawn", "Close"];
const BUTTON_HEIGHT: f32 = 36.0;
const BUTTON_GAP: f32 = 8.0;

pub(crate) struct MapChangesDialog {
    rows: Vec<MapChange>,
    visible_rows: Vec<usize>,
    filter: Option<MapChangeKind>,
    mode: PawnObjectMode,
    added: usize,
    exportable: usize,
    scroll: f32,
    scroll_drag: Option<ScrollbarDrag>,
    export_rx: Option<mpsc::Receiver<Result<Option<PathBuf>, String>>>,
    status: String,
}

impl MapChangesDialog {
    fn filter_labels(&self) -> [String; 3] {
        let all = self.rows.len();
        let added = self.added;
        let removed = all - added;
        [
            ui_format!("All ({all})", "Все ({all})"),
            ui_format!("Added ({added})", "Добавлено ({added})"),
            ui_format!("Removed ({removed})", "Удалено ({removed})"),
        ]
    }

    fn apply_filter(&mut self, filter: Option<MapChangeKind>) {
        self.filter = filter;
        self.visible_rows = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(idx, row)| filter.is_none_or(|kind| row.kind == kind).then_some(idx))
            .collect();
        self.scroll = 0.0;
        self.scroll_drag = None;
    }

    fn scrollbar(&self, list: Rect) -> Option<ScrollbarMetrics> {
        scrollbar_metrics(
            Rect::new(list.x + list.w - 8.0, list.y, 8.0, list.h),
            list.h,
            self.visible_rows.len() as f32 * ROW_HEIGHT,
            28.0,
            self.scroll,
        )
    }

    fn max_scroll(&self, list: Rect) -> f32 {
        (self.visible_rows.len() as f32 * ROW_HEIGHT - list.h).max(0.0)
    }
}

struct Layout {
    window: Rect,
    list: Rect,
    filters: [Rect; 3],
    formats: [Rect; 2],
    copy: Rect,
    export: Rect,
    close: Rect,
}

fn option_buttons<const N: usize>(
    left: f32,
    right: f32,
    mut top: f32,
    widths: [f32; N],
) -> ([Rect; N], f32) {
    let mut x = left;
    let rects = widths.map(|width| {
        let width = width.min(right - left);
        if x > left && x + width > right {
            x = left;
            top += BUTTON_HEIGHT + BUTTON_GAP;
        }
        let rect = Rect::new(x, top, width, BUTTON_HEIGHT);
        x += width + BUTTON_GAP;
        rect
    });
    (rects, top + BUTTON_HEIGHT)
}

fn action_buttons(left: f32, right: f32, footer: f32, widths: [f32; 3]) -> [Rect; 3] {
    let [copy_w, export_w, close_w] = widths;
    let close = Rect::new(right - close_w, footer, close_w, BUTTON_HEIGHT);
    let export = Rect::new(
        close.x - BUTTON_GAP - export_w,
        footer,
        export_w,
        BUTTON_HEIGHT,
    );
    let copy_x = export.x - BUTTON_GAP - copy_w;
    let copy = if copy_x >= left {
        Rect::new(copy_x, footer, copy_w, BUTTON_HEIGHT)
    } else {
        Rect::new(
            right - copy_w,
            footer - BUTTON_HEIGHT - BUTTON_GAP,
            copy_w,
            BUTTON_HEIGHT,
        )
    };
    [copy, export, close]
}

fn layout(dialog: &MapChangesDialog) -> Layout {
    let w = (screen_width() - 32.0)
        .clamp(360.0, 980.0)
        .min(screen_width() - 8.0);
    let h = (screen_height() - 32.0)
        .clamp(414.0, 686.0)
        .min(screen_height() - 8.0);
    let window = Rect::new(
        (screen_width() - w) * 0.5,
        (screen_height() - h) * 0.5,
        w,
        h,
    );
    let left = window.x + 20.0;
    let right = window.x + w - 20.0;
    let (filters, filters_end) = option_buttons(
        left,
        right,
        window.y + 54.0,
        dialog
            .filter_labels()
            .map(|label| text_button_width(&label).max(100.0)),
    );
    let (formats, formats_end) = option_buttons(
        left,
        right,
        filters_end + BUTTON_GAP,
        FORMAT_LABELS.map(|label| text_button_width(label)),
    );
    let footer = window.y + h - BUTTON_HEIGHT - 16.0;
    let [copy, export, close] = action_buttons(
        left,
        right,
        footer,
        ACTION_LABELS.map(|label| text_button_width(tr(label)).max(80.0)),
    );
    let list_top = formats_end + 14.0;
    Layout {
        window,
        list: Rect::new(
            left,
            list_top,
            right - left,
            (copy.y - 36.0 - list_top).max(1.0),
        ),
        filters,
        formats,
        copy,
        export,
        close,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_pawn_buttons_keep_their_width_when_the_footer_wraps() {
        let font = fontdue::Font::from_bytes(
            include_bytes!("../../assets/fonts/NotoSans-Regular.ttf") as &[u8],
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let widths = ACTION_LABELS.map(|key| {
            let label_width: f32 = UiLanguage::Russian
                .text(key)
                .chars()
                .map(|ch| font.metrics(ch, 48.0).advance_width / 3.0)
                .sum();
            (label_width + 24.0).ceil().max(80.0)
        });
        let [copy, export, close] = action_buttons(20.0, 340.0, 400.0, widths);
        assert!(copy.y < export.y);
        assert_eq!(export.y, close.y);
        for (rect, width) in [copy, export, close].into_iter().zip(widths) {
            assert_eq!(rect.w, width);
            assert!(rect.x >= 20.0 && rect.x + rect.w <= 340.0);
        }
        let [copy, export, close] = action_buttons(20.0, 960.0, 400.0, widths);
        assert_eq!(copy.y, close.y);
        assert!(copy.x + copy.w < export.x && export.x + export.w < close.x);
    }
}

pub(crate) fn open_map_changes_dialog(app: &mut AppState) {
    let rows = current_map_changes(app);
    let added = rows
        .iter()
        .filter(|row| row.kind == MapChangeKind::Added)
        .count();
    let exportable = rows.iter().filter(|row| row.is_exportable()).count();
    let visible_rows = (0..rows.len()).collect();
    app.map_changes_dialog = Some(MapChangesDialog {
        rows,
        visible_rows,
        filter: None,
        mode: PawnObjectMode::Streamer,
        added,
        exportable,
        scroll: 0.0,
        scroll_drag: None,
        export_rx: None,
        status: String::new(),
    });
}

fn start_export(dialog: &mut MapChangesDialog, root: PathBuf) {
    let code = generate_pawn_map(&dialog.rows, dialog.mode);
    let (tx, rx) = mpsc::channel();
    dialog.export_rx = Some(rx);
    dialog.status = tr("Choose where to save the Pawn script.").into();
    thread::spawn(move || {
        let result = choose_pawn_export_path(&root.join("eagle_map.pwn")).and_then(|path| {
            if let Some(path) = &path {
                fs::write(path, code).map_err(|error| format!("{}: {error}", path.display()))?;
            }
            Ok(path)
        });
        let _ = tx.send(result);
    });
}

pub(crate) fn update_map_changes_dialog(app: &mut AppState, mouse: Vec2) -> bool {
    let Some(dialog) = app.map_changes_dialog.as_mut() else {
        return false;
    };
    if let Some(rx) = &dialog.export_rx {
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return true,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(tr("The file picker closed unexpectedly.").into())
            }
        };
        dialog.export_rx = None;
        dialog.status = match result {
            Ok(Some(path)) => ui_format!(
                "Saved Pawn script to {}",
                "Код Pawn сохранён в {}",
                path.display()
            ),
            Ok(None) => tr("Export cancelled.").into(),
            Err(error) => ui_format!(
                "Pawn export failed: {error}",
                "Ошибка экспорта Pawn: {error}"
            ),
        };
        app.status_message = dialog.status.clone();
        return true;
    }

    let layout = layout(dialog);
    let click = is_mouse_button_pressed(MouseButton::Left);
    if is_key_pressed(KeyCode::Escape) || (click && layout.close.contains(mouse)) {
        app.map_changes_dialog = None;
        return true;
    }
    for (rect, filter) in layout.filters.into_iter().zip(FILTERS) {
        if click && rect.contains(mouse) {
            dialog.apply_filter(filter);
            return true;
        }
    }
    for (rect, mode) in layout.formats.into_iter().zip(FORMATS) {
        if click && rect.contains(mouse) {
            dialog.mode = mode;
            dialog.status.clear();
            return true;
        }
    }
    if dialog.exportable != 0 && click && layout.export.contains(mouse) {
        let root = if app.options.launch_mode == LaunchMode::Project {
            app.root.clone()
        } else {
            env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        start_export(dialog, root);
        return true;
    }
    if dialog.exportable != 0
        && ((click && layout.copy.contains(mouse)) || (ctrl_down() && is_key_pressed(KeyCode::C)))
    {
        dialog.status = match set_system_clipboard(&generate_pawn_map(&dialog.rows, dialog.mode)) {
            Ok(()) => tr("Pawn script copied to the clipboard.").into(),
            Err(error) => ui_format!(
                "Could not copy Pawn script: {error}",
                "Не удалось скопировать код Pawn: {error}"
            ),
        };
        app.status_message = dialog.status.clone();
        return true;
    }

    let max = dialog.max_scroll(layout.list);
    if layout.list.contains(mouse) {
        dialog.scroll -= safe_mouse_wheel().1 * ROW_HEIGHT;
    }
    if is_key_pressed(KeyCode::PageUp) {
        dialog.scroll -= layout.list.h;
    }
    if is_key_pressed(KeyCode::PageDown) {
        dialog.scroll += layout.list.h;
    }
    dialog.scroll = dialog.scroll.clamp(0.0, max);

    if let Some(metrics) = dialog.scrollbar(layout.list) {
        if !is_mouse_button_down(MouseButton::Left) {
            dialog.scroll_drag = None;
        }
        if click && scrollbar_hit_area(metrics.track).contains(mouse) {
            dialog.scroll_drag = scrollbar_begin_drag(metrics, mouse);
            if dialog.scroll_drag.is_none() {
                dialog.scroll = scrollbar_scroll_from_pointer(
                    metrics.track,
                    metrics.thumb.h,
                    metrics.max_scroll,
                    mouse,
                );
            }
            return true;
        }
        if let Some(drag) = dialog.scroll_drag {
            dialog.scroll = scrollbar_scroll_for_drag(metrics, drag, mouse);
            return true;
        }
    }

    if click && layout.list.contains(mouse) {
        let slot = ((mouse.y - layout.list.y + dialog.scroll) / ROW_HEIGHT).floor() as usize;
        if let Some(index) = dialog
            .visible_rows
            .get(slot)
            .and_then(|row| dialog.rows[*row].placement)
        {
            app.map_changes_dialog = None;
            let tab = if app.options.launch_mode == LaunchMode::Editor {
                AppTab::Scene
            } else {
                AppTab::Preview
            };
            switch_app_tab(app, tab);
            snap_to(app, index);
        }
    }
    true
}

fn draw_rows(app: &AppState, dialog: &MapChangesDialog, list: Rect) {
    if dialog.visible_rows.is_empty() {
        let text = if dialog.rows.is_empty() {
            "No map changes yet."
        } else {
            "No changes match this filter."
        };
        ui_text(
            &app.ui_font,
            tr(text),
            list.x + 10.0,
            list.y + 30.0,
            ui_muted(),
        );
        return;
    }
    let mouse: Vec2 = mouse_position().into();
    let scroll = dialog.scroll.min(dialog.max_scroll(list));
    let start = (scroll / ROW_HEIGHT) as usize;
    let visible = (list.h / ROW_HEIGHT).ceil() as usize + 1;
    let text_left = list.x + 38.0;
    let row_w = list.w - 15.0;
    let coord_w = (row_w * 0.34).min(234.0);
    begin_ui_clip(list);
    for (slot, &index) in dialog
        .visible_rows
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
    {
        let y = list.y + slot as f32 * ROW_HEIGHT - scroll;
        let rect = Rect::new(list.x, y + 1.0, row_w, ROW_HEIGHT - 2.0);
        let row = &dialog.rows[index];
        let hovered = row.placement.is_some() && list.contains(mouse) && rect.contains(mouse);
        draw_rrect_bordered(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            6.0,
            1.0,
            if hovered {
                ui_surface_hover()
            } else {
                ui_surface()
            },
            ui_border(),
        );
        let (mark, color) = match row.kind {
            MapChangeKind::Added => ("+", Color::new(0.52, 0.81, 0.56, 1.0)),
            MapChangeKind::Removed => ("-", Color::new(0.93, 0.62, 0.49, 1.0)),
        };
        ui_text_bold(mark, rect.x + 13.0, y + 22.0, 17, color);
        let title = ellipsize_width(&row.model_name, 16, row_w - coord_w - 48.0);
        ui_text(&app.ui_font, &title, text_left, y + 22.0, WHITE);
        if let Some(pos) = row.position {
            let point = format!("{:.3}, {:.3}, {:.3}", pos.x, pos.y, pos.z);
            let label = ellipsize_width(&point, 13, coord_w - 10.0);
            ui_text_size(
                &app.ui_font,
                &label,
                rect.x + row_w - coord_w,
                y + 22.0,
                13,
                ui_dim(),
            );
        }
        let note = row.note(dialog.mode);
        let display = note.map(tr).unwrap_or(&row.source);
        let info = ellipsize_width(display, 13, row_w - 48.0);
        ui_text_size(
            &app.ui_font,
            &info,
            text_left,
            y + 42.0,
            13,
            if note.is_some() { color } else { ui_muted() },
        );
        if list.contains(mouse) && rect.contains(mouse) && info != display {
            draw_text_tooltip(&app.ui_font, rect, display);
        }
    }
    end_ui_clip();
    if let Some(metrics) = dialog.scrollbar(list) {
        draw_scrollbar(
            metrics,
            scrollbar_visual_state(metrics.track, dialog.scroll_drag.is_some()),
        );
    }
}

pub(crate) fn draw_map_changes_dialog(app: &AppState) {
    let Some(dialog) = &app.map_changes_dialog else {
        return;
    };
    clear_pending_ui_tooltip();
    draw_modal_backdrop();
    let layout = layout(dialog);
    draw_panel_rect(&app.ui_font, layout.window, Some(tr("Map Changes")));
    let all = dialog.rows.len();
    for ((rect, filter), label) in layout
        .filters
        .into_iter()
        .zip(FILTERS)
        .zip(dialog.filter_labels())
    {
        draw_dialog_button(&app.ui_font, rect, &label, filter == dialog.filter);
    }
    for ((rect, mode), label) in layout.formats.into_iter().zip(FORMATS).zip(FORMAT_LABELS) {
        draw_dialog_button(&app.ui_font, rect, label, mode == dialog.mode);
    }
    draw_rows(app, dialog, layout.list);

    let exportable = dialog.exportable;
    let excluded = all - exportable;
    let caption = if dialog.status.is_empty() {
        ui_format!(
            "Export includes both lists. {exportable} exportable, {excluded} skipped.",
            "Экспортируются оба списка. Готово к экспорту: {exportable}. Пропущено: {excluded}."
        )
    } else {
        dialog.status.clone()
    };
    let footer_text = ellipsize_width(&caption, 14, layout.window.w - 40.0);
    ui_text_size(
        &app.ui_font,
        &footer_text,
        layout.list.x,
        layout.copy.y - 17.0,
        14,
        ui_dim(),
    );
    let [copy_label, export_label, close_label] = ACTION_LABELS.map(tr);
    if dialog.exportable == 0 || dialog.export_rx.is_some() {
        let reason = if dialog.export_rx.is_some() {
            "The export file dialog is open."
        } else {
            "There are no exportable changes."
        };
        text_button_disabled(&app.ui_font, layout.copy, copy_label, tr(reason));
        text_button_disabled(&app.ui_font, layout.export, export_label, tr(reason));
    } else {
        draw_dialog_button(&app.ui_font, layout.copy, copy_label, false);
        draw_dialog_button(&app.ui_font, layout.export, export_label, true);
    }
    draw_dialog_button(&app.ui_font, layout.close, close_label, false);
}
