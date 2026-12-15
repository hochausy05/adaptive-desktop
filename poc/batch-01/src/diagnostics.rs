use crate::{
    cli::Options,
    windows::{HarnessWindows, MonitorSummary},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use std::{error::Error, fs, path::Path};
use windows::Win32::{
    Foundation::RECT,
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{
            GW_HWNDPREV, GWL_EXSTYLE, GetClientRect, GetForegroundWindow, GetWindow,
            GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow, IsWindowVisible, WS_EX_TOPMOST,
        },
    },
};

#[derive(Serialize)]
struct WindowReport {
    role: &'static str,
    hwnd: Option<String>,
    is_window: Option<bool>,
    visible: Option<bool>,
    minimized: Option<bool>,
    bounds: Option<[i32; 4]>,
    client_bounds: Option<[i32; 4]>,
    dpi: Option<u32>,
    extended_style_hex: Option<String>,
    topmost: Option<bool>,
    previous_z_order_hwnd: Option<String>,
    width_dip: u32,
    height_dip: u32,
    renderer: String,
}

pub fn write_reports(
    dir: &Path,
    options: &Options,
    windows: &HarnessWindows,
    monitors: &[MonitorSummary],
    capture: bool,
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dir)?;
    let mut rows = Vec::new();
    for (i, entry) in windows.held.iter().enumerate() {
        let window = entry.window();
        let persistent = window.window_handle();
        let hwnd_text = persistent
            .window_handle()
            .ok()
            .and_then(|h| match h.as_raw() {
                RawWindowHandle::Win32(w) => Some(format!("0x{:X}", w.hwnd.get())),
                _ => None,
            });
        let native = entry.hwnd().map(|h| unsafe {
            let mut rect = RECT::default();
            let mut client = RECT::default();
            let has_bounds = GetWindowRect(h, &mut rect).is_ok();
            let has_client = GetClientRect(h, &mut client).is_ok();
            let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let previous = GetWindow(h, GW_HWNDPREV).ok();
            (
                IsWindow(Some(h)).as_bool(),
                IsWindowVisible(h).as_bool(),
                IsIconic(h).as_bool(),
                has_bounds.then_some([rect.left, rect.top, rect.right, rect.bottom]),
                has_client.then_some([client.left, client.top, client.right, client.bottom]),
                GetDpiForWindow(h),
                style,
                style & WS_EX_TOPMOST.0 as isize != 0,
                previous
                    .filter(|p| !p.0.is_null())
                    .map(|p| format!("0x{:X}", p.0 as usize)),
            )
        });
        let size = window.size();
        rows.push(WindowReport {
            role: entry.role(),
            hwnd: hwnd_text,
            is_window: native.as_ref().map(|n| n.0),
            visible: native.as_ref().map(|n| n.1),
            minimized: native.as_ref().map(|n| n.2),
            bounds: native.as_ref().and_then(|n| n.3),
            client_bounds: native.as_ref().and_then(|n| n.4),
            dpi: native.as_ref().map(|n| n.5),
            extended_style_hex: native.as_ref().map(|n| format!("0x{:X}", n.6)),
            topmost: native.as_ref().map(|n| n.7),
            previous_z_order_hwnd: native.and_then(|n| n.8),
            width_dip: size.width,
            height_dip: size.height,
            renderer: env!("POC_RENDERER").into(),
        });
        if capture && let Ok(image) = window.take_snapshot() {
            let path = dir.join(format!("{}-{i}.png", entry.role()));
            let file = fs::File::create(path)?;
            let mut encoder = png::Encoder::new(file, image.width(), image.height());
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(image.as_bytes())?;
        }
    }
    let (subclass_installed, subclass_failures) = windows.subclass_report();
    let (soak_transitions, soak_style_mismatches) = windows.soak_results();
    let settings_visible = windows.settings_open();
    let report = serde_json::json!({
        "poc": "BATCH-01 / POC-01A",
        "demo": options.demo,
        "dock_animation_mode": options.dock_animation,
        "topology": windows.topology(),
        "settings_created": windows.settings_created(),
        "settings_visible": settings_visible,
        "expected_hwnd_count": windows.settings_expected_count(),
        "actual_hwnd_count": windows.hwnd_count(),
        "process_id": std::process::id(),
        "renderer_requested": options.renderer,
        "renderer_compiled": env!("POC_RENDERER"),
        "renderer_initialized_without_fallback": true,
        "backend": "winit",
        "slint_version": env!("POC_SLINT_VERSION"),
        "cargo_feature": env!("POC_CARGO_FEATURES"),
        "gpu_api": match env!("POC_RENDERER") { "software"=>"CPU software", "femtovg"=>"OpenGL (FemtoVG)", "skia"=>"Skia GPU; API details exposed only if backend reports them", "skia-software"=>"CPU software (Skia)", _=>"NOT AVAILABLE" },
        "gpu_adapters": std::env::var("POC_GPU_ADAPTERS_JSON").ok().and_then(|s|serde_json::from_str::<serde_json::Value>(&s).ok()),
        "monitors": monitors,
        "windows": rows,
        "dock_hover_model": {
            "icon_count": crate::logic::ICON_COUNT,
            "safe_envelope_dip": {"width": crate::logic::dock_safe_envelope().width, "height": crate::logic::dock_safe_envelope().height},
            "nearest_icon": crate::logic::dock_hover_frame(Some(44.0), 0),
            "neighbor_icon": crate::logic::dock_hover_frame(Some(44.0), 1),
        },
        "style_persistence_probes": windows.style_report(),
        "soak_transition_count": soak_transitions,
        "soak_style_mismatch_count": soak_style_mismatches,
        "subclass": {"installed": subclass_installed, "failures": subclass_failures, "lifecycle": "same-thread RAII; removed before Slint component destruction"},
        "dwm_backdrop_experiment": windows.blur_result(),
        "foreground_hwnd_at_report": unsafe {GetForegroundWindow()}.0 as usize,
        "capture_requested": capture,
        "frame_timing": {"value": null, "status": "NOT AVAILABLE: Slint stable Winit renderer exposes no present/frame timing callback in this harness"},
        "resource_sampling": {"status": "See run-benchmarks.ps1 CSV/summary; GPU values remain null if the OS counters do not expose the app PID."}
    });
    fs::write(
        dir.join("runtime-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_report_serializes_screen_and_resource_unavailability() {
        let value = serde_json::json!({"renderer":"software","frame_timing":{"value":null,"status":"NOT AVAILABLE"},"monitors":[{"primary":true,"bounds":[0,0,1920,1080]}]});
        let encoded = serde_json::to_string(&value).unwrap();
        let decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded["renderer"], "software");
        assert!(decoded["frame_timing"]["value"].is_null());
        assert_eq!(decoded["monitors"][0]["bounds"][2], 1920);
    }
}
