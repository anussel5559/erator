use std::io;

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

struct App {
    input: String,
    history: Vec<String>,
    modal: Option<String>,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            input: String::new(),
            history: load_history(),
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
        self.modal = Some(result);
        self.input.clear();
    }

    fn clear(&mut self) {
        let _ = clear_history();
        self.history.clear();
    }

    fn dismiss_modal(&mut self) {
        self.modal = None;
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
    let input = Paragraph::new(app.input.as_str())
        .block(Block::default().borders(Borders::ALL).title("Input"));
    frame.render_widget(input, chunks[0]);

    // Cursor (only show when no modal)
    if app.modal.is_none() {
        frame.set_cursor_position((chunks[0].x + app.input.len() as u16 + 1, chunks[0].y + 1));
    }

    // History
    let items: Vec<ListItem> = app
        .history
        .iter()
        .rev()
        .map(|s| ListItem::new(s.as_str()))
        .collect();
    let history = List::new(items).block(Block::default().borders(Borders::ALL).title("History"));
    frame.render_widget(history, chunks[1]);

    // Help
    let help = Paragraph::new("Enter: submit | Ctrl+D: clear history | Esc/Ctrl+C: quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(help, chunks[2]);

    // Modal
    if let Some(result) = &app.modal {
        let area = centered_rect(50, 7, frame.area());
        frame.render_widget(Clear, area);
        let modal = Paragraph::new(vec![
            Line::from(result.as_str()).style(Style::default().fg(Color::Green).bold()),
            Line::from(""),
            Line::from("Press any key to dismiss").style(Style::default().fg(Color::DarkGray)),
        ])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Result")
                .border_style(Style::default().fg(Color::Green)),
        );
        frame.render_widget(modal, area);
    }
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let popup_width = area.width * percent_x / 100;
    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    Rect::new(area.x + x, area.y + y, popup_width, height)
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

            match key.code {
                KeyCode::Esc => app.should_quit = true,
                KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                    app.should_quit = true
                }
                KeyCode::Char('d') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                    app.clear()
                }
                KeyCode::Enter => app.submit(),
                KeyCode::Backspace => {
                    app.input.pop();
                }
                KeyCode::Char(c) => app.input.push(c),
                _ => {}
            }
        }
    }
    Ok(())
}
