use super::app::{App, InputMode, UIMode};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

pub fn ui(f: &mut Frame, app: &App) {
    match app.ui_mode {
        UIMode::Connecting => ui_connecting(f, app),
        UIMode::Chatting => ui_chatting(f, app),
    }
}

fn ui_chatting(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(f.area());

    let lower_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(chunks[1]);

    render_header(f, app, chunks[0]);
    render_messages(f, app, lower_chunks[0]);
    render_files(f, app, lower_chunks[1]);
    render_input(f, app, chunks[2]);
    render_footer(f, app, chunks[3]);
}

fn ui_connecting(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(f.area());

    let status_lines: Vec<Line> = app.status.iter().map(|s| Line::from(s.clone())).collect();
    let status = Paragraph::new(status_lines)
        .block(Block::default().borders(Borders::ALL).title("Status"))
        .wrap(Wrap { trim: true });
    f.render_widget(status, chunks[0]);

    let ticket_text = vec![
        Line::from(vec![
            Span::raw("Ticket: "),
            Span::styled(&app.ticket, Style::default().fg(Color::Green)),
        ]),
        Line::from(""),
        Line::from("Share this ticket to invite others."),
        Line::from(""),
        Line::from(vec![
            Span::styled("Press ", Style::default()),
            Span::styled("'c'", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(" to copy ticket to clipboard", Style::default()),
        ]),
        Line::from(vec![
            Span::styled("Press ", Style::default()),
            Span::styled("'q'", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(" to quit", Style::default()),
        ]),
    ];

    let ticket = Paragraph::new(ticket_text)
        .block(Block::default().borders(Borders::ALL).title("Info & Ticket"))
        .wrap(Wrap { trim: true });
    f.render_widget(ticket, chunks[1]);
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let header_text = Line::from(vec![
        Span::styled(
            "Iroh Gossip Chat",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(&app.our_name, Style::default().fg(Color::Green)),
        Span::raw(" ("),
        Span::raw(&app.our_id),
        Span::raw(")"),
    ]);
    let header =
        Paragraph::new(header_text).block(Block::default().borders(Borders::ALL).title("Info"));
    f.render_widget(header, area);
}

fn render_messages(f: &mut Frame, app: &App, area: Rect) {
    let messages: Vec<ListItem> = app
        .messages
        .iter()
        .map(|m| {
            let content = Line::from(vec![
                Span::styled(
                    format!("{}: ", m.from),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(&m.text),
            ]);
            ListItem::new(content)
        })
        .collect();

    let messages_widget =
        List::new(messages).block(Block::default().borders(Borders::ALL).title("Messages"));
    f.render_widget(messages_widget, area);
}

fn render_files(f: &mut Frame, app: &App, area: Rect) {
    let file_items: Vec<ListItem> = app
        .files
        .iter()
        .enumerate()
        .map(|(i, file)| {
            let status = if let Some(progress) = file.progress {
                format!("{}%", (progress * 100.0) as u32)
            } else {
                file.status.clone()
            };
            let content = Line::from(vec![
                Span::raw(format!("{}: {} ({})", i, file.name, status)),
            ]);
            ListItem::new(content)
        })
        .collect();

    let files_widget =
        List::new(file_items).block(Block::default().borders(Borders::ALL).title("Files"));
    f.render_widget(files_widget, area);
}

fn render_input(f: &mut Frame, app: &App, area: Rect) {
    let input = Paragraph::new(app.input.as_str())
        .style(match app.input_mode {
            InputMode::Normal => Style::default(),
            InputMode::Editing => Style::default().fg(Color::Yellow),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Input (ESC to exit, ENTER to send)"),
        );
    f.render_widget(input, area);
    if app.input_mode == InputMode::Editing {
        f.set_cursor_position((area.x + app.input.len() as u16 + 1, area.y + 1));
    }
}

fn render_footer(f: &mut Frame, _app: &App, area: Rect) {
    let footer_text = vec![
        Line::from("Press 'q' to quit, 'i' to edit, 'c' to copy ticket"),
        Line::from("Commands: /send <path>, /get <index>"),
    ];

    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::ALL).title("Help"))
        .wrap(Wrap { trim: true });
    f.render_widget(footer, area);
}
