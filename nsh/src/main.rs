//! Opens Aymur on this machine (`cargo run`).

#[cfg(target_os = "linux")]
fn main() -> impl std::process::Termination {
    use nsh_platform_linux as platform;
    use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGTSTP};

    env_logger::init();
    match signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP, SIGQUIT, SIGTSTP]) {
        Ok(mut signals) => drop(std::thread::spawn(move || {
            // Stopping (Ctrl-Z) would leave a write half done, so it is ignored.
            if signals.forever().any(|signal| signal != SIGTSTP) {
                let _turn = aymur_core::device::hold();
                std::process::exit(0);
            }
        })),
        Err(error) => log::error!("signals are not handled: {error}"),
    }
    let code = platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<aymur::App>()),
        platform::AppOptions {
            title: "Aymur".to_owned(),
            app_id: "dev.hades.aymur".to_owned(),
            size: (1100, 720),
            ..Default::default()
        },
    );
    // The window may be closed during a write: it ends before the program does.
    std::mem::forget(aymur_core::device::hold());
    code
}

#[cfg(not(target_os = "linux"))]
compile_error!("Aymur runs on Linux for now.");
