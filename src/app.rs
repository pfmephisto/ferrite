use crate::state::{Post, SharedState};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Board,
    Users,
    Help,
}

pub enum Message {
    Key(char),
    Enter,
    Backspace,
    Tab,
    Escape,
    ArrowUp,
    ArrowDown,
    Resize(u16, u16),
    Quit,
}

pub enum Effect {
    SubmitPost(String),
    Quit,
}

pub struct App {
    pub username: String,
    pub active_tab: Tab,
    pub posts: Vec<Post>,
    pub online_users: Vec<String>,
    pub scroll_offset: usize,
    pub input_buffer: String,
    pub composing: bool,
    pub terminal_width: u16,
    pub terminal_height: u16,
    pub should_quit: bool,
}

impl App {
    pub fn new(username: String, width: u16, height: u16) -> Self {
        Self {
            username,
            active_tab: Tab::Board,
            posts: Vec::new(),
            online_users: Vec::new(),
            scroll_offset: 0,
            input_buffer: String::new(),
            composing: false,
            terminal_width: width,
            terminal_height: height,
            should_quit: false,
        }
    }

    pub fn update(&mut self, msg: Message) -> Option<Effect> {
        match msg {
            Message::Tab => {
                self.active_tab = match self.active_tab {
                    Tab::Board => Tab::Users,
                    Tab::Users => Tab::Help,
                    Tab::Help => Tab::Board,
                };
                None
            }
            Message::ArrowUp => {
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
                None
            }
            Message::ArrowDown => {
                if self.scroll_offset < self.posts.len().saturating_sub(1) {
                    self.scroll_offset += 1;
                }
                None
            }
            Message::Key(c) => {
                if self.composing {
                    self.input_buffer.push(c);
                    None
                } else {
                    match c {
                        'n' if self.active_tab == Tab::Board => {
                            self.composing = true;
                            self.input_buffer.clear();
                            None
                        }
                        'q' => Some(Effect::Quit),
                        _ => None,
                    }
                }
            }
            Message::Backspace => {
                if self.composing {
                    self.input_buffer.pop();
                }
                None
            }
            Message::Enter => {
                if self.composing && !self.input_buffer.is_empty() {
                    let content = self.input_buffer.drain(..).collect();
                    self.composing = false;
                    Some(Effect::SubmitPost(content))
                } else {
                    None
                }
            }
            Message::Escape => {
                if self.composing {
                    self.composing = false;
                    self.input_buffer.clear();
                    None
                } else {
                    Some(Effect::Quit)
                }
            }
            Message::Resize(w, h) => {
                self.terminal_width = w;
                self.terminal_height = h;
                None
            }
            Message::Quit => Some(Effect::Quit),
        }
    }

    pub fn refresh_from_state(&mut self, state: &SharedState) {
        if let Ok(posts) = state.get_posts(100) {
            self.posts = posts;
        }
        self.online_users = state.online_user_list();
    }
}
