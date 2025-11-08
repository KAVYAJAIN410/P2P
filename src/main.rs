mod app;
mod cli;
mod net;
mod protocol;
mod ui;

use std::{
    io,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use crate::app::{App, InputMode, UIEvent, UIMode};
use crate::cli::Args;
use crate::net::run_app_net;
use crate::ui::ui;
use clap::Parser;
use crossterm::{
    event::{self, Event as CEvent, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use n0_error::{AnyError, Result};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::mpsc;

fn copy_to_clipboard(text: &str) {
    use clipboard::{ClipboardContext, ClipboardProvider};
    
    let mut ctx: ClipboardContext = match ClipboardProvider::new() {
        Ok(ctx) => ctx,
        Err(e) => {
            tracing::error!("Failed to access clipboard: {}", e);
            return;
        }
    };
    
    if let Err(e) = ctx.set_contents(text.to_string()) {
        tracing::error!("Failed to set clipboard contents: {}", e);
    }
}

fn main() -> Result<()> {
    // a file logger is used, because the TUI would break otherwise
    let file_appender = tracing_appender::rolling::daily("logs", "chat.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt().with_writer(non_blocking).init();

    // It's important to restore the terminal state if a panic occurs.
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        disable_raw_mode().unwrap();
        execute!(io::stdout(), LeaveAlternateScreen).unwrap();
        original_hook(panic_info);
    }));

    let args = Args::parse();
    let our_name = args.name.clone().unwrap_or_else(|| "Anonymous".to_string());

    let (ui_tx, ui_rx) = mpsc::channel(100);
    let (msg_tx, msg_rx) = mpsc::channel(100);
    let (file_tx, file_rx) = mpsc::channel(100);

    let app_state = Arc::new(Mutex::new(App::new(our_name.clone())));

    // --- TUI Thread ---
    let app_state_tui = app_state.clone();
    let tui_thread = thread::spawn(move || -> Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        run_app_tui(&mut terminal, app_state_tui, ui_rx, msg_tx, file_tx)?;

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;
        Ok(())
    });

    // --- Networking Thread ---
    let _net_thread = thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        rt.block_on(async {
            if let Err(e) = run_app_net(args, ui_tx, msg_rx, file_rx).await {
                // Log the error if the network task fails
                tracing::error!("Network task failed: {}", e);
            }
            Ok::<(), AnyError>(())
        })
    });

    // Wait for the TUI thread to finish. If it returns, it means the user quit.
    tui_thread.join().unwrap()?;

    // The main function will now exit, terminating the process and the detached network thread.
    Ok(())
}

fn run_app_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app_state: Arc<Mutex<App>>,
    mut ui_rx: mpsc::Receiver<UIEvent>,
    msg_tx: mpsc::Sender<String>,
    file_tx: mpsc::Sender<String>,
) -> Result<()> {
    loop {
        {
            let app = app_state.lock().unwrap();
            terminal.draw(|f| ui(f, &app))?;
        }

        if event::poll(Duration::from_millis(100))? {
            if let CEvent::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let mut app = app_state.lock().unwrap();
                    
                    // Handle 'c' and 'q' keys regardless of mode or UI state
                    match key.code {
                        KeyCode::Char('q') if app.input_mode == InputMode::Normal => return Ok(()),
                        KeyCode::Char('c') if app.input_mode == InputMode::Normal => {
                            let ticket = app.ticket.clone();
                            if ticket != "unknown" && ticket != "generating..." {
                                copy_to_clipboard(&ticket);
                                app.add_message("System".to_string(), "Ticket copied to clipboard!".to_string());
                            }
                            continue;
                        }
                        _ => {}
                    }
                    
                    match app.input_mode {
                        InputMode::Normal => match key.code {
                            KeyCode::Char('i') if app.ui_mode == UIMode::Chatting => {
                                app.input_mode = InputMode::Editing
                            }
                            _ => {}
                        },
                        InputMode::Editing => {
                            if app.ui_mode == UIMode::Chatting {
                                match key.code {
                                    KeyCode::Enter => {
                                        if let Some(msg) = app.submit_message() {
                                            if msg.starts_with("/send ") {
                                                let path = msg.strip_prefix("/send ").unwrap().to_string();
                                                let _ = file_tx.blocking_send(path);
                                            } else if msg.starts_with("/get ") {
                                                let index_str = msg.strip_prefix("/get ").unwrap();
                                                if let Ok(index) = index_str.parse::<usize>() {
                                                    if let Some(file) = app.files.get(index) {
                                                        let file_name = file.name.clone();
                                                        let ticket = file.ticket.clone();
                                                        app.add_message("System".to_string(), format!("Downloading {}...", file_name));
                                                        let _ = file_tx.blocking_send(ticket);
                                                    } else {
                                                        app.add_message("System".to_string(), "Invalid file index.".to_string());
                                                    }
                                                } else {
                                                    app.add_message("System".to_string(), "Invalid file index.".to_string());
                                                }
                                            } else {
                                                let our_name = app.our_name.clone();
                                                app.add_message(our_name, msg.clone());
                                                let _ = msg_tx.blocking_send(msg);
                                            }
                                        }
                                    }
                                    KeyCode::Char(c) => app.input.push(c),
                                    KeyCode::Backspace => {
                                        app.input.pop();
                                    }
                                    KeyCode::Esc => app.input_mode = InputMode::Normal,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
        }

        while let Ok(event) = ui_rx.try_recv() {
            let mut app = app_state.lock().unwrap();
            match event {
                UIEvent::NewMessage { from, text } => {
                    let display_name = app.names.get(&from).cloned().unwrap_or(from);
                    app.add_message(display_name, text);
                }
                UIEvent::NameUpdate { id, name } => {
                    app.add_message("System".to_string(), format!("{} is now known as {}", id, name));
                    app.names.insert(id, name);
                }
                UIEvent::StatusUpdate(status) => app.add_status(status),
                UIEvent::Connected { id, ticket } => {
                    app.our_id = id;
                    app.ticket = ticket;
                }
                UIEvent::ConnectedToTopic => {
                    app.ui_mode = UIMode::Chatting;
                }
                UIEvent::FileShared { name, ticket, download_path: _ } => {
                    app.add_file(name, ticket);
                }
                UIEvent::FileDownloadProgress { index, progress } => {
                    app.update_file_progress(index, progress);
                }
            }
        }
    }
}