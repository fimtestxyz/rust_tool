use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table},
};
use std::{
    io,
    time::{Duration, Instant},
};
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
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Body
            Constraint::Length(1), // Footer
        ])
        .split(f.size());

    render_header(f, chunks[0]);
    render_footer(f, chunks[2]);

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(35), // Metrics
            Constraint::Percentage(65), // Processes
        ])
        .split(chunks[1]);

    render_metrics(f, body_chunks[0], sys);
    render_processes(f, body_chunks[1], sys);
}

fn render_header(f: &mut Frame, area: Rect) {
    let title = Line::from(vec![
        Span::styled(
            " 󱄔  ",
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "DEVKIT-RS ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "DASHBOARD ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::DIM),
        ),
    ]);

    let header = Paragraph::new(title).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta)),
    );
    f.render_widget(header, area);
}

fn render_footer(f: &mut Frame, area: Rect) {
    let keys = Line::from(vec![
        Span::styled(
            " [Q]",
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Quit ", Style::default().fg(Color::White)),
        Span::styled(
            " [R]",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Refresh ", Style::default().fg(Color::White)),
    ]);
    f.render_widget(Paragraph::new(keys), area);
}

fn render_metrics(f: &mut Frame, area: Rect, sys: &mut System) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // CPU
            Constraint::Length(4), // RAM
            Constraint::Min(0),    // Info
        ])
        .split(area);

    // CPU Gauge
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let cpu_label = format!("   CPU Usage: {:.1}% ", cpu_usage);
    let cpu_gauge = Gauge::default()
        .block(
            Block::default()
                .title(cpu_label)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .gauge_style(
            Style::default()
                .fg(Color::Cyan)
                .bg(Color::Black)
                .add_modifier(Modifier::ITALIC),
        )
        .percent(cpu_usage as u16);
    f.render_widget(cpu_gauge, chunks[0]);

    // RAM Gauge
    let total_mem = sys.total_memory() as f64;
    let used_mem = sys.used_memory() as f64;
    let mem_percent = (used_mem / total_mem * 100.0) as u16;
    let mem_label = format!(
        "   Memory: {}/{} MB ",
        (used_mem / 1024.0 / 1024.0) as u64,
        (total_mem / 1024.0 / 1024.0) as u64
    );
    let mem_gauge = Gauge::default()
        .block(
            Block::default()
                .title(mem_label)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::LightGreen)),
        )
        .gauge_style(Style::default().fg(Color::LightGreen).bg(Color::Black))
        .percent(mem_percent);
    f.render_widget(mem_gauge, chunks[1]);

    // Additional Info
    let info_text = vec![Line::from(vec![
        Span::styled("  ", Style::default().fg(Color::Magenta)),
        Span::raw(format!(" CPU Cores: {}", sys.cpus().len())),
    ])];
    let info = Paragraph::new(info_text).block(
        Block::default()
            .title(" System Info ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::White)),
    );
    f.render_widget(info, chunks[2]);
}

fn render_processes(f: &mut Frame, area: Rect, sys: &mut System) {
    let mut processes: Vec<_> = sys.processes().values().collect();
    processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap());

    let header_cells = ["PID", "Name", "CPU%", "MEM%"].iter().map(|h| {
        Cell::from(*h).style(
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )
    });
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = processes.iter().take(20).map(|p| {
        let cpu = p.cpu_usage();
        let style = if cpu > 10.0 {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::White)
        };

        let mem_mb = p.memory() / 1024 / 1024;
        Row::new(vec![
            Cell::from(p.pid().to_string()),
            Cell::from(p.name().to_string()),
            Cell::from(format!("{:.1}%", cpu)),
            Cell::from(format!("{} MB", mem_mb)),
        ])
        .style(style)
    });

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(15),
            Constraint::Percentage(45),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .title(" 󰈝  Top Processes ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(table, area);
}
