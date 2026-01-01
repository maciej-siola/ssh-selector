use crossterm::{
    event::{self, DisableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{LeaveAlternateScreen, disable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
};
use std::time::Duration;

use crate::app::{App, EditField};
use crate::ssh::{ConfigSource, SshEntry};

pub fn run_ui<B: Backend + std::io::Write>(
    terminal: &mut Terminal<B>,
    mut app: App,
) -> Result<(), Box<dyn std::error::Error>>
where
    B::Error: 'static,
{
    loop {
        terminal.draw(|f| draw_ui(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if app.edit_mode {
                    match key.code {
                        KeyCode::Esc => {
                            app.exit_edit_mode();
                        }
                        KeyCode::Tab => {
                            app.next_edit_field();
                        }
                        KeyCode::BackTab => {
                            app.previous_edit_field();
                        }
                        KeyCode::Up => {
                            app.previous_edit_field();
                        }
                        KeyCode::Down => {
                            app.next_edit_field();
                        }
                        KeyCode::Left => {
                            app.move_cursor_left();
                        }
                        KeyCode::Right => {
                            app.move_cursor_right();
                        }
                        KeyCode::Backspace => {
                            app.delete_char();
                        }
                        KeyCode::Enter => {
                            // Connect with edited settings
                            disable_raw_mode()?;
                            execute!(
                                terminal.backend_mut(),
                                LeaveAlternateScreen,
                                DisableMouseCapture
                            )?;
                            terminal.show_cursor()?;

                            if let Err(e) = app.connect_with_edited_settings() {
                                eprintln!("Error connecting: {}", e);
                            }
                            return Ok(());
                        }
                        KeyCode::Char('s') => {
                            // Save to config (placeholder for now)
                            disable_raw_mode()?;
                            execute!(
                                terminal.backend_mut(),
                                LeaveAlternateScreen,
                                DisableMouseCapture
                            )?;
                            terminal.show_cursor()?;

                            if let Err(e) = app.save_edited_settings() {
                                eprintln!("Error saving: {}", e);
                            }
                            return Ok(());
                        }
                        KeyCode::Char('h') | KeyCode::F(1) => {
                            app.toggle_help();
                        }
                        KeyCode::Char('c') => {
                            // Copy edited command to clipboard
                            disable_raw_mode()?;
                            execute!(
                                terminal.backend_mut(),
                                LeaveAlternateScreen,
                                DisableMouseCapture
                            )?;
                            terminal.show_cursor()?;

                            if let Err(e) = app.copy_edited_to_clipboard() {
                                eprintln!("Error copying to clipboard: {}", e);
                            }
                            return Ok(());
                        }
                        KeyCode::Char(c) => {
                            app.insert_char(c);
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            if app.current_path.is_empty() {
                                return Ok(());
                            } else {
                                app.go_back();
                            }
                        }
                        KeyCode::Char('h') | KeyCode::F(1) => app.toggle_help(),
                        KeyCode::Char('d') | KeyCode::Tab => app.toggle_details(),
                        KeyCode::Down | KeyCode::Char('j') => app.next(),
                        KeyCode::Up | KeyCode::Char('k') => app.previous(),
                        KeyCode::Left | KeyCode::Backspace => {
                            app.go_back();
                        }
                        KeyCode::Right | KeyCode::Enter | KeyCode::Char(' ') => {
                            if let Some(entry) = app.selected_entry() {
                                match entry {
                                    SshEntry::Folder { .. } => {
                                        app.enter_selected();
                                    }
                                    SshEntry::Host(_) => {
                                        // Connect to selected host
                                        disable_raw_mode()?;
                                        execute!(
                                            terminal.backend_mut(),
                                            LeaveAlternateScreen,
                                            DisableMouseCapture
                                        )?;
                                        terminal.show_cursor()?;

                                        if let Err(e) = app.connect_to_selected() {
                                            eprintln!("Error connecting: {}", e);
                                        }
                                        return Ok(());
                                    }
                                }
                            }
                        }
                        KeyCode::Char('e') => {
                            if app.selected_host().is_some() {
                                app.start_edit_mode();
                            }
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            if app.selected_host().is_some() {
                                // Copy SSH command to clipboard and exit
                                disable_raw_mode()?;
                                execute!(
                                    terminal.backend_mut(),
                                    LeaveAlternateScreen,
                                    DisableMouseCapture
                                )?;
                                terminal.show_cursor()?;

                                if let Err(e) = app.copy_selected_to_clipboard() {
                                    eprintln!("Error copying to clipboard: {}", e);
                                }
                                return Ok(());
                            }
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            if app.selected_host().is_some() {
                                // Refresh host address
                                app.show_host_refresh_window = true;

                                app.refresh_started = false;

                                loop {
                                    terminal.draw(|f| draw_ui(f, &mut app))?;

                                    if !event::poll(Duration::from_millis(100))?
                                        && app.refresh_started
                                    {
                                        match app.refresh_selected_host() {
                                            Ok(_new_address) => {
                                                app.show_host_refresh_window = false;
                                                app.refresh_started = false;
                                                terminal.draw(|f| draw_ui(f, &mut app))?;
                                                break;
                                            }
                                            Err(_e) => {
                                                // If there's an error, we could show it in the UI
                                                // For now, we'll just ignore silently
                                                // Consider adding a status message field to App
                                            }
                                        }
                                    }

                                    if let Event::Key(key) = event::read()? {
                                        match key.code {
                                            KeyCode::Enter => {
                                                if !app.refresh_started {
                                                    app.refresh_selected_host().expect(
                                                        "Error starting the host refresh command",
                                                    );
                                                    app.refresh_started = true;
                                                }
                                            }
                                            KeyCode::Esc => {
                                                app.show_host_refresh_window = false;
                                                break;
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn draw_ui(f: &mut Frame, app: &mut App) {
    if app.edit_mode {
        draw_edit_ui(f, app);
    } else {
        draw_normal_ui(f, app);
    }
}

fn draw_normal_ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.area());

    draw_title(f, app, chunks[0]);
    draw_main_content(f, app, chunks[1]);
    draw_status_bar(f, app, chunks[2]);

    if app.show_host_refresh_window {
        draw_host_refresh_window(f, app);
    }

    if app.show_help {
        draw_help_popup(f);
    }
}

fn draw_edit_ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(5),
        ])
        .split(f.area());

    // Title
    let title = Paragraph::new("🔧 Edit SSH Host Settings")
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::White)),
        );
    f.render_widget(title, chunks[0]);

    // Edit form
    draw_edit_form(f, app, chunks[1]);

    // Status bar for edit mode
    draw_edit_status_bar(f, app, chunks[2]);

    // Show help popup if requested
    if app.show_help {
        draw_edit_help_popup(f);
    }
}

fn draw_edit_form(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    if let Some(host) = &app.editable_host {
        let form_chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
            ])
            .split(area);

        let fields = [
            ("Name", &host.name, EditField::Name),
            ("User", &host.user, EditField::User),
            ("Host", &host.host, EditField::Host),
            ("Port", &host.port, EditField::Port),
            (
                "Identity File",
                &host.identity_file,
                EditField::IdentityFile,
            ),
            (
                "Proxy Command",
                &host.proxy_command,
                EditField::ProxyCommand,
            ),
            ("Proxy Jump", &host.proxy_jump, EditField::ProxyJump),
            ("Description", &host.description, EditField::Description),
        ];

        for (i, (label, value, field)) in fields.iter().enumerate() {
            let is_selected = *field == app.edit_field;
            let mut display_value = value.to_string();

            // Add cursor if this field is selected
            if is_selected {
                display_value.insert(app.edit_cursor, '│');
            }

            let style = if is_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let field_widget = Paragraph::new(display_value).style(style).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(*label)
                    .border_style(if is_selected {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::Gray)
                    }),
            );

            f.render_widget(field_widget, form_chunks[i]);
        }
    }
}

fn draw_edit_status_bar(f: &mut Frame, _app: &App, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(2)])
        .split(area);

    let status_text = "↑↓/Tab: Navigate fields | Type: Edit text | ←→: Move cursor | Backspace: Delete | h/F1: Help";
    let action_text =
        "Enter: Connect with changes | s: Save to config | c: Copy command | ESC: Cancel";

    let status = Paragraph::new(status_text)
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Edit Controls")
                .style(Style::default().fg(Color::White)),
        );

    let actions = Paragraph::new(action_text)
        .style(Style::default().fg(Color::Green))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Actions")
                .style(Style::default().fg(Color::White)),
        );

    f.render_widget(status, chunks[0]);
    f.render_widget(actions, chunks[1]);
}

