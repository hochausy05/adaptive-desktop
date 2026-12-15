mod cli;
mod diagnostics;
mod logic;
mod regions;
mod renderer;
mod windows;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = cli::Options::parse()?;
    let renderer_selection = renderer::select(&options.renderer)?;

    let windows = std::rc::Rc::new(windows::HarnessWindows::create(&options)?);
    let report_options = options.clone();
    let report_monitors = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    slint::Timer::single_shot(std::time::Duration::from_millis(250), {
        let report_dir = options.report_dir.clone();
        let capture = options.capture_once;
        let windows = windows.clone();
        let report_monitors = report_monitors.clone();
        let blur = options.blur_experiment;
        let renderer_selection = renderer_selection.clone();
        move || {
            let monitors = windows.position_using_monitor_bounds();
            if let Err(error) = windows.refresh_native_state() {
                eprintln!("native overlay setup: {error}");
            }
            if report_options.probe_window_transitions
                && let Err(error) = windows.probe_window_transitions()
            {
                eprintln!("window transition probe: {error}");
            }
            windows.apply_dwm_backdrop_experiment(blur);
            let _ = diagnostics::write_reports(
                &report_dir,
                &report_options,
                &renderer_selection,
                &windows,
                &monitors,
                capture,
            );
            *report_monitors.borrow_mut() = monitors;
        }
    });

    let animation_timer = slint::Timer::default();
    if options.demo == "soak" {
        let windows = windows.clone();
        let mut tick = 0_u64;
        animation_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(16),
            move || {
                tick = tick.wrapping_add(1);
                windows.tick_demo(tick);
            },
        );
    }

    if options.duration_seconds > 0 {
        slint::Timer::single_shot(
            std::time::Duration::from_secs(options.duration_seconds),
            move || {
                let _ = slint::quit_event_loop();
            },
        );
    }

    windows.show()?;
    slint::run_event_loop()?;
    drop(animation_timer);
    windows.shutdown_subclasses();
    let _ = diagnostics::write_reports(
        &options.report_dir,
        &options,
        &renderer_selection,
        &windows,
        &report_monitors.borrow(),
        options.capture_once,
    );
    Ok(())
}
