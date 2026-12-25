use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Gauge, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::job::{Job, dragged_path};
use crate::tools::{Kind, TOOLS};

const VIOLET: Color = Color::Rgb(0x9B, 0x7B, 0xFF);

#[derive(Default)]
pub struct App {
    selected: usize,
    input: String,
    /// Pairing or a transfer. Dropping it stops it.
    job: Option<Job>,
    problem: Option<String>,
    quit: bool,
}

impl App {
    /// Catch up, draw, wait briefly for a key, repeat.
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.quit {
            if let Some(job) = &mut self.job {
                job.update();
            }
            terminal.draw(|frame| self.draw(frame))?;
            // Don't wait forever, because transfers move on without key presses. Then take every key
            // that's waiting, because pasting is a lot of keys at once.
            let mut patience = Duration::from_millis(50);
            while !self.quit && event::poll(patience)? {
                if let Event::Key(key) = event::read()?
                    && key.is_press()
                {
                    self.press(key);
                }
                patience = Duration::ZERO;
            }
        }
        Ok(())
    }

    fn press(&mut self, key: KeyEvent) {
        if let Some(job) = &mut self.job
            && job.is_asking
        {
            match key.code {
                KeyCode::Char('y' | 'Y') => return job.answer(true),
                KeyCode::Char('n' | 'N') => return job.answer(false),
                _ => {}
            }
        }
        if let Some(job) = &mut self.job
            && job.code.is_some()
            && key.code == KeyCode::Char('c')
            && key.modifiers.is_empty()
        {
            return job.copy_code();
        }
        match key.code {
            KeyCode::Esc => self.quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Up => self.select(self.selected + TOOLS.len() - 1),
            KeyCode::Down => self.select(self.selected + 1),
            KeyCode::Enter => self.start(),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Char(letter) => self.input.push(letter),
            _ => {}
        }
    }

    fn select(&mut self, index: usize) {
        self.selected = index % TOOLS.len();
        self.input.clear();
        self.job = None;
        self.problem = None;
    }

    fn start(&mut self) {
        // While connected, Enter sends what was typed instead of connecting again.
        if !self.input.is_empty()
            && let Some(job) = &mut self.job
            && job.send(dragged_path(&self.input))
        {
            self.input.clear();
            return;
        }
        let start: &dyn Fn() -> io::Result<Job> = match TOOLS[self.selected].kind {
            Kind::ShowCode => &Job::show_code,
            Kind::UseCode if !self.input.is_empty() => &|| Job::use_code(&self.input),
            Kind::BeFound => &Job::be_found,
            Kind::FindComputer => &Job::find_computer,
            Kind::LinkAsPhone => &Job::link_as_phone,
            Kind::LinkAsComputer => &Job::link_as_computer,
            Kind::UseCode | Kind::Text(_) => return,
        };
        // Stop the old one first, so it lets go of the port.
        self.job = None;
        match start() {
            Ok(job) => {
                self.job = Some(job);
                self.problem = None;
            }
            Err(error) => self.problem = Some(error.to_string()),
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let [main, help] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
        let [side, right] =
            Layout::horizontal([Constraint::Length(23), Constraint::Min(0)]).areas(main);
        let [input, result] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(right);
        let tool = &TOOLS[self.selected];

        let list = List::new(TOOLS.iter().map(|tool| tool.name))
            .block(Block::bordered().title(" SyncBridge ".fg(VIOLET).bold()))
            .highlight_style(VIOLET)
            .highlight_symbol("> ");
        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, side, &mut state);

        let typed = if self.input.is_empty() {
            Line::from(tool.hint).dim()
        } else {
            Line::from(self.input.as_str())
        };
        frame.render_widget(
            Paragraph::new(typed).block(Block::bordered().title(" Input ")),
            input,
        );

        let block = Block::bordered().title(" Result ");
        let inside = block.inner(result);
        frame.render_widget(block, result);
        match tool.kind {
            Kind::Text(run) => show(frame, inside, run(&self.input)),
            _ => self.draw_job(frame, inside),
        }

        frame.render_widget(
            Line::from(" Up/Down: choose   Type: input   Enter: start   Esc: quit").dim(),
            help,
        );
    }

    fn draw_job(&self, frame: &mut Frame, area: Rect) {
        let Some(job) = &self.job else {
            return show(frame, area, self.problem.clone().into_iter().collect());
        };
        if let Some(code) = &job.code {
            return show(
                frame,
                area,
                vec![job.status.clone(), String::new(), code.clone()],
            );
        }
        let [status, bar, log] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(0),
        ])
        .areas(area);

        let text = Line::from(job.status.as_str());
        let text = if job.is_asking {
            text.fg(VIOLET).bold()
        } else {
            text
        };
        frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), status);
        if let Some(progress) = job.progress {
            let [bar, _] = Layout::vertical([Constraint::Length(1); 2]).areas(bar);
            let gauge = Gauge::default()
                .ratio(progress.clamp(0., 1.))
                .gauge_style(VIOLET);
            frame.render_widget(gauge, bar);
        }
        // Newest first, so it's always visible.
        show(frame, log, job.log.iter().rev().cloned().collect());
    }
}

fn show(frame: &mut Frame, area: Rect, lines: Vec<String>) {
    let lines: Vec<Line> = lines.into_iter().map(Line::from).collect();
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}