fn draw_edit_help_popup(f: &mut Frame) {
    let popup_area = centered_rect(80, 75, f.area());
    f.render_widget(Clear, popup_area);

    let help_text = vec![
        Line::from(vec![Span::styled(
            "SSH Host Editor - Help",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Navigation:"),
        Line::from("  ↑/k         - Move to previous field"),
        Line::from("  ↓/j         - Move to next field"),
        Line::from("  Tab         - Move to next field"),
        Line::from("  Shift+Tab   - Move to previous field"),
        Line::from(""),
        Line::from("Text Editing:"),
        Line::from("  Type        - Insert text at cursor"),
        Line::from("  ←           - Move cursor left"),
        Line::from("  →           - Move cursor right"),
        Line::from("  Backspace   - Delete character before cursor"),
        Line::from(""),
        Line::from("Actions:"),
        Line::from("  Enter       - Connect with current settings (temporary)"),
        Line::from("  s           - Save changes to SSH config file"),
        Line::from("  c           - Copy SSH command to clipboard"),
        Line::from("  ESC         - Cancel changes and return to host list"),
        Line::from("  h/F1        - Toggle this help"),
        Line::from(""),
        Line::from("Editable Fields:"),
        Line::from("  Name        - SSH host alias name"),
        Line::from("  User        - SSH username"),
        Line::from("  Host        - Hostname or IP address"),
        Line::from("  Port        - SSH port (default: 22)"),
        Line::from("  Identity    - Path to SSH private key file"),
        Line::from("  Proxy Cmd   - SSH proxy command"),
        Line::from("  Proxy Jump  - Jump host configuration"),
        Line::from("  Description - Host description"),
        Line::from(""),
        Line::from("Notes:"),
        Line::from("• Temporary changes: Press Enter to connect without saving"),
        Line::from("• Permanent changes: Press 's' to save to SSH config"),
        Line::from("• Empty fields will be ignored in SSH connection"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Press 'h' or F1 to close help",
            Style::default().fg(Color::Gray),
        )]),
    ];

    let help_paragraph = Paragraph::new(help_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Edit Mode Help")
                .style(Style::default().fg(Color::White)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(help_paragraph, popup_area);
}

fn draw_title(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let title = Paragraph::new(format!("🔐 {}", app.current_path_string()))
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::White)),
        );
    f.render_widget(title, area);
}

