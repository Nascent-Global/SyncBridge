mod app;
mod job;
mod tools;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| app::App::default().run(terminal))
}
