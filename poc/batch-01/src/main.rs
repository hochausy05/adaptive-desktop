mod cli;
mod diagnostics;
mod logic;
mod renderer;
mod windows;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = cli::Options::parse()?;
    renderer::select(&options.renderer)?;

    let windows = std::rc::Rc::new(windows::HarnessWindows::create(&options)?);
    let report_options = options.clone();
    let report_monitors = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    slint::Timer::single_shot(std::time::Duration::from_millis(250), {
        let report_dir = options.report_dir.clone();
        let capture = options.capture_once;
        let windows = windows.clone();
        let report_monitors = report_monitors.clone();
        let blur = options.blur_experiment;
        move || {
            let monitors = windows.position_using_monitor_bounds();
            windows.apply_styles_and_probe();
            windows.install_subclasses();
            windows.apply_dwm_backdrop_experiment(blur);
            let _ = diagnostics::write_reports(
                &report_dir,
                &report_options,
                &windows,
                &monitors,
                capture,
            );
            *report_monitors.borrow_mut() = monitors;
        }
    });

    let animation_timer = slint::Timer::default();
    if options.demo == "dock-hover" || options.demo == "soak" {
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
    let _ = diagnostics::write_reports(
        &options.report_dir,
        &options,
        &windows,
        &report_monitors.borrow(),
        options.capture_once,
    );
    Ok(())
}
