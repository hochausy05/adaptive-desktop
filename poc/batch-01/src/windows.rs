use crate::{
    DockWindow, HubWindow, IslandWindow, OrbWindow, SettingsWindow, TopHostWindow,
    cli::Options,
    logic::{dock_safe_envelope, expected_window_count},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use slint::ComponentHandle;
use std::{
    cell::{Cell, RefCell},
    error::Error,
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Dwm::{
            DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
            DwmSetWindowAttribute,
        },
        Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO},
        System::Threading::GetCurrentThreadId,
        UI::{
            HiDpi::GetDpiForWindow,
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::{GetWindowThreadProcessId, *},
        },
    },
    core::BOOL,
};

pub enum OwnedWindow {
    Dock(DockWindow),
    Orb(OrbWindow),
    Island(IslandWindow),
    Hub(HubWindow),
    Top(TopHostWindow),
    Settings(SettingsWindow),
}

impl OwnedWindow {
    pub fn window(&self) -> &slint::Window {
        match self {
            Self::Dock(v) => v.window(),
            Self::Orb(v) => v.window(),
            Self::Island(v) => v.window(),
            Self::Hub(v) => v.window(),
            Self::Top(v) => v.window(),
            Self::Settings(v) => v.window(),
        }
    }
    pub fn hwnd(&self) -> Option<HWND> {
        let persistent = self.window().window_handle();
        let handle = persistent.window_handle().ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(w) => Some(HWND(w.hwnd.get() as *mut _)),
            _ => None,
        }
    }
    pub fn is_settings(&self) -> bool {
        matches!(self, Self::Settings(_))
    }
    fn is_dock(&self) -> bool {
        matches!(self, Self::Dock(_))
    }
    pub fn role(&self) -> &'static str {
        match self {
            Self::Dock(_) => "dock",
            Self::Orb(_) => "orb",
            Self::Island(_) => "island",
            Self::Hub(_) => "hub",
            Self::Top(_) => "top-host",
            Self::Settings(_) => "settings",
        }
    }
    fn pointer_x(&self, value: f32) {
        if let Self::Dock(dock) = self {
            dock.set_pointer_x(value);
        }
    }
}

#[derive(Default, Serialize, Clone)]
pub struct SubclassStats {
    pub hwnd: String,
    pub installed: bool,
    pub install_error: Option<String>,
    pub interactive_nchittest: u64,
    pub transparent_nchittest: u64,
    pub mouse_activate: u64,
    pub mouse_clicks: u64,
    pub focus_preserved_clicks: u64,
    pub last_foreground_before: Option<String>,
    pub last_foreground_after: Option<String>,
}

struct SubclassState {
    interactive: Vec<RECT>,
    stats: SubclassStats,
}

unsafe extern "system" fn overlay_subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass_id: usize,
    ref_data: usize,
) -> LRESULT {
    let state = unsafe { &mut *(ref_data as *mut SubclassState) };
    if message == WM_MOUSEACTIVATE {
        state.stats.mouse_activate += 1;
        return LRESULT(MA_NOACTIVATE as isize);
    }
    if message == WM_NCHITTEST {
        let x = (lparam.0 as u16 as i16) as i32;
        let y = ((lparam.0 >> 16) as u16 as i16) as i32;
        let interactive = state
            .interactive
            .iter()
            .any(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom);
        if interactive {
            state.stats.interactive_nchittest += 1;
            return LRESULT(HTCLIENT as isize);
        }
        state.stats.transparent_nchittest += 1;
        return LRESULT(HTTRANSPARENT as isize);
    }
    let is_click = matches!(
        message,
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP
    );
    let before = if is_click {
        unsafe { GetForegroundWindow() }
    } else {
        HWND::default()
    };
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    if is_click {
        let after = unsafe { GetForegroundWindow() };
        state.stats.mouse_clicks += 1;
        state.stats.last_foreground_before = Some(format!("0x{:X}", before.0 as usize));
        state.stats.last_foreground_after = Some(format!("0x{:X}", after.0 as usize));
        if before == after {
            state.stats.focus_preserved_clicks += 1;
        }
    }
    result
}

struct SubclassGuard {
    hwnd: HWND,
    id: usize,
    state: Box<SubclassState>,
}

