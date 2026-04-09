use std::sync::{Arc, Mutex};
use std::time::Duration;

use ratatui::backend::Backend;
use ratatui::Terminal;
use russh::CryptoVec;
use tokio::sync::mpsc;

use crate::app::{App, Effect, Message};
use crate::backend::SshBackend;
use crate::state::SharedState;
use crate::ui;

pub enum SessionEvent {
    Data(Vec<u8>),
    WindowResize(u16, u16),
    Eof,
}

pub fn parse_input(raw: &[u8]) -> Vec<Message> {
    let mut messages = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        match raw[i] {
            0x1b => {
                if raw.get(i + 1) == Some(&b'[') {
                    match raw.get(i + 2) {
                        Some(b'A') => {
                            messages.push(Message::ArrowUp);
                            i += 3;
                        }
                        Some(b'B') => {
                            messages.push(Message::ArrowDown);
                            i += 3;
                        }
                        Some(b'C') => {
                            // ArrowRight — ignored for now
                            i += 3;
                        }
                        Some(b'D') => {
                            // ArrowLeft — ignored for now
                            i += 3;
                        }
                        _ => {
                            messages.push(Message::Escape);
                            i += 1;
                        }
                    }
                } else {
                    messages.push(Message::Escape);
                    i += 1;
                }
            }
            0x03 => {
                messages.push(Message::Quit);
                i += 1;
            }
            0x09 => {
                messages.push(Message::Tab);
                i += 1;
            }
            0x0d | 0x0a => {
                messages.push(Message::Enter);
                i += 1;
            }
            0x7f | 0x08 => {
                messages.push(Message::Backspace);
                i += 1;
            }
            b if (0x20..0x7f).contains(&b) => {
                messages.push(Message::Key(b as char));
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    messages
}

pub async fn run_session(
    username: String,
    shared: Arc<Mutex<SharedState>>,
    handle: russh::server::Handle,
    channel_id: russh::ChannelId,
    initial_width: u16,
    initial_height: u16,
    mut input_rx: mpsc::UnboundedReceiver<SessionEvent>,
) -> anyhow::Result<()> {
    // Register user
    {
        let mut state = shared.lock().map_err(|e| anyhow::anyhow!("lock: {e}"))?;
        state.user_joined(&username);
    }

    // We'll unregister in the cleanup section at the end of the function

    // Create output channel for the backend
    let (output_tx, mut output_rx) = mpsc::unbounded_channel::<Vec<u8>>();

    // Spawn writer task that forwards backend output to the SSH channel
    let writer_handle = handle.clone();
    let writer_channel_id = channel_id;
    let writer_task = tokio::spawn(async move {
        while let Some(data) = output_rx.recv().await {
            let cv = CryptoVec::from_slice(&data);
            if writer_handle.data(writer_channel_id, cv).await.is_err() {
                break;
            }
        }
    });

    let backend = SshBackend::new(output_tx, initial_width, initial_height);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new(username.clone(), initial_width, initial_height);

    // Initial data load
    {
        let state = shared.lock().map_err(|e| anyhow::anyhow!("lock: {e}"))?;
        app.refresh_from_state(&state);
    }

    terminal.backend_mut().enter_alternate_screen();
    Backend::flush(terminal.backend_mut())?;
    terminal.clear()?;
    terminal.draw(|f| ui::render(f, &app))?;

    let mut tick_interval = tokio::time::interval(Duration::from_secs(5));

    loop {
        if app.should_quit {
            break;
        }

        tokio::select! {
            event = input_rx.recv() => {
                match event {
                    Some(SessionEvent::Data(bytes)) => {
                        for msg in parse_input(&bytes) {
                            if let Some(effect) = app.update(msg) {
                                handle_effect(&mut app, &shared, effect)?;
                            }
                        }
                    }
                    Some(SessionEvent::WindowResize(w, h)) => {
                        terminal.backend_mut().resize(w, h);
                        let _ = app.update(Message::Resize(w, h));
                        terminal.clear()?;
                    }
                    Some(SessionEvent::Eof) | None => break,
                }
            }
            _ = tick_interval.tick() => {
                let state = shared.lock().map_err(|e| anyhow::anyhow!("lock: {e}"))?;
                app.refresh_from_state(&state);
            }
        }

        terminal.draw(|f| ui::render(f, &app))?;
    }

    // Leave alternate screen: restores prior terminal content, shows cursor, resets SGR
    terminal.backend_mut().leave_alternate_screen();
    Backend::flush(terminal.backend_mut())?;

    // Drop terminal to release output_tx; writer task will drain remaining data then exit
    drop(terminal);
    let _ = writer_task.await;

    // Unregister user
    if let Ok(mut state) = shared.lock() {
        state.user_left(&username);
    }

    Ok(())
}

fn handle_effect(
    app: &mut App,
    shared: &Arc<Mutex<SharedState>>,
    effect: Effect,
) -> anyhow::Result<()> {
    match effect {
        Effect::SubmitPost(content) => {
            let post = {
                let mut state = shared.lock().map_err(|e| anyhow::anyhow!("lock: {e}"))?;
                state.add_post(&app.username, &content)?
            };
            app.posts.insert(0, post);
        }
        Effect::Quit => {
            app.should_quit = true;
        }
    }
    Ok(())
}
