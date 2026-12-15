use std::{error::Error, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Options {
    pub demo: String,
    pub renderer: String,
    pub topology: String,
    pub capture_once: bool,
    pub blur_experiment: bool,
    pub probe_window_transitions: bool,
    pub dock_animation: String,
    pub report_dir: PathBuf,
    pub duration_seconds: u64,
}

impl Options {
    pub fn parse() -> Result<Self, Box<dyn Error>> {
        Self::parse_from(std::env::args().skip(1))
    }

    fn parse_from<I>(args: I) -> Result<Self, Box<dyn Error>>
    where
        I: IntoIterator<Item = String>,
    {
        let mut result = Self {
            demo: "dock".into(),
            renderer: env!("POC_RENDERER").into(),
            topology: "grouped".into(),
            capture_once: false,
            blur_experiment: false,
            probe_window_transitions: false,
            dock_animation: "size".into(),
            report_dir: PathBuf::from("reports"),
            duration_seconds: 0,
        };
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let (key, inline) = arg
                .split_once('=')
                .map_or((arg.as_str(), None), |(k, v)| (k, Some(v.to_owned())));
            match key {
                "--demo" => {
                    result.demo = inline
                        .or_else(|| args.next())
                        .ok_or("--demo needs a value")?
                }
                "--renderer" => {
                    result.renderer = inline
                        .or_else(|| args.next())
                        .ok_or("--renderer needs a value")?
                }
                "--topology" => {
                    result.topology = inline
                        .or_else(|| args.next())
                        .ok_or("--topology needs a value")?
                }
                "--report-dir" => {
                    result.report_dir = inline
                        .or_else(|| args.next())
                        .ok_or("--report-dir needs a value")?
                        .into()
                }
                "--duration-seconds" => {
                    result.duration_seconds = inline
                        .or_else(|| args.next())
                        .ok_or("--duration-seconds needs a value")?
                        .parse()?
                }
                "--capture-once" => result.capture_once = true,
                "--blur-experiment" => result.blur_experiment = true,
                "--probe-window-transitions" => result.probe_window_transitions = true,
                "--dock-animation" => {
                    result.dock_animation = inline
                        .or_else(|| args.next())
                        .ok_or("--dock-animation needs a value")?;
                }
                "--help" | "-h" => {
                    println!(
                        "--demo <idle|media|notification|controls|dock-hover|all|interactive|settings|soak> --renderer <software|skia-software|skia|femtovg> --topology <separate|grouped> --dock-animation <size|transform> --capture-once --blur-experiment --probe-window-transitions --report-dir <path> --duration-seconds <n>"
                    );
                    std::process::exit(0)
                }
                _ => return Err(format!("unknown option: {arg}").into()),
            }
        }
        if ![
            "idle",
            "media",
            "notification",
            "controls",
            "audio-switch",
            "dock-hover",
            "gaming",
            "display-migration",
            "settings",
            "interactive",
            "all",
            "soak",
            "dock",
            "orb",
            "island",
            "hub",
        ]
        .contains(&result.demo.as_str())
        {
            return Err(format!("unsupported demo state: {}", result.demo).into());
        }
        if !["separate", "grouped"].contains(&result.topology.as_str()) {
            return Err(format!("unsupported topology: {}", result.topology).into());
        }
        if crate::logic::renderer_feature(&result.renderer).is_none() {
            return Err(format!("unsupported renderer: {}", result.renderer).into());
        }
        if !["size", "transform"].contains(&result.dock_animation.as_str()) {
            return Err(
                format!("unsupported Dock animation mode: {}", result.dock_animation).into(),
            );
        }
        if result.demo == "interactive" && result.duration_seconds != 0 {
            return Err(
                "interactive mode must not set a duration; it remains open until closed".into(),
            );
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Result<Options, Box<dyn Error>> {
        Options::parse_from(values.iter().map(|value| (*value).to_owned()))
    }

    #[test]
    fn parses_equals_and_separate_value_forms() {
        let options = args(&[
            "--demo=dock-hover",
            "--renderer",
            "software",
            "--topology=separate",
            "--duration-seconds=30",
            "--capture-once",
        ])
        .unwrap();
        assert_eq!(options.demo, "dock-hover");
        assert_eq!(options.renderer, "software");
        assert_eq!(options.topology, "separate");
        assert_eq!(options.duration_seconds, 30);
        assert!(options.capture_once);
    }

    #[test]
    fn rejects_unknown_and_missing_values() {
        assert!(args(&["--mystery"]).is_err());
        assert!(args(&["--demo"]).is_err());
        assert!(args(&["--demo=not-a-state"]).is_err());
    }

    #[test]
    fn rejects_invalid_topology_duration_and_renderer() {
        assert!(args(&["--topology=other"]).is_err());
        assert!(args(&["--duration-seconds=NaN"]).is_err());
        assert!(args(&["--renderer=missing"]).is_err());
    }

    #[test]
    fn interactive_mode_has_no_automatic_timeout() {
        let options = args(&["--demo=interactive", "--probe-window-transitions"]).unwrap();
        assert_eq!(options.demo, "interactive");
        assert_eq!(options.duration_seconds, 0);
        assert!(options.probe_window_transitions);
        assert!(args(&["--demo=interactive", "--duration-seconds=60"]).is_err());
    }
}
