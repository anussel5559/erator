use std::io;

use arboard::Clipboard;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use erator::{add_to_history, clear_history, erate, load_history};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
};

#[derive(PartialEq)]
enum Focus {
    Input,
    History,
}

struct App {
    input: String,
    history: Vec<String>,
    history_selected: usize,
    focus: Focus,
    modal: Option<String>,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            input: String::new(),
            history: load_history(),
            history_selected: 0,
            focus: Focus::Input,
            modal: None,
            should_quit: false,
        }
    }

    fn submit(&mut self) {
        if self.input.is_empty() {
            return;
        }
        let result = erate(&self.input);
        let entry = format!("{} -> {}", self.input, result);
        let _ = add_to_history(&self.input, &result);
        self.history.push(entry);
        if let Ok(mut clipboard) = Clipboard::new() {
            let _ = clipboard.set_text(result.clone());
        }
        self.modal = Some(result);
        self.input.clear();
        self.history_selected = 0;
    }

    fn clear(&mut self) {
        let _ = clear_history();
        self.history.clear();
        self.history_selected = 0;
    }

    fn dismiss_modal(&mut self) {
        self.modal = None;
    }

    fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Input => Focus::History,
            Focus::History => Focus::Input,
        };
    }

    fn history_up(&mut self) {
        if self.history_selected > 0 {
            self.history_selected -= 1;
        }
    }

    fn history_down(&mut self) {
        if !self.history.is_empty() && self.history_selected < self.history.len() - 1 {
            self.history_selected += 1;
        }
    }

    fn copy_selected(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let idx = self.history.len() - 1 - self.history_selected;
        if let Some(entry) = self.history.get(idx) {
            if let Some(result) = entry.split(" -> ").nth(1) {
                if let Ok(mut clipboard) = Clipboard::new() {
                    let _ = clipboard.set_text(result.to_string());
                    self.modal = Some(format!("Copied: {}", result));
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut app = App::new();

    while !app.should_quit {
        terminal.draw(|frame| ui(frame, &app))?;
        handle_events(&mut app)?;
    }

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

fn ui(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    // Input box
    let input_style = if app.focus == Focus::Input {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };
    let input = Paragraph::new(app.input.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Input")
            .border_style(input_style),
    );
    frame.render_widget(input, chunks[0]);

    // Cursor (only show when focused on input and no modal)
    if app.focus == Focus::Input && app.modal.is_none() {
        frame.set_cursor_position((chunks[0].x + app.input.len() as u16 + 1, chunks[0].y + 1));
    }

    // History
    let history_style = if app.focus == Focus::History {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };
    let items: Vec<ListItem> = app
        .history
        .iter()
        .rev()
        .enumerate()
        .map(|(i, s)| {
            let style = if app.focus == Focus::History && i == app.history_selected {
                Style::default().bg(Color::DarkGray).fg(Color::White)
            } else {
                Style::default()
            };
            ListItem::new(s.as_str()).style(style)
        })
        .collect();
    let history = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title("History")
            .border_style(history_style),
    );
    frame.render_widget(history, chunks[1]);

    // Help
    let help_text = match app.focus {
        Focus::Input => "Enter: submit | Tab: history | Ctrl+D: clear | Esc: quit",
        Focus::History => "Enter: copy | Tab: input | Up/Down: navigate | Esc: quit",
    };
    let help = Paragraph::new(help_text).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(help, chunks[2]);

    // Modal
    if let Some(result) = &app.modal {
        let width = result.len() as u16 + 4;
        let area = centered_rect(width, 3, frame.area());
        frame.render_widget(Clear, area);
        let modal = Paragraph::new(result.as_str())
            .style(Style::default().fg(Color::Green).bold())
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Green)),
            );
        frame.render_widget(modal, area);
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    Rect::new(area.x + x, area.y + y, width, height)
}

fn handle_events(app: &mut App) -> io::Result<()> {
    if event::poll(std::time::Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                return Ok(());
            }

            // If modal is open, any key dismisses it
            if app.modal.is_some() {
                app.dismiss_modal();
                return Ok(());
            }

            match app.focus {
                Focus::Input => match key.code {
                    KeyCode::Esc => app.should_quit = true,
                    KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        app.should_quit = true
                    }
                    KeyCode::Char('d') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        app.clear()
                    }
                    KeyCode::Tab => app.toggle_focus(),
                    KeyCode::Enter => app.submit(),
                    KeyCode::Backspace => {
                        app.input.pop();
                    }
                    KeyCode::Char(c) => app.input.push(c),
                    _ => {}
                },
                Focus::History => match key.code {
                    KeyCode::Esc => app.should_quit = true,
                    KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        app.should_quit = true
                    }
                    KeyCode::Tab => app.toggle_focus(),
                    KeyCode::Up => app.history_up(),
                    KeyCode::Down => app.history_down(),
                    KeyCode::Enter => app.copy_selected(),
                    _ => {}
                },
            }
        }
    }
    Ok(())
}
