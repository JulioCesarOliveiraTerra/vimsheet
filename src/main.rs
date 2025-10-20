mod cell;
mod command;
mod editor;
mod file_io;
mod formula;
mod graph;
mod render;
mod sheet;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use editor::Editor;
use ratatui::{backend::CrosstermBackend, Terminal};
use render::Renderer;
use std::io;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse argumentos da linha de comando
    let args: Vec<String> = std::env::args().collect();
    let mut editor = Editor::new();

    if args.len() > 1 {
        let filename = &args[1];
        match editor.load(filename) {
            Ok(_) => {
                editor.message = format!("Arquivo carregado: {}", filename);
            }
            Err(e) => {
                editor.message = format!("Aviso: {}", e);
            }
        }
    }

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Loop principal
    let result = run(&mut terminal, &mut editor);

    // Restaura terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Erro: {}", err);
    }

    Ok(())
}

fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    editor: &mut Editor,
) -> io::Result<()> {
    loop {
        // Renderiza
        terminal.draw(|f| {
            Renderer::render(f, editor);
        })?;

        // Processa eventos
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // Ctrl+C para sair em qualquer modo
                if key.code == KeyCode::Char('c')
                    && key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                {
                    break;
                }

                editor.handle_key(key);

                if editor.should_quit {
                    break;
                }
            }
        }
    }

    Ok(())
}