fn draw_main_content(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(if app.show_details {
                50
            } else if app.show_group {
                50
            } else {
                100
            }),
            Constraint::Percentage(if app.show_details {
                50
            } else if app.show_group {
                50
            } else {
                0
            }),
        ])
        .split(area);

    let mut chunk_id = 0;

    if app.show_group {
        draw_parent_list(f, app, main_chunks[chunk_id]);
        chunk_id += 1;
    }

    draw_entry_list(f, app, main_chunks[chunk_id]);
    chunk_id += 1;

    if app.show_details {
        draw_details_panel(f, app, main_chunks[chunk_id]);
    }
}

fn draw_entry_list(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let current_entries = app.current_entries().clone(); // Clone to avoid borrow conflicts

    let items: Vec<ListItem> = current_entries
        .iter()
        .map(|entry| match entry {
            SshEntry::Folder {
                _id: _,
                _parent_id: _,
                name,
                children,
            } => {
                let lines = vec![Line::from(vec![
                    Span::styled("📁 ", Style::default().fg(Color::Yellow)),
                    Span::styled(
                        name,
                        Style::default()
                            .fg(Color::Blue)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(" ({} items)", children.len()),
                        Style::default().fg(Color::Gray),
                    ),
                ])];

                ListItem::new(lines).style(Style::default().fg(Color::White))
            }
            SshEntry::Host(host) => {
                let mut lines = vec![Line::from(vec![
                    Span::styled("🖥️  ", Style::default().fg(Color::Green)),
                    Span::styled(
                        format!("{} ", host.name),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("({})", host.connection_string()),
                        Style::default().fg(Color::Gray),
                    ),
                ])];

                if !host.tags.is_empty() {
                    let tags_line = Line::from(
                        host.tags
                            .iter()
                            .map(|tag| {
                                Span::styled(
                                    format!(" #{} ", tag),
                                    Style::default().fg(Color::Blue).bg(Color::DarkGray),
                                )
                            })
                            .collect::<Vec<_>>(),
                    );
                    lines.push(tags_line);
                }

                ListItem::new(lines).style(Style::default().fg(Color::White))
            }
        })
        .collect();

    let list_title = if app.current_path.is_empty() {
        "SSH Hosts".to_string()
    } else {
        format!("Current: {}", app.current_path.last().unwrap())
    };

    let entries_list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(list_title)
                .style(Style::default().fg(Color::White)),
        )
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::REVERSED),
        )
        .highlight_symbol("► ");

    f.render_stateful_widget(entries_list, area, &mut app.list_state);
}

