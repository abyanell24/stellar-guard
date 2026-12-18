use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph, List, ListItem},
    Terminal, backend::CrosstermBackend,
};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io;
use crate::audit::{get_daily_spend, get_recent_logs};
use crate::policy::Policy;
use std::path::Path;

pub fn run_tui(policy_path: &Path, log_path: &Path) -> Result<(), io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = (|| -> Result<(), io::Error> {
        loop {
            let policy = Policy::load(policy_path).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            let daily_spend = get_daily_spend(log_path, &policy.agent_id);
            let logs = get_recent_logs(log_path, 20);

            terminal.draw(|f| {
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .margin(1)
                    .constraints([
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(10),
                    ].as_ref())
                    .split(f.size());

                let header = Paragraph::new(format!("Stellar-Guard | Agent: {} | Network: {}", policy.agent_id, policy.network))
                    .block(Block::default().borders(Borders::ALL).title("Status"));
                f.render_widget(header, chunks[0]);

                let stats = Paragraph::new(format!("Daily Spend: {:.2} / {:.2} XLM", daily_spend, policy.limits.daily_cap_xlm))
                    .block(Block::default().borders(Borders::ALL).title("Spend Stats"));
                f.render_widget(stats, chunks[1]);

                let items: Vec<ListItem> = logs.iter().map(|l| {
                    let status = if l.decision == "ALLOWED" { "✅" } else { "❌" };
                    ListItem::new(format!("{} [{}] {} XLM to {} ({})", status, l.timestamp.format("%H:%M:%S"), l.amount, l.destination, l.rail))
                }).collect();
                let list = List::new(items)
                    .block(Block::default().borders(Borders::ALL).title("Recent Decisions"));
                f.render_widget(list, chunks[2]);
            })?;

            if event::poll(std::time::Duration::from_millis(1000))? {
                if let Event::Key(key) = event::read()? {
                    if let KeyCode::Char('q') = key.code {
                        return Ok(());
                    }
                }
            }
        }
    })();

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}
