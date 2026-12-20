use newtui_catalog::{
    fixtures::{TickClock, ENTRIES},
    options::{Options, HELP},
    Catalog,
};
use ratatui::crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyEventKind, MouseButton, MouseEventKind,
    },
    execute,
};
use std::io;
use std::time::Instant;

#[derive(Default)]
struct LiveInput(bool);

impl LiveInput {
    fn update(&mut self, enabled: bool) -> io::Result<()> {
        if self.0 != enabled {
            if enabled {
                self.0 = true;
                execute!(io::stdout(), EnableBracketedPaste, EnableMouseCapture)?;
            } else {
                execute!(io::stdout(), DisableMouseCapture, DisableBracketedPaste)?;
            }
            self.0 = enabled;
        }
        Ok(())
    }
}

impl Drop for LiveInput {
    fn drop(&mut self) {
        let _ = self.update(false);
    }
}

fn main() -> io::Result<()> {
    let options = match Options::parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\nUse --help for available options.");
            std::process::exit(2);
        }
    };
    if options.help {
        print!("{HELP}");
        return Ok(());
    }
    if options.list {
        for entry in ENTRIES {
            println!("{}", entry.id);
        }
        println!("live_session\ndeployment\neditor");
        return Ok(());
    }
    let mut catalog = Catalog::new(options);
    let mut terminal = ratatui::init();
    let mut clock = TickClock::new(Instant::now());
    let mut dirty = true;
    let mut modes = LiveInput::default();
    let result = (|| loop {
        dirty |= catalog.advance(clock.take_due(Instant::now()));
        if dirty {
            modes.update(catalog.wants_live_input())?;
            terminal.draw(|frame| catalog.render(frame))?;
            dirty = false;
        }
        if event::poll(clock.timeout(Instant::now()))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if catalog.handle(key) {
                        return Ok(());
                    }
                    dirty = true;
                }
                Event::Mouse(mouse)
                    if matches!(
                        mouse.kind,
                        MouseEventKind::Down(MouseButton::Left)
                            | MouseEventKind::ScrollUp
                            | MouseEventKind::ScrollDown
                    ) =>
                {
                    if catalog.mouse(mouse) {
                        return Ok(());
                    }
                    dirty = true;
                }
                Event::Paste(text) => dirty |= catalog.paste(&text),
                Event::Resize(_, _) => dirty = true,
                _ => {}
            }
        }
    })();
    drop(modes);
    ratatui::restore();
    result
}