fn draw_parent_list(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let previous_entries = app.previous_entries().clone(); // Clone to avoid borrow conflicts

    let items: Vec<ListItem> = previous_entries
        .iter()
        .map(|entry| {
            match entry {
                SshEntry::Folder {
                    _id: _,
                    _parent_id: _,
                    name,
                    children,
                } => {
                    let lines = vec![Line::from(vec![
                        Span::styled("📁 ", Style::default().fg(Color::Yellow)),
                        Span::styled(
                            name,
                            Style::default()
                                .fg(Color::Blue)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!(" ({} items)", children.len()),
                            Style::default().fg(Color::Gray),
                        ),
                    ])];

                    ListItem::new(lines).style(Style::default().fg(Color::White))
                }
                SshEntry::Host(host) => {
                    let mut lines = vec![Line::from(vec![
                        Span::styled("🖥️  ", Style::default().fg(Color::Green)),
                        Span::styled(
                            format!("{} ", host.name),
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!("({})", host.connection_string()),
                            Style::default().fg(Color::Gray),
                        ),
                        // Add config source indicator
                        match host.config_source {
                            ConfigSource::SshConfig => {
                                Span::styled(" [SSH Config]", Style::default().fg(Color::Green))
                            }
                            ConfigSource::Manual => {
                                Span::styled(" [Manual]", Style::default().fg(Color::Magenta))
                            }
                        },
                    ])];

                    if !host.tags.is_empty() {
                        let tags_line = Line::from(
                            host.tags
                                .iter()
                                .map(|tag| {
                                    Span::styled(
                                        format!(" #{} ", tag),
                                        Style::default().fg(Color::Blue).bg(Color::DarkGray),
                                    )
                                })
                                .collect::<Vec<_>>(),
                        );
                        lines.push(tags_line);
                    }

                    ListItem::new(lines).style(Style::default().fg(Color::White))
                }
            }
        })
        .collect();

    let list_title = if app.current_path.is_empty() || (app.current_path.len() < 2) {
        "SSH Hosts".to_string()
    } else {
        format!(
            "Current: {}",
            app.current_path.get(app.current_path.len() - 2).unwrap()
        )
    };

    let entries_list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(list_title)
                .style(Style::default().fg(Color::White)),
        )
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .highlight_symbol("► ");

    f.render_widget(entries_list, area);
}

fn draw_details_panel(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    match app.selected_entry() {
        Some(SshEntry::Host(host)) => {
            let connection_str = host.connection_string();
            let port_str = host
                .port
                .map_or("22 (default)".to_string(), |p| p.to_string());
            let source_str = match host.config_source {
                ConfigSource::SshConfig => "SSH Config (~/.ssh/config)",
                ConfigSource::Manual => "Manual Configuration",
            };

            let mut details = vec![
                Line::from(vec![
                    Span::styled(
                        "Type: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("SSH Host"),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Name: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(host.name.clone()),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Connection: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(connection_str),
                ]),
                Line::from(vec![
                    Span::styled(
                        "User: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(host.user.clone()),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Host: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(host.host.clone()),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Port: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(port_str),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Source: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(source_str),
                ]),
            ];

            // Add SSH-specific options if available
            if let Some(identity_file) = &host.identity_file {
                details.push(Line::from(vec![
                    Span::styled(
                        "Identity File: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(identity_file.clone()),
                ]));
            }

            if let Some(proxy_jump) = &host.proxy_jump {
                details.push(Line::from(vec![
                    Span::styled(
                        "Proxy Jump: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(proxy_jump.clone()),
                ]));
            }

            if let Some(proxy_command) = &host.proxy_command {
                details.push(Line::from(vec![
                    Span::styled(
                        "Proxy Command: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(proxy_command.clone()),
                ]));
            }

            if let Some(desc) = &host.description {
                details.push(Line::from(""));
                details.push(Line::from(vec![Span::styled(
                    "Description:",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )]));
                details.push(Line::from(desc.clone()));
            }

            if !host.tags.is_empty() {
                details.push(Line::from(""));
                details.push(Line::from(vec![Span::styled(
                    "Tags:",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )]));
                details.push(Line::from(
                    host.tags
                        .iter()
                        .map(|tag| format!("#{}", tag))
                        .collect::<Vec<_>>()
                        .join(", "),
                ));
            }

            let details_paragraph = Paragraph::new(details)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Host Details")
                        .style(Style::default().fg(Color::White)),
                )
                .wrap(Wrap { trim: true });

            f.render_widget(details_paragraph, area);
        }
        Some(SshEntry::Folder {
            _id: _,
            _parent_id: _,
            name,
            children,
        }) => {
            let details = vec![
                Line::from(vec![
                    Span::styled(
                        "Type: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("Folder"),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Name: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(name.clone()),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Items: ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(children.len().to_string()),
                ]),
                Line::from(""),
                Line::from("Press Enter or → to open this folder"),
            ];

            let details_paragraph = Paragraph::new(details)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Folder Details")
                        .style(Style::default().fg(Color::White)),
                )
                .wrap(Wrap { trim: true });

            f.render_widget(details_paragraph, area);
        }
        None => {
            let details = vec![Line::from("No item selected")];

            let details_paragraph = Paragraph::new(details)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Details")
                        .style(Style::default().fg(Color::White)),
                )
                .wrap(Wrap { trim: true });

            f.render_widget(details_paragraph, area);
        }
    }
}

fn draw_status_bar(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let status_text = if app.show_help {
        "ESC: Back/Quit | ←/Backspace: Back | →/Enter: Open/Connect | ↑↓/jk: Navigate | e: Edit | c: Copy | r: Refresh IP | h/F1: Help | d/Tab: Details"
    } else {
        "Enter: Open/Connect | ←: Back | e: Edit host | c: Copy SSH command | r: Refresh IP | h/F1: Help | Tab: Details"
    };

    let status = Paragraph::new(status_text)
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::White)),
        );
    f.render_widget(status, area);
}

