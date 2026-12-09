mod app;
mod icons;
mod ui;

use anyhow::Result;
use app::{App, Hit, Step};
use ratatui::crossterm;
use crossterm::event::{self, Event as CEvent, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use std::time::Duration;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--ascii") {
        icons::set_ascii(true);
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("twin-tui {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let mut terminal = ratatui::init();
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
    let mut app = App::new();
    let res = run(&mut terminal, &mut app);
    let _ = crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture);
    ratatui::restore();
    res
}

/// Leave the TUI, run a command with the real terminal (so sudo and pacman can prompt), come back.
fn run_interactive(terminal: &mut ratatui::DefaultTerminal, app: &mut App, argv: &[String]) -> Result<()> {
    let _ = crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture);
    ratatui::restore();
    println!("\n  twin: running  {}\n", argv.join(" "));
    let status = std::process::Command::new(&argv[0]).args(&argv[1..]).status();
    let ok = status.as_ref().map(|s| s.success()).unwrap_or(false);
    println!("\n  {}  press Enter to return to Twin", if ok { "done." } else { "that did not finish cleanly." });
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    *terminal = ratatui::init();
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
    if !ok {
        app.error = Some(format!("{} failed", argv.join(" ")));
    }
    app.diagnose();
    Ok(())
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> Result<()> {
    loop {
        app.pump();
        if let Some(argv) = app.pending_fix.take() {
            run_interactive(terminal, app, &argv)?;
            continue;
        }
        terminal.draw(|f| ui::draw(f, app))?;
        if app.quit {
            return Ok(());
        }
        if !event::poll(Duration::from_millis(50))? {
            continue;
        }
        match event::read()? {
            CEvent::Key(k) if k.kind == KeyEventKind::Press => {
                if app.code.is_some() {
                    match k.code {
                        KeyCode::Char('y') | KeyCode::Enter => app.answer(true),
                        KeyCode::Char('n') | KeyCode::Esc => app.answer(false),
                        _ => {}
                    }
                    continue;
                }
                match (k.code, k.modifiers) {
                    (KeyCode::Char('q'), _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => app.quit = true,
                    (KeyCode::Esc, _) => {
                        app.error = None;
                        app.notice = None;
                    }
                    (KeyCode::Enter, _) => app.primary(),
                    (KeyCode::Char('b'), _) | (KeyCode::Left, _) => app.back(),
                    (KeyCode::Char('c'), _) | (KeyCode::Right, _) => app.next(),
                    (KeyCode::Char('r'), _) => match app.step {
                        Step::Connect => {
                            app.paired = None;
                            app.discover();
                        }
                        Step::Diagnose => app.diagnose(),
                        Step::Choose => app.inventory(),
                        _ => {}
                    },
                    (KeyCode::Char('f'), _) if app.step == Step::Diagnose => app.fix_focused(),
                    (KeyCode::Char('s'), _) if app.step == Step::Done => app.toggle_schedule(),
                    (KeyCode::Char('a'), _) if app.step == Step::Choose => {
                        let on = !app.all_selected();
                        app.select_all(on);
                    }
                    (KeyCode::Char(' '), _) if app.step == Step::Choose => app.toggle_item(app.focus),
                    (KeyCode::Char('m'), _) if app.step == Step::Choose => {
                        if let Some(it) = app.items.get(app.focus).cloned() {
                            if it.id == "git" {
                                for m in &it.members {
                                    if !app.autocommit.remove(&m.id) {
                                        app.autocommit.insert(m.id.clone());
                                    }
                                }
                            }
                        }
                    }
                    (KeyCode::Down, _) | (KeyCode::Char('j'), _) | (KeyCode::Tab, _) => {
                        let n = app.focus_len();
                        if n > 0 {
                            app.focus = (app.focus + 1) % n;
                        }
                    }
                    (KeyCode::Up, _) | (KeyCode::Char('k'), _) | (KeyCode::BackTab, _) => {
                        let n = app.focus_len();
                        if n > 0 {
                            app.focus = (app.focus + n - 1) % n;
                        }
                    }
                    _ => {}
                }
            }
            CEvent::Mouse(m) => {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    if app.code.is_some() {
                        continue;
                    }
                    match app.hit(m.column, m.row) {
                        // Click a step you have already reached to jump back to it.
                        Some(Hit::Step(i)) => {
                            if let Some(s) = Step::ALL.get(i) {
                                if *s <= app.step && !app.busy {
                                    app.step = *s;
                                    app.focus = 0;
                                }
                            }
                        }
                        Some(Hit::Peer(i)) if !app.busy => {
                            app.focus = i;
                            app.pair(i);
                        }
                        Some(Hit::Item(i)) => {
                            app.focus = i;
                            app.toggle_item(i);
                        }
                        Some(Hit::Member(i, mi)) => {
                            app.focus = i;
                            if let Some(it) = app.items.get(i) {
                                if let Some(mem) = it.members.get(mi) {
                                    let (a, b) = (it.id.clone(), mem.id.clone());
                                    app.toggle_member(&a, &b);
                                }
                            }
                        }
                        Some(Hit::Primary) => app.primary(),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}
