use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, List, ListItem},
    Frame, Terminal,
};
use std::{io, time::{Duration, Instant}};
use sysinfo::System;

pub async fn run_dashboard() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut sys = System::new_all();
    let tick_rate = Duration::from_millis(500);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui(f, &mut sys))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    break;
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            sys.refresh_all();
            last_tick = Instant::now();
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui(f: &mut Frame, sys: &mut System) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(f.size());

    // Header
    let header = Paragraph::new(" devkit-rs Dashboard | 'q' to quit ")
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, chunks[0]);

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(70),
        ])
        .split(chunks[1]);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(body_chunks[0]);

    // System Metrics Panel
    let total_mem = sys.total_memory() / 1024 / 1024;
    let used_mem = sys.used_memory() / 1024 / 1024;
    let metrics_text = format!(
        "Memory: {}/{} MB\n\nCPU Cores: {}\nAvg Usage: {:.1}%",
        used_mem, total_mem,
        sys.cpus().len(),
        sys.global_cpu_info().cpu_usage()
    );
    let metrics = Paragraph::new(metrics_text)
        .block(Block::default().title(" System Metrics ").borders(Borders::ALL));
    f.render_widget(metrics, left_chunks[0]);

    // Quick Stats / Info Panel
    let info = Paragraph::new("Press 'q' to exit\n\nMore features coming soon...")
        .block(Block::default().title(" Info ").borders(Borders::ALL));
    f.render_widget(info, left_chunks[1]);

    // Process List Panel
    let mut processes: Vec<_> = sys.processes().values().collect();
    processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap());
    
    let items: Vec<ListItem> = processes.iter().take(20).map(|p| {
        ListItem::new(format!("[{}] {} - {:.1}% CPU", p.pid(), p.name(), p.cpu_usage()))
    }).collect();

    let process_list = List::new(items)
        .block(Block::default().title(" Top Processes ").borders(Borders::ALL));
    f.render_widget(process_list, body_chunks[1]);
}