impl SubclassGuard {
    fn install(hwnd: HWND, id: usize, regions: Vec<RECT>) -> Result<Self, String> {
        let owner_thread = unsafe { GetWindowThreadProcessId(hwnd, None) };
        let current_thread = unsafe { GetCurrentThreadId() };
        if owner_thread != current_thread {
            return Err(format!(
                "subclass must be installed on UI thread; owner={owner_thread}, current={current_thread}"
            ));
        }
        let mut state = Box::new(SubclassState {
            interactive: regions,
            stats: SubclassStats {
                hwnd: format!("0x{:X}", hwnd.0 as usize),
                ..Default::default()
            },
        });
        let ref_data = (&mut *state) as *mut SubclassState as usize;
        if !unsafe { SetWindowSubclass(hwnd, Some(overlay_subclass), id, ref_data) }.as_bool() {
            return Err(format!(
                "SetWindowSubclass failed for 0x{:X}",
                hwnd.0 as usize
            ));
        }
        state.stats.installed = true;
        Ok(Self { hwnd, id, state })
    }
}

impl Drop for SubclassGuard {
    fn drop(&mut self) {
        if unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            let _ = unsafe { RemoveWindowSubclass(self.hwnd, Some(overlay_subclass), self.id) };
        }
    }
}

#[derive(Serialize, Clone)]
pub struct StyleProbe {
    pub role: &'static str,
    pub hwnd: Option<String>,
    pub initial_style: Option<String>,
    pub startup_bits_preserved: bool,
    pub after_hide_show: Option<String>,
    pub hide_show_bits_preserved: bool,
    pub after_resize: Option<String>,
    pub resize_bits_preserved: bool,
    pub after_move: Option<String>,
    pub move_bits_preserved: bool,
    pub final_style: Option<String>,
    pub topmost: Option<bool>,
    pub previous_z_order_hwnd: Option<String>,
}

#[derive(Serialize)]
pub struct MonitorSummary {
    pub bounds: [i32; 4],
    pub primary: bool,
}

pub struct HarnessWindows {
    // Drop body explicitly clears subclasses before owned Slint components are dropped.
    subclasses: RefCell<Vec<SubclassGuard>>,
    subclass_failures: RefCell<Vec<SubclassStats>>,
    style_probes: RefCell<Vec<StyleProbe>>,
    pub held: Vec<OwnedWindow>,
    topology: String,
    demo: String,
    blur_result: RefCell<Option<String>>,
    soak_transition_count: Cell<u64>,
    soak_style_mismatch_count: Cell<u64>,
}

