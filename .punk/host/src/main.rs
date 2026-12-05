fn main() -> std::io::Result<()> {
    let folder = match std::env::args_os().nth(1) {
        Some(path) => std::path::PathBuf::from(path),
        None => std::env::current_dir()?,
    };
    let folder = ambit_caps_dir_native::NativeDir::open(folder)?;
    let app = aoc::init(folder, ambit_caps_native::StdClock::new());
    ambit_tui_native::run(app, Default::default())?;
    Ok(())
}
