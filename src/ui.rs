pub mod message_list;
pub mod text_input;

use crate::{App, SelectedWidget};
use crate::emoji;
use log::trace;
use message_list::{get_quoted_text, render_messages};
use ratatui::{
    layout::{Constraint, Layout, Position, Rect},
    style::{Style, Stylize},
    widgets::{Block, Borders, Clear, List, Paragraph, Wrap},
    Frame,
};
use ratatui::text::{Line, Span};
use ratatui_image::{Resize, StatefulImage};
use tui_logger::TuiLoggerWidget;
use whatsrust as wr;

pub fn draw(frame: &mut Frame, app: &mut App) {
    frame.render_widget(Clear, frame.area());

    if let SelectedWidget::MessageView = app.selected_widget {
        let msg_id = app.message_list_state.get_selected_message().unwrap();

        let view_once = app
            .messages
            .get(&msg_id)
            .map(|m| m.info.is_view_once)
            .unwrap_or(false);
        let block = Block::default()
            .title(if view_once {
                "Message (view once)"
            } else {
                "Message"
            })
            .borders(Borders::ALL)
            .border_style(Style::default().fg(
                if let SelectedWidget::MessageView = app.selected_widget {
                    ratatui::style::Color::Green
                } else {
                    ratatui::style::Color::White
                },
            ));

        let area = block.inner(frame.area());
        frame.render_widget(block, frame.area());

        if let Some(msg) = app.messages.get(&msg_id) {
            match msg.message {
                wr::MessageContent::Text(ref text) => {
                    let paragraph = Paragraph::new(text.to_string());
                    frame.render_widget(paragraph, area);
                }
                wr::MessageContent::File(ref file) => match file.kind {
                    wr::FileKind::Image | wr::FileKind::Sticker => {
                        if let Some(image) = app.image_cache.get_mut(&file.path) {
                            trace!("Rendering image from cache: {}", file.path);
                            frame.render_stateful_widget(
                                StatefulImage::default().resize(Resize::Scale(None)),
                                area,
                                image,
                            );
                        }
                    }
                    wr::FileKind::Video => {
                        let paragraph = Paragraph::new("Video not supported yet");
                        frame.render_widget(paragraph, area);
                    }
                    wr::FileKind::Audio => {
                        let paragraph = Paragraph::new("Audio not supported yet");
                        frame.render_widget(paragraph, area);
                    }
                    wr::FileKind::Document => {
                        let paragraph = Paragraph::new("Document not supported yet");
                        frame.render_widget(paragraph, area);
                    }
                },
            }
        }

        return;
    }

    if app.show_logs {
        let [contacts_area, chat_area, logs_area] = Layout::horizontal([
            Constraint::Min(30),
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .areas(frame.area());

        render_logs(frame, logs_area);
        render_contacts(frame, app, contacts_area);
        render_chats(frame, app, chat_area);
    } else {
        let [contacts_area, chat_area] =
            Layout::horizontal([Constraint::Min(30), Constraint::Percentage(100)])
                .areas(frame.area());

        render_contacts(frame, app, contacts_area);
        render_chats(frame, app, chat_area);
    }

    if app.show_help {
        render_help(frame, app);
    }

    if app.show_emoji_picker {
        render_emoji_picker(frame, app);
    }
}

fn render_logs(frame: &mut Frame, area: Rect) {
    let log_widget = TuiLoggerWidget::default()
        .style_trace(Style::new().dark_gray())
        .style_debug(Style::new().blue())
        .style_warn(Style::new().yellow())
        .style_error(Style::new().red().bold())
        .block(Block::default().title("Logs").borders(Borders::ALL));
    frame.render_widget(log_widget, area);
}

fn render_contacts(frame: &mut Frame, app: &mut App, area: Rect) {
    let chats = if app.contact_search.input.is_empty() {
        &app.sorted_chats
    } else {
        &app.filtered_chats
    };
    let items = chats
        .iter()
        .map(|chat| app.contact_name(&chat).to_string())
        .collect::<Vec<_>>();

    let mut list_area = area;
    if !app.contact_search.input.is_empty() || app.contact_search_active {
        let [search_area, new_list_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Percentage(100)]).areas(area);
        list_area = new_list_area;

        let text = format!("/{}", app.contact_search.input);
        frame.render_widget(Paragraph::new(text), search_area);

        if app.contact_search_active {
            frame.set_cursor_position(Position::new(
                // Draw the cursor at the current position in the input field.
                // This position is can be controlled via the left and right arrow key
                search_area.x + app.contact_search.character_index as u16 + 1,
                // Move one line down, from the border to the input line
                search_area.y,
            ));
        }
    }

    let list = List::new(items)
        .block(
            Block::bordered()
                .title(if let Some(p) = app.history_sync_percent {
                    format!("Contacts ({p}%)")
                } else {
                    "Contacts".to_string()
                })
                .border_style(Style::default().fg(
                    if let SelectedWidget::ChatList = app.selected_widget {
                        ratatui::style::Color::Green
                    } else {
                        ratatui::style::Color::White
                    },
                )),
        )
        .highlight_style(ratatui::style::Style::default().fg(ratatui::style::Color::Green));

    frame.render_stateful_widget(list, list_area, &mut app.chat_list_state);
}

fn help_bindings(app: &App) -> Vec<(String, String)> {
    let bindings: Vec<(&str, &str)> = match app.selected_widget {
        crate::SelectedWidget::ChatList => vec![
            ("j/k", "Navigate chats"),
            ("/", "Search contacts"),
            ("Enter", "Open selected chat"),
            ("Esc", "Deselect / cancel search"),
            ("Ctrl+l", "Focus MessageList"),
        ],
        crate::SelectedWidget::Input => vec![
            ("Ctrl+x", "Send message"),
            ("Ctrl+e", "Edit externally"),
            ("<space> a f", "Attach file(s)"),
            ("<space> a e", "Insert emoji"),
            ("<space> a r", "Pop last attachment"),
            ("<space> a R", "Clear all attachments"),
            ("<space> p", "Paste clipboard"),
            ("<space> r", "Remove quote"),
            ("<space> l i", "Toggle auto-load images"),
            ("<space> l v", "Toggle auto-load videos"),
            ("<space> l d", "Toggle auto-load docs"),
            ("<space> l a", "Toggle auto-load audio"),
            ("Ctrl+k", "Focus MessageList"),
            ("Ctrl+h", "Focus ChatList"),
        ],
        crate::SelectedWidget::MessageList => vec![
            ("j/k", "Select message"),
            ("g g / G", "First / last message"),
            ("Ctrl+n", "Mark as read"),
            ("o", "Open file / link"),
            ("r", "Reply / quote"),
            ("Enter", "View detail"),
            ("y", "Copy to clipboard"),
            ("g q", "Jump to quoted"),
            ("Ctrl+j", "Focus Input"),
            ("Ctrl+h", "Focus ChatList"),
        ],
        crate::SelectedWidget::MessageView => vec![("Esc", "Back to MessageList")],
    };
    bindings
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn render_help(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let width = area.width.min(60);
    let height = area.height.min(30);
    let x = (area.width - width) / 2;
    let y = (area.height - height) / 2;
    let help_area = Rect {
        x,
        y,
        width,
        height,
    };

    frame.render_widget(Clear, help_area);

    let bindings = help_bindings(app);
    let mut lines: Vec<ratatui::text::Line> = bindings
        .iter()
        .map(|(key, desc)| ratatui::text::Line::raw(format!("  {:<16}  {}", key, desc)))
        .collect();
    lines.push(ratatui::text::Line::raw(""));
    lines.push(ratatui::text::Line::raw("  [?]  Close help").dark_gray());

    let block = Block::bordered()
        .title(" Help ")
        .style(Style::default())
        .border_style(Style::default().fg(ratatui::style::Color::Cyan));
    let inner = block.inner(help_area);
    frame.render_widget(block, help_area);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn render_emoji_picker(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    // Dynamic popup width: ensure all category names fit
    let max_cat_name = app.all_emoji_categories.iter().map(|c| c.name.len()).max().unwrap_or(8);
    let min_tab_width = max_cat_name + 2;
    let needed = (min_tab_width * app.all_emoji_categories.len()).max(46);
    let popup_width = area.width.min(needed as u16).max(46);
    let popup_height = (area.height.min(22)).max(8);
    let popup_x = (area.width - popup_width) / 2;
    let popup_y = (area.height - popup_height) / 2;
    let popup_area = Rect { x: popup_x, y: popup_y, width: popup_width, height: popup_height };

    frame.render_widget(Clear, popup_area);

    let block = Block::bordered()
        .title(" Emoji ")
        .border_style(Style::default().fg(ratatui::style::Color::Cyan));
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let selected_row = app.emoji_picker_idx / emoji::GRID_COLS;

    if app.emoji_search_active {
        // Search mode
        let [search_area, results_area, info_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(inner);

        frame.render_widget(
            Paragraph::new(format!("/{}", app.emoji_search)).dark_gray(),
            search_area,
        );

        let results = app.filtered_emojis();
        let total_rows = (results.len().saturating_add(emoji::GRID_COLS - 1)) / emoji::GRID_COLS;
        let visible_rows = (results_area.height as usize).max(1);

        // Adjust scroll if selected row is out of view
        if selected_row < app.emoji_scroll {
            app.emoji_scroll = selected_row;
        } else if selected_row >= app.emoji_scroll + visible_rows {
            app.emoji_scroll = selected_row.saturating_sub(visible_rows - 1);
        }
        app.emoji_scroll = app.emoji_scroll.min(total_rows.saturating_sub(1));

        // Render visible rows
        let mut grid_lines = Vec::new();
        let end_row = (app.emoji_scroll + visible_rows).min(total_rows);
        for row in app.emoji_scroll..end_row {
            let mut spans = Vec::new();
            for col in 0..emoji::GRID_COLS {
                let idx = row * emoji::GRID_COLS + col;
                if idx >= results.len() {
                    break;
                }
                let cell_width = (results_area.width as usize / emoji::GRID_COLS).max(4);
                let label = format!(" {:<width$}", results[idx].char, width = cell_width.saturating_sub(1));
                let span = if idx == app.emoji_picker_idx {
                    Span::styled(label, Style::new().black().on_cyan())
                } else {
                    Span::raw(label)
                };
                spans.push(span);
            }
            if !spans.is_empty() {
                grid_lines.push(Line::from(spans));
            }
        }
        frame.render_widget(Paragraph::new(grid_lines), results_area);

        let name = if app.emoji_picker_idx < results.len() {
            &results[app.emoji_picker_idx].name
        } else {
            ""
        };
        frame.render_widget(
            Paragraph::new(format!(":{}:  Enter-select  Esc-back", name)).dark_gray(),
            info_area,
        );
    } else {
        // Category grid mode
        let [tabs_area, grid_area, info_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(inner);

        // Category tabs
        let col_w = (tabs_area.width as usize).max(app.all_emoji_categories.len()) / app.all_emoji_categories.len();
        let mut tab_spans = Vec::new();
        for (i, c) in app.all_emoji_categories.iter().enumerate() {
            let label = &c.name[..c.name.len().min(col_w)];
            let span = if i == app.emoji_category_idx {
                Span::styled(format!(" {} ", label), Style::new().cyan().underlined())
            } else {
                Span::raw(format!(" {} ", label))
            };
            tab_spans.push(span);
        }
        frame.render_widget(Line::from(tab_spans), tabs_area);

        let cat = &app.all_emoji_categories[app.emoji_category_idx];
        let total_rows = (cat.emojis.len() + emoji::GRID_COLS - 1) / emoji::GRID_COLS;
        let visible_rows = (grid_area.height as usize).max(1);

        // Adjust scroll if selected row is out of view
        if selected_row < app.emoji_scroll {
            app.emoji_scroll = selected_row;
        } else if selected_row >= app.emoji_scroll + visible_rows {
            app.emoji_scroll = selected_row.saturating_sub(visible_rows - 1);
        }
        app.emoji_scroll = app.emoji_scroll.min(total_rows.saturating_sub(1));

        // Emoji grid - render visible rows only
        let mut grid_lines = Vec::new();
        let end_row = (app.emoji_scroll + visible_rows).min(total_rows);
        for row in app.emoji_scroll..end_row {
            let mut spans = Vec::new();
            for col in 0..emoji::GRID_COLS {
                let idx = row * emoji::GRID_COLS + col;
                if idx >= cat.emojis.len() {
                    break;
                }
                let entry = &cat.emojis[idx];
                let cell_width = (grid_area.width as usize / emoji::GRID_COLS).max(4);
                let label = format!(" {:<width$}", entry.char, width = cell_width.saturating_sub(1));
                let span = if idx == app.emoji_picker_idx {
                    Span::styled(label, Style::new().black().on_cyan())
                } else {
                    Span::raw(label)
                };
                spans.push(span);
            }
            if !spans.is_empty() {
                grid_lines.push(Line::from(spans));
            }
        }
        frame.render_widget(Paragraph::new(grid_lines), grid_area);

        let name = if app.emoji_picker_idx < cat.emojis.len() {
            &cat.emojis[app.emoji_picker_idx].name
        } else {
            ""
        };
        frame.render_widget(
            Paragraph::new(format!(":{}:  /-search  Enter-select  Esc-close", name)).dark_gray(),
            info_area,
        );
    }
}

pub fn render_chats(frame: &mut Frame, app: &mut App, area: Rect) {
    let [chat_area, mut input_area] =
        Layout::vertical([Constraint::Percentage(100), Constraint::Min(10)]).areas(area);

    render_messages(frame, app, chat_area);

    if let Some(_chat_jid) = app.get_selected_chat() {
        let input_block = app.input_border.clone().border_style(Style::default().fg(
            if let SelectedWidget::Input = app.selected_widget {
                ratatui::style::Color::Green
            } else {
                ratatui::style::Color::White
            },
        ));
        frame.render_widget(&input_block, input_area);

        input_area = input_block.inner(input_area);

        if let Some(msg) = &app.quoting_message {
            let [quote_area, input_areaa] =
                Layout::vertical([Constraint::Length(1), Constraint::Percentage(100)])
                    .areas(input_area);

            input_area = input_areaa;

            frame.render_widget(
                Paragraph::new(format!("> {}", get_quoted_text(msg))).dark_gray(),
                quote_area,
            );
        }

        if !app.attached_files.is_empty() {
            let n = app.attached_files.len() as u16;
            let [attach_area, input_areaa] =
                Layout::vertical([Constraint::Length(n), Constraint::Percentage(100)])
                    .areas(input_area);

            input_area = input_areaa;

            for (i, (path, typ)) in app.attached_files.iter().enumerate() {
                let file_type_str = match typ {
                    wr::FileKind::Image => "Image",
                    wr::FileKind::Video => "Video",
                    wr::FileKind::Audio => "Audio",
                    wr::FileKind::Document => "Document",
                    wr::FileKind::Sticker => "Sticker",
                };
                let row = Rect {
                    x: attach_area.x,
                    y: attach_area.y + i as u16,
                    width: attach_area.width,
                    height: 1,
                };
                frame.render_widget(
                    Paragraph::new(format!("🔗 {}: {}", file_type_str, path)).dark_gray(),
                    row,
                );
            }
        }

        frame.render_widget(&app.input_widget, input_area);
    }
}