unsafe extern "system" fn collect_monitor(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let list = unsafe { &mut *(data.0 as *mut Vec<MonitorSummary>) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        list.push(MonitorSummary {
            bounds: [
                info.rcMonitor.left,
                info.rcMonitor.top,
                info.rcMonitor.right,
                info.rcMonitor.bottom,
            ],
            primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }
    BOOL(1)
}

fn state_for_demo(demo: &str) -> &'static str {
    match demo {
        "media" => "media",
        "notification" | "all" => "notification",
        "controls" => "controls",
        "audio-switch" => "controls",
        "gaming" => "media",
        _ => "idle",
    }
}

impl HarnessWindows {
    pub fn create(options: &Options) -> Result<Self, Box<dyn Error>> {
        let mut held = Vec::new();
        let initial_state = state_for_demo(&options.demo);
        if options.topology == "grouped" {
            let top = TopHostWindow::new()?;
            top.set_demo_state(initial_state.into());
            top.set_hub_expanded(options.demo == "all" || options.demo == "soak");
            held.push(OwnedWindow::Top(top));
        } else {
            held.push(OwnedWindow::Orb(OrbWindow::new()?));
            let island = IslandWindow::new()?;
            island.set_demo_state(initial_state.into());
            held.push(OwnedWindow::Island(island));
            let hub = HubWindow::new()?;
            hub.set_expanded(options.demo == "all" || options.demo == "soak");
            held.push(OwnedWindow::Hub(hub));
        }
        let hd = DockWindow::new()?;
        hd.set_display_label("AOC 24G50Z · Primary HD".into());
        hd.set_demo_hover(options.demo == "dock-hover" || options.demo == "soak");
        hd.set_animation_mode(options.dock_animation.clone().into());
        held.push(OwnedWindow::Dock(hd));
        let qhd = DockWindow::new()?;
        qhd.set_display_label("AOC Q24G2 · Secondary 2K".into());
        qhd.set_demo_hover(options.demo == "dock-hover" || options.demo == "soak");
        qhd.set_animation_mode(options.dock_animation.clone().into());
        held.push(OwnedWindow::Dock(qhd));

        if options.demo == "settings" || options.demo == "soak" {
            let settings = SettingsWindow::new()?;
            let weak = settings.as_weak();
            settings.on_close_requested(move || {
                if let Some(window) = weak.upgrade() {
                    let _ = window.window().hide();
                }
            });
            held.push(OwnedWindow::Settings(settings));
        }
        Ok(Self {
            subclasses: RefCell::new(Vec::new()),
            subclass_failures: RefCell::new(Vec::new()),
            style_probes: RefCell::new(Vec::new()),
            held,
            topology: options.topology.clone(),
            demo: options.demo.clone(),
            blur_result: RefCell::new(None),
            soak_transition_count: Cell::new(0),
            soak_style_mismatch_count: Cell::new(0),
        })
    }

    pub fn show(&self) -> Result<(), Box<dyn Error>> {
        for entry in &self.held {
            if entry.is_settings() && self.demo == "soak" {
                continue;
            }
            entry.window().show()?;
        }
        Ok(())
    }

    pub fn apply_styles_and_probe(&self) {
        let mut probes = Vec::new();
        for entry in &self.held {
            let Some(hwnd) = entry.hwnd() else { continue };
            if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
                continue;
            }
            let initial = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let original = unsafe { get_window_rect(hwnd) };
            if !entry.is_settings() {
                apply_overlay_style(hwnd);
            }
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
                )
            };
            let startup = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let expected = if entry.is_settings() {
                initial
            } else {
                initial | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize
            };
            let _ = entry.window().hide();
            let _ = entry.window().show();
            if !entry.is_settings() {
                apply_overlay_style(hwnd);
            }
            let after_hide_show = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            if let Some(rect) = original {
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top + 1,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                if !entry.is_settings() {
                    apply_overlay_style(hwnd);
                }
                let after_resize = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        rect.left + 1,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                if !entry.is_settings() {
                    apply_overlay_style(hwnd);
                }
                let after_move = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                if !entry.is_settings() {
                    apply_overlay_style(hwnd);
                }
                let final_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
                let previous = unsafe { GetWindow(hwnd, GW_HWNDPREV).ok() };
                let topmost = final_style & WS_EX_TOPMOST.0 as isize != 0;
                let required = WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize;
                probes.push(StyleProbe {
                    role: entry.role(),
                    hwnd: Some(format!("0x{:X}", hwnd.0 as usize)),
                    initial_style: Some(format!("0x{:X}", initial)),
                    startup_bits_preserved: startup & expected == expected,
                    after_hide_show: Some(format!("0x{:X}", after_hide_show)),
                    hide_show_bits_preserved: entry.is_settings()
                        || after_hide_show & required == required,
                    after_resize: Some(format!("0x{:X}", after_resize)),
                    resize_bits_preserved: entry.is_settings()
                        || after_resize & required == required,
                    after_move: Some(format!("0x{:X}", after_move)),
                    move_bits_preserved: entry.is_settings() || after_move & required == required,
                    final_style: Some(format!("0x{:X}", final_style)),
                    topmost: Some(topmost),
                    previous_z_order_hwnd: if previous.is_none_or(|p| p.0.is_null()) {
                        None
                    } else {
                        previous.map(|p| format!("0x{:X}", p.0 as usize))
                    },
                });
            }
        }
        *self.style_probes.borrow_mut() = probes;
    }

    pub fn install_subclasses(&self) {
        for (index, entry) in self.held.iter().enumerate() {
            if entry.is_settings() {
                continue;
            }
            let Some(hwnd) = entry.hwnd() else { continue };
            let Some(bounds) = (unsafe { get_window_rect(hwnd) }) else {
                continue;
            };
            let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
            let mut regions = Vec::new();
            match entry {
                OwnedWindow::Dock(_) => regions.push(RECT {
                    left: bounds.left + (8.0 * scale) as i32,
                    top: bounds.top + (12.0 * scale) as i32,
                    right: bounds.left + (632.0 * scale) as i32,
                    bottom: bounds.top + (118.0 * scale) as i32,
                }),
                OwnedWindow::Top(_) => {
                    regions.push(RECT {
                        left: bounds.left + (12.0 * scale) as i32,
                        top: bounds.top + (12.0 * scale) as i32,
                        right: bounds.left + (52.0 * scale) as i32,
                        bottom: bounds.top + (52.0 * scale) as i32,
                    });
                    regions.push(RECT {
                        left: bounds.left + (460.0 * scale) as i32,
                        top: bounds.top + (10.0 * scale) as i32,
                        right: bounds.left + (820.0 * scale) as i32,
                        bottom: bounds.top + (102.0 * scale) as i32,
                    });
                    regions.push(RECT {
                        left: bounds.left + (920.0 * scale) as i32,
                        top: bounds.top + (10.0 * scale) as i32,
                        right: bounds.left + (1264.0 * scale) as i32,
                        bottom: bounds.top + (60.0 * scale) as i32,
                    });
                }
                _ => regions.push(bounds),
            }
            match SubclassGuard::install(hwnd, 0xAD01 + index, regions) {
                Ok(guard) => self.subclasses.borrow_mut().push(guard),
                Err(error) => self.subclass_failures.borrow_mut().push(SubclassStats {
                    hwnd: format!("0x{:X}", hwnd.0 as usize),
                    install_error: Some(error),
                    ..Default::default()
                }),
            }
        }
    }

    pub fn apply_dwm_backdrop_experiment(&self, enabled: bool) {
        if !enabled {
            *self.blur_result.borrow_mut() = Some("NOT RUN; tint-only default".into());
            return;
        }
        let Some(dock) = self.held.iter().find(|w| w.is_dock()) else {
            *self.blur_result.borrow_mut() = Some("BLOCKED: Dock HWND absent".into());
            return;
        };
        let Some(hwnd) = dock.hwnd() else {
            *self.blur_result.borrow_mut() = Some("BLOCKED: HWND unavailable".into());
            return;
        };
        let value: DWM_SYSTEMBACKDROP_TYPE = DWMSBT_MAINWINDOW;
        let result = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &value as *const _ as *const _,
                std::mem::size_of_val(&value) as u32,
            )
        };
        *self.blur_result.borrow_mut() = Some(match result {
            Ok(()) => "DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE=38, DWMSBT_MAINWINDOW=2): API accepted; inspect capture for backdrop bounds/artifacts.".into(),
            Err(error) => format!("DwmSetWindowAttribute failed: {error}"),
        });
    }

    pub fn tick_demo(&self, tick: u64) {
        let phase = (tick % 240) as f32 / 240.0;
        let x = if phase < 0.5 {
            phase * 2.0
        } else {
            (1.0 - phase) * 2.0
        } * 590.0
            + 25.0;
        if self.demo == "dock-hover" || self.demo == "soak" {
            for entry in &self.held {
                entry.pointer_x(x);
            }
        }
        if self.demo == "soak" && tick.is_multiple_of(24) {
            let states = ["idle", "media", "notification", "controls"];
            let selected = states[((tick / 24) % states.len() as u64) as usize];
            for entry in &self.held {
                match entry {
                    OwnedWindow::Top(w) => {
                        w.set_demo_state(selected.into());
                        w.set_hub_expanded(tick.is_multiple_of(48));
                    }
                    OwnedWindow::Island(w) => w.set_demo_state(selected.into()),
                    OwnedWindow::Hub(w) => w.set_expanded(tick.is_multiple_of(48)),
                    OwnedWindow::Settings(w) => {
                        if tick.is_multiple_of(48) {
                            let _ = w.window().show();
                        } else if tick % 48 == 24 {
                            let _ = w.window().hide();
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.demo == "soak" && tick.is_multiple_of(1200) {
            if let Some(dock) = self.held.iter().find(|w| w.is_dock()) {
                let _ = dock.window().hide();
            }
            self.soak_transition_count
                .set(self.soak_transition_count.get() + 1);
        } else if self.demo == "soak" && tick % 1200 == 1 {
            if let Some(dock) = self.held.iter().find(|w| w.is_dock()) {
                let _ = dock.window().show();
            }
            self.soak_transition_count
                .set(self.soak_transition_count.get() + 1);
        }
        if self.demo == "soak"
            && tick.is_multiple_of(3600)
            && let Some(dock) = self.held.iter().find(|w| w.is_dock())
            && let Some(hwnd) = dock.hwnd()
        {
            unsafe {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            if let Some(rect) = unsafe { get_window_rect(hwnd) } {
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        rect.left + 1,
                        rect.top,
                        rect.right - rect.left + 1,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
            }
            let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            if style & WS_EX_NOACTIVATE.0 as isize == 0 || style & WS_EX_TOOLWINDOW.0 as isize == 0
            {
                self.soak_style_mismatch_count
                    .set(self.soak_style_mismatch_count.get() + 1);
            }
            self.soak_transition_count
                .set(self.soak_transition_count.get() + 4);
        }
    }

    pub fn position_using_monitor_bounds(&self) -> Vec<MonitorSummary> {
        let mut monitors: Vec<MonitorSummary> = Vec::new();
        let _ = unsafe {
            EnumDisplayMonitors(
                None,
                None,
                Some(collect_monitor),
                LPARAM(&mut monitors as *mut _ as isize),
            )
        };
        if monitors.is_empty() {
            return monitors;
        }
        let primary = monitors
            .iter()
            .find(|m| m.primary)
            .map(|m| m.bounds)
            .unwrap_or(monitors[0].bounds);
        let secondary = monitors
            .iter()
            .find(|m| !m.primary)
            .map(|m| m.bounds)
            .unwrap_or(primary);
        let docks: Vec<_> = self.held.iter().filter(|w| w.is_dock()).collect();
        for (n, entry) in docks.into_iter().enumerate() {
            let rect = if n == 0 { primary } else { secondary };
            let envelope = dock_safe_envelope();
            let width = envelope.width as i32;
            let height = envelope.height as i32;
            if let Some(hwnd) = entry.hwnd() {
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        Some(HWND_TOPMOST),
                        rect[0] + (rect[2] - rect[0] - width) / 2,
                        rect[3] - height,
                        width,
                        height,
                        SWP_NOACTIVATE,
                    )
                };
            }
        }
        if let Some(entry) = self.held.iter().find(|w| matches!(w, OwnedWindow::Top(_)))
            && let Some(hwnd) = entry.hwnd()
        {
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    primary[0] + (primary[2] - primary[0] - 1280) / 2,
                    primary[1] + 4,
                    1280,
                    112,
                    SWP_NOACTIVATE,
                )
            };
        }
        let orb = self.held.iter().find(|w| matches!(w, OwnedWindow::Orb(_)));
        if let Some(entry) = orb
            && let Some(hwnd) = entry.hwnd()
        {
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    primary[0] + 12,
                    primary[1] + 12,
                    64,
                    64,
                    SWP_NOACTIVATE,
                )
            };
        }
        if let Some(entry) = self
            .held
            .iter()
            .find(|w| matches!(w, OwnedWindow::Island(_)))
            && let Some(hwnd) = entry.hwnd()
        {
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    primary[0] + (primary[2] - primary[0] - 392) / 2,
                    primary[1] + 8,
                    392,
                    112,
                    SWP_NOACTIVATE,
                )
            };
        }
        if let Some(entry) = self.held.iter().find(|w| matches!(w, OwnedWindow::Hub(_)))
            && let Some(hwnd) = entry.hwnd()
        {
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    primary[2] - 350 - 12,
                    primary[1] + 8,
                    350,
                    148,
                    SWP_NOACTIVATE,
                )
            };
        }
        monitors
    }

    pub fn subclass_report(&self) -> (Vec<SubclassStats>, Vec<SubclassStats>) {
        let installed = self
            .subclasses
            .borrow()
            .iter()
            .map(|v| v.state.stats.clone())
            .collect();
        (installed, self.subclass_failures.borrow().clone())
    }
    pub fn style_report(&self) -> Vec<StyleProbe> {
        self.style_probes.borrow().clone()
    }
    pub fn hwnd_count(&self) -> usize {
        self.held.iter().filter(|v| v.hwnd().is_some()).count()
    }
    pub fn settings_open(&self) -> bool {
        self.held.iter().any(|w| {
            w.is_settings()
                && w.hwnd()
                    .is_some_and(|h| unsafe { IsWindowVisible(h).as_bool() })
        })
    }
    pub fn settings_created(&self) -> bool {
        self.held.iter().any(|w| w.is_settings())
    }
    pub fn topology(&self) -> &str {
        &self.topology
    }

    pub fn settings_expected_count(&self) -> Option<usize> {
        expected_window_count(&self.topology, self.settings_created())
    }
    pub fn blur_result(&self) -> Option<String> {
        self.blur_result.borrow().clone()
    }
    pub fn soak_results(&self) -> (u64, u64) {
        (
            self.soak_transition_count.get(),
            self.soak_style_mismatch_count.get(),
        )
    }
}

fn apply_overlay_style(hwnd: HWND) {
    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let wanted = current | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize;
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
        );
    }
}

impl Drop for HarnessWindows {
    fn drop(&mut self) {
        self.subclasses.get_mut().clear();
    }
}

unsafe fn get_window_rect(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok().map(|_| rect)
}
