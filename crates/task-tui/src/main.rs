use ratatui::{DefaultTerminal, Frame};

mod app;
mod errors;
mod tui;

use app::{App, UserConfig};

fn main() -> color_eyre::Result<()> {
    errors::install_hooks()?;
    let mut terminal = tui::init()?;
    let user_config: UserConfig =
        confy::load("tomato", "config").expect("Error when loading the config file");
    App::new(&user_config).run(&mut terminal)?;
    tui::restore()?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}

pub fn run(&mut self, terminal: &mut tui::Tui) -> color_eyre::Result<()> {
    while !self.exit {
        terminal.draw(|frame| {
            self.render_layout(frame);
        })?;

        if event::poll(Duration::from_millis(100))? {
            let event = event::read()?;
            self.handle_events(event);
        }
    }
    Ok(())
}