fn draw_host_refresh_window(f: &mut Frame, app: &App) {
    let popup_area = centered_rect(80, 70, f.area());
    f.render_widget(Clear, popup_area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(popup_area);

    let title_bar = Paragraph::new(format!(
        "Host refresh script - {}",
        if app.refresh_started {
            "Running"
        } else {
            "Pending confirmation"
        }
    ))
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::White)),
    );

    let script_area = Paragraph::new(format!(
        "{}",
        if let SshEntry::Host(h) = app.selected_entry().unwrap().clone() {
            h.selector_host_refresh_command
                .unwrap_or("No code to execute".to_string())
        } else {
            "".to_string()
        }
    ))
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .alignment(Alignment::Left)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::White)),
    );

    let help_area = Paragraph::new("Enter: Run script | ESC: Cancel")
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::White)),
        );

    f.render_widget(title_bar, chunks[0]);
    f.render_widget(script_area, chunks[1]);
    f.render_widget(help_area, chunks[2]);
}

fn draw_help_popup(f: &mut Frame) {
    let popup_area = centered_rect(80, 70, f.area());
    f.render_widget(Clear, popup_area);

    let help_text = vec![
        Line::from(vec![Span::styled(
            "SSH Host Selector - Help",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Navigation:"),
        Line::from("  ↑/k         - Move up"),
        Line::from("  ↓/j         - Move down"),
        Line::from("  →/Enter     - Open folder or connect to host"),
        Line::from("  ←/Backspace - Go back to parent folder"),
        Line::from("  ESC         - Go back or quit (if at root)"),
        Line::from(""),
        Line::from("Actions:"),
        Line::from("  Enter/Space - Open folder or connect to host"),
        Line::from("  e           - Edit host settings"),
        Line::from("  c           - Copy SSH command to clipboard (hosts only)"),
        Line::from("  r           - Refresh host IP/address using configured command"),
        Line::from("  d/Tab       - Toggle details panel"),
        Line::from("  h/F1        - Toggle this help"),
        Line::from("  q           - Quit application"),
        Line::from(""),
        Line::from("Icons:"),
        Line::from("  📁 - Folder (from SSH config includes)"),
        Line::from("  🖥️  - SSH Host"),
        Line::from(""),
        Line::from("Host Sources:"),
        Line::from("  [SSH Config] - Loaded from ~/.ssh/config and includes"),
        Line::from("  [Manual]     - Built-in example hosts"),
        Line::from(""),
        Line::from("The program automatically reads your SSH config file and organizes"),
        Line::from("hosts into folders based on 'Include' directives. Navigate with"),
        Line::from("arrow keys and press Enter to connect or open folders."),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Press 'h' or F1 to close help",
            Style::default().fg(Color::Gray),
        )]),
    ];

    let help_paragraph = Paragraph::new(help_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Help")
                .style(Style::default().fg(Color::White)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(help_paragraph, popup_area);
}

fn centered_rect(
    percent_x: u16,
    percent_y: u16,
    r: ratatui::layout::Rect,
) -> ratatui::layout::Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
