use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs, Wrap};
use ratatui::Frame;

use crate::app::{App, Tab};

pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(f.size());

    render_tabs(f, app, chunks[0]);

    match app.active_tab {
        Tab::Board => render_board(f, app, chunks[1]),
        Tab::Users => render_users(f, app, chunks[1]),
        Tab::Help => render_help(f, chunks[1]),
    }

    render_status_bar(f, app, chunks[2]);
}

fn render_tabs(f: &mut Frame, app: &App, area: Rect) {
    let titles = vec!["Board", "Users", "Help"];
    let selected = match app.active_tab {
        Tab::Board => 0,
        Tab::Users => 1,
        Tab::Help => 2,
    };
    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Ferrite Dashboard "),
        )
        .select(selected)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, area);
}

fn render_board(f: &mut Frame, app: &App, area: Rect) {
    if app.composing {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(3)])
            .split(area);

        render_post_list(f, app, chunks[0]);

        let input = Paragraph::new(app.input_buffer.as_str())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" New Post (Enter to submit, Esc to cancel) "),
            )
            .style(Style::default().fg(Color::Yellow));
        f.render_widget(input, chunks[1]);
    } else {
        render_post_list(f, app, area);
    }
}

fn render_post_list(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .posts
        .iter()
        .skip(app.scroll_offset)
        .map(|post| {
            let ts = post.timestamp.format("%m/%d %H:%M");
            let line = Line::from(vec![
                Span::styled(
                    format!("[{ts}] "),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("<{}> ", post.author),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(&post.content),
            ]);
            ListItem::new(line)
        })
        .collect();

    let post_count = app.posts.len();
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" Posts ({post_count}) — n: new, ↑↓: scroll ")),
    );
    f.render_widget(list, area);
}

fn render_users(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .online_users
        .iter()
        .map(|u| ListItem::new(format!("  {u}")))
        .collect();

    let count = app.online_users.len();
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" Online Users ({count}) ")),
    );
    f.render_widget(list, area);
}

fn render_help(f: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(Span::styled(
            r"  _____ _____ ____  ____  ___ _____ _____",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            r" |  ___| ____|  _ \|  _ \|_ _|_   _| ____|",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            r" | |_  |  _| | |_) | |_) || |  | | |  _|",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            r" |  _| | |___|  _ <|  _ < | |  | | | |___",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            r" |_|   |_____|_| \_\_| \_\___|  |_| |_____|",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("  Welcome to Ferrite Dashboard!"),
        Line::from(""),
        Line::from(Span::styled("  Keybindings:", Style::default().add_modifier(Modifier::BOLD))),
        Line::from("    Tab        Switch between tabs"),
        Line::from("    n          New post (on Board tab)"),
        Line::from("    Enter      Submit post"),
        Line::from("    Esc        Cancel composing / Quit"),
        Line::from("    q          Quit"),
        Line::from("    ↑ / ↓      Scroll posts"),
        Line::from(""),
        Line::from("  Connect via: ssh -p 2222 <username>@<host>"),
    ];

    let help = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Help "))
        .wrap(Wrap { trim: false });
    f.render_widget(help, area);
}

fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let status = Line::from(vec![
        Span::styled(
            format!(" {} ", app.username),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            " {} users online | Tab to switch | q to quit",
            app.online_users.len()
        )),
    ]);
    let bar = Paragraph::new(status).block(Block::default().borders(Borders::ALL));
    f.render_widget(bar, area);
}
