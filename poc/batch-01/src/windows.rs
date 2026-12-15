use crate::{
    DockWindow, HubWindow, IslandWindow, OrbWindow, SettingsWindow, TopHostWindow,
    cli::Options,
    logic::{IslandState, dip_to_physical, expected_window_count, window_size_dip},
    regions::{RegionAudit, RegionBinding},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use slint::ComponentHandle;
use std::{
    cell::{Cell, RefCell},
    error::Error,
    rc::Rc,
};
use windows::{
    Win32::{
        Foundation::{
            GetLastError, HWND, LPARAM, LRESULT, RECT, SetLastError, WIN32_ERROR, WPARAM,
        },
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
    Dock(DockWindow, RegionBinding),
    Orb(OrbWindow, RegionBinding),
    Island(IslandWindow, RegionBinding),
    Hub(HubWindow, RegionBinding),
    Top(TopHostWindow, RegionBinding),
}

impl OwnedWindow {
    pub fn window(&self) -> &slint::Window {
        match self {
            Self::Dock(v, _) => v.window(),
            Self::Orb(v, _) => v.window(),
            Self::Island(v, _) => v.window(),
            Self::Hub(v, _) => v.window(),
            Self::Top(v, _) => v.window(),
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
    fn is_dock(&self) -> bool {
        matches!(self, Self::Dock(_, _))
    }
    fn region(&self) -> &RegionBinding {
        match self {
            Self::Dock(_, region)
            | Self::Orb(_, region)
            | Self::Island(_, region)
            | Self::Hub(_, region)
            | Self::Top(_, region) => region,
        }
    }
    pub fn role(&self) -> &'static str {
        match self {
            Self::Dock(_, _) => "dock",
            Self::Orb(_, _) => "orb",
            Self::Island(_, _) => "island",
            Self::Hub(_, _) => "hub",
            Self::Top(_, _) => "top-host",
        }
    }
    fn pointer_x(&self, value: f32) {
        if let Self::Dock(dock, _) = self {
            dock.set_pointer_x(value);
        }
    }
}

#[derive(Default, Serialize, Clone)]
pub struct SubclassStats {
    pub hwnd: String,
    pub installed: bool,
    pub install_error: Option<String>,
    pub cleanup_errors: Vec<String>,
    pub nchittest_count: u64,
    pub last_nchittest_result: Option<isize>,
    pub mouse_activate: u64,
    pub mouse_clicks: u64,
    pub focus_preserved_clicks: u64,
    pub last_foreground_before: Option<String>,
    pub last_foreground_after: Option<String>,
}

struct SubclassState {
    region: RegionBinding,
    probe_mode: Cell<bool>,
    in_native_update: Cell<bool>,
    stats: RefCell<SubclassStats>,
}

unsafe extern "system" fn overlay_subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass_id: usize,
    ref_data: usize,
) -> LRESULT {
    if ref_data == 0 {
        return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    }
    let state = unsafe { &*(ref_data as *const SubclassState) };
    if message == WM_MOUSEACTIVATE {
        state.stats.borrow_mut().mouse_activate += 1;
        return LRESULT(MA_NOACTIVATE as isize);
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
    if message == WM_NCHITTEST {
        let mut stats = state.stats.borrow_mut();
        stats.nchittest_count += 1;
        stats.last_nchittest_result = Some(result.0);
    }
    if matches!(message, WM_SIZE | WM_DPICHANGED | WM_WINDOWPOSCHANGED)
        && !state.in_native_update.replace(true)
    {
        if !state.probe_mode.get()
            && matches!(message, WM_SIZE | WM_DPICHANGED)
            && let Err(error) = ensure_overlay_style(hwnd)
        {
            state
                .stats
                .borrow_mut()
                .cleanup_errors
                .push(format!("style refresh: {error}"));
        }
        if let Err(error) = state.region.apply(hwnd) {
            state
                .stats
                .borrow_mut()
                .cleanup_errors
                .push(format!("region refresh: {error}"));
        }
        state.in_native_update.set(false);
    }
    if is_click {
        let after = unsafe { GetForegroundWindow() };
        let mut stats = state.stats.borrow_mut();
        stats.mouse_clicks += 1;
        stats.last_foreground_before = Some(format!("0x{:X}", before.0 as usize));
        stats.last_foreground_after = Some(format!("0x{:X}", after.0 as usize));
        if before == after {
            stats.focus_preserved_clicks += 1;
        }
    }
    result
}

struct SubclassGuard {
    hwnd: HWND,
    id: usize,
    owner_thread: u32,
    state: Option<Box<SubclassState>>,
    installed: bool,
    final_stats: Option<SubclassStats>,
}

impl SubclassGuard {
    fn install(hwnd: HWND, id: usize, region: RegionBinding) -> Result<Self, String> {
        if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            return Err(format!(
                "cannot subclass invalid HWND 0x{:X}",
                hwnd.0 as usize
            ));
        }
        let owner_thread = unsafe { GetWindowThreadProcessId(hwnd, None) };
        let current_thread = unsafe { GetCurrentThreadId() };
        if owner_thread != current_thread {
            return Err(format!(
                "subclass must be installed on UI thread; owner={owner_thread}, current={current_thread}"
            ));
        }
        let mut state = Box::new(SubclassState {
            region,
            probe_mode: Cell::new(false),
            in_native_update: Cell::new(false),
            stats: RefCell::new(SubclassStats {
                hwnd: format!("0x{:X}", hwnd.0 as usize),
                ..Default::default()
            }),
        });
        let ref_data = (&mut *state) as *mut SubclassState as usize;
        if !unsafe { SetWindowSubclass(hwnd, Some(overlay_subclass), id, ref_data) }.as_bool() {
            return Err(format!(
                "SetWindowSubclass failed for 0x{:X}",
                hwnd.0 as usize
            ));
        }
        state.stats.borrow_mut().installed = true;
        Ok(Self {
            hwnd,
            id,
            owner_thread,
            state: Some(state),
            installed: true,
            final_stats: None,
        })
    }

    fn uninstall(&mut self) -> Result<(), String> {
        if !self.installed {
            return Ok(());
        }
        if unsafe { GetCurrentThreadId() } != self.owner_thread {
            return Err(format!(
                "RemoveWindowSubclass called from a non-owner thread for 0x{:X}",
                self.hwnd.0 as usize
            ));
        }
        if !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            self.installed = false;
            self.final_stats = self.state.take().map(|state| {
                let mut stats = state.stats.borrow_mut();
                stats.installed = false;
                stats.clone()
            });
            return Ok(());
        }
        if !unsafe { RemoveWindowSubclass(self.hwnd, Some(overlay_subclass), self.id) }.as_bool() {
            let error = format!(
                "RemoveWindowSubclass returned FALSE for live HWND 0x{:X}; callback state retained",
                self.hwnd.0 as usize
            );
            if let Some(state) = self.state.as_mut() {
                state.stats.borrow_mut().cleanup_errors.push(error.clone());
            }
            return Err(error);
        }
        self.installed = false;
        self.final_stats = self.state.take().map(|state| {
            let mut stats = state.stats.borrow_mut();
            stats.installed = false;
            stats.clone()
        });
        Ok(())
    }

    fn stats(&self) -> SubclassStats {
        self.state
            .as_ref()
            .map(|state| state.stats.borrow().clone())
            .or_else(|| self.final_stats.clone())
            .unwrap_or_default()
    }
}

impl Drop for SubclassGuard {
    fn drop(&mut self) {
        if let Err(error) = self.uninstall()
            && unsafe { IsWindow(Some(self.hwnd)) }.as_bool()
            && let Some(state) = self.state.take()
        {
            eprintln!("{error}; leaking callback state rather than risking use-after-free");
            let _ = Box::into_raw(state);
        }
    }
}

#[derive(Serialize, Clone)]
pub struct StyleTransition {
    pub operation: &'static str,
    pub style_before: String,
    pub style_after_transition_before_repair: String,
    pub required_bits_present_before_repair: bool,
    pub repair_attempted: bool,
    pub repair_succeeded: bool,
    pub style_after_repair: String,
    pub required_bits_present_after_repair: bool,
    pub operation_error: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct StyleWindowProbe {
    pub role: &'static str,
    pub hwnd: String,
    pub initial_style: String,
    pub required_bits_present_at_start: bool,
    pub transitions: Vec<StyleTransition>,
    pub final_style: String,
    pub required_bits_present_at_end: bool,
    pub topmost: bool,
    pub previous_z_order_hwnd: Option<String>,
}

#[derive(Serialize)]
pub struct MonitorSummary {
    pub bounds: [i32; 4],
    pub primary: bool,
}

#[derive(Serialize)]
pub struct SettingsWindowSummary {
    pub hwnd: Option<String>,
    pub visible: Option<bool>,
    pub bounds: Option<[i32; 4]>,
    pub client_bounds: Option<[i32; 4]>,
    pub dpi: Option<u32>,
    pub extended_style_hex: Option<String>,
    pub topmost: Option<bool>,
    pub previous_z_order_hwnd: Option<String>,
    pub width_dip: u32,
    pub height_dip: u32,
}

pub struct HarnessWindows {
    subclasses: RefCell<Vec<SubclassGuard>>,
    subclass_failures: RefCell<Vec<SubclassStats>>,
    style_probes: RefCell<Vec<StyleWindowProbe>>,
    pub held: Vec<OwnedWindow>,
    settings: Rc<RefCell<Option<SettingsWindow>>>,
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

fn state_for_demo(demo: &str) -> IslandState {
    match demo {
        "media" | "gaming" => IslandState::Media,
        "notification" | "all" => IslandState::Notification,
        "controls" | "audio-switch" => IslandState::Controls,
        _ => IslandState::Idle,
    }
}

impl HarnessWindows {
    pub fn create(options: &Options) -> Result<Self, Box<dyn Error>> {
        let mut held = Vec::new();
        let initial_state = state_for_demo(&options.demo);
        let settings = Rc::new(RefCell::new(None));
        if options.topology == "grouped" {
            let top = TopHostWindow::new()?;
            top.set_demo_state(initial_state.as_str().into());
            top.set_hub_expanded(options.demo == "all" || options.demo == "soak");
            let region = RegionBinding::new("top-host", Rc::new(Cell::new(initial_state)));
            let on_settings = settings_request(settings.clone());
            top.on_settings_requested(on_settings);
            let state_region = region.clone();
            top.on_island_state_requested(move |state| {
                if let Err(error) = state_region.set_island_state(IslandState::from_demo(&state)) {
                    eprintln!("Island region update: {error}");
                }
            });
            held.push(OwnedWindow::Top(top, region));
        } else {
            let orb = OrbWindow::new()?;
            let region = RegionBinding::new("orb", Rc::new(Cell::new(initial_state)));
            orb.on_settings_requested(settings_request(settings.clone()));
            held.push(OwnedWindow::Orb(orb, region));
            let island = IslandWindow::new()?;
            island.set_demo_state(initial_state.as_str().into());
            let region = RegionBinding::new("island", Rc::new(Cell::new(initial_state)));
            let state_region = region.clone();
            island.on_state_requested(move |state| {
                if let Err(error) = state_region.set_island_state(IslandState::from_demo(&state)) {
                    eprintln!("Island region update: {error}");
                }
            });
            held.push(OwnedWindow::Island(island, region));
            let hub = HubWindow::new()?;
            hub.set_expanded(options.demo == "all" || options.demo == "soak");
            held.push(OwnedWindow::Hub(
                hub,
                RegionBinding::new("hub", Rc::new(Cell::new(initial_state))),
            ));
        }
        let hd = DockWindow::new()?;
        hd.set_display_label("AOC 24G50Z · Primary HD".into());
        hd.set_demo_hover(options.demo == "soak");
        hd.set_animation_mode(options.dock_animation.clone().into());
        held.push(OwnedWindow::Dock(
            hd,
            RegionBinding::new("dock", Rc::new(Cell::new(initial_state))),
        ));
        let qhd = DockWindow::new()?;
        qhd.set_display_label("AOC Q24G2 · Secondary 2K".into());
        qhd.set_demo_hover(options.demo == "soak");
        qhd.set_animation_mode(options.dock_animation.clone().into());
        held.push(OwnedWindow::Dock(
            qhd,
            RegionBinding::new("dock", Rc::new(Cell::new(initial_state))),
        ));
        Ok(Self {
            subclasses: RefCell::new(Vec::new()),
            subclass_failures: RefCell::new(Vec::new()),
            style_probes: RefCell::new(Vec::new()),
            held,
            settings,
            topology: options.topology.clone(),
            demo: options.demo.clone(),
            blur_result: RefCell::new(None),
            soak_transition_count: Cell::new(0),
            soak_style_mismatch_count: Cell::new(0),
        })
    }

    pub fn show(&self) -> Result<(), Box<dyn Error>> {
        for entry in &self.held {
            entry.window().show()?;
        }
        self.refresh_native_state().map_err(std::io::Error::other)?;
        if self.demo == "settings" {
            open_or_show_settings(&self.settings);
        }
        Ok(())
    }

    pub fn refresh_native_state(&self) -> Result<(), String> {
        for (index, entry) in self.held.iter().enumerate() {
            let Some(hwnd) = entry.hwnd() else { continue };
            if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
                return Err(format!(
                    "{} HWND became invalid during initialization",
                    entry.role()
                ));
            }
            ensure_overlay_style(hwnd)?;
            entry.region().attach(hwnd);
            entry.region().apply(hwnd)?;

            let subclass_id = 0xAD01 + index;
            {
                let mut guards = self.subclasses.borrow_mut();
                for old in guards
                    .iter_mut()
                    .filter(|guard| guard.id == subclass_id && guard.hwnd != hwnd)
                {
                    if let Err(error) = old.uninstall() {
                        self.subclass_failures.borrow_mut().push(SubclassStats {
                            hwnd: format!("0x{:X}", old.hwnd.0 as usize),
                            cleanup_errors: vec![error],
                            ..Default::default()
                        });
                    }
                }
                guards.retain(|guard| guard.installed);
                if !guards
                    .iter()
                    .any(|guard| guard.id == subclass_id && guard.hwnd == hwnd && guard.installed)
                {
                    match SubclassGuard::install(hwnd, subclass_id, entry.region().clone()) {
                        Ok(guard) => guards.push(guard),
                        Err(error) => self.subclass_failures.borrow_mut().push(SubclassStats {
                            hwnd: format!("0x{:X}", hwnd.0 as usize),
                            install_error: Some(error),
                            ..Default::default()
                        }),
                    }
                }
            }
        }
        Ok(())
    }

    pub fn probe_window_transitions(&self) -> Result<(), String> {
        for guard in self.subclasses.borrow_mut().iter_mut() {
            if let Some(state) = guard.state.as_mut() {
                state.probe_mode.set(true);
            }
        }
        let mut probes = Vec::new();
        for entry in &self.held {
            let Some(hwnd) = entry.hwnd() else { continue };
            if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
                continue;
            }
            let initial = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let mut transitions = Vec::new();
            let hide_error = entry.window().hide().err().map(|e| e.to_string());
            let show_error = entry.window().show().err().map(|e| e.to_string());
            let error = hide_error.or(show_error);
            let after = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let mut transition = record_style_transition("hide_show", initial, after, error);
            repair_transition_style(hwnd, &mut transition);
            transitions.push(transition);

            let Some(original) = (unsafe { get_window_rect(hwnd) }) else {
                continue;
            };
            let width = original.right - original.left;
            let height = original.bottom - original.top;
            let resize_result = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    original.left,
                    original.top,
                    width + 2,
                    height + 2,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            let resize_after = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let mut transition = record_style_transition(
                "resize",
                after,
                resize_after,
                resize_result.err().map(|e| e.to_string()),
            );
            repair_transition_style(hwnd, &mut transition);
            let restore_resize = checked_set_window_pos(
                hwnd,
                original.left,
                original.top,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .err()
            .map(|e| format!("resize restore: {e}"));
            if let Some(error) = restore_resize {
                transition.operation_error = Some(error);
            }
            transitions.push(transition);

            let before_move = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let move_result = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    original.left + 2,
                    original.top + 2,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            let move_after = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let mut transition = record_style_transition(
                "move",
                before_move,
                move_after,
                move_result.err().map(|e| e.to_string()),
            );
            repair_transition_style(hwnd, &mut transition);
            if let Err(error) = checked_set_window_pos(
                hwnd,
                original.left,
                original.top,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ) {
                transition.operation_error = Some(format!("move restore: {error}"));
            }
            if let Err(error) = ensure_overlay_style(hwnd) {
                transition.operation_error = Some(format!("style restore: {error}"));
            }
            if let Err(error) = entry.region().apply(hwnd) {
                transition.operation_error = Some(format!("region restore: {error}"));
            }
            transitions.push(transition);

            let final_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let previous = unsafe { GetWindow(hwnd, GW_HWNDPREV).ok() };
            probes.push(StyleWindowProbe {
                role: entry.role(),
                hwnd: format!("0x{:X}", hwnd.0 as usize),
                initial_style: format!("0x{:X}", initial),
                required_bits_present_at_start: has_overlay_style(initial),
                transitions,
                final_style: format!("0x{:X}", final_style),
                required_bits_present_at_end: has_overlay_style(final_style),
                topmost: final_style & WS_EX_TOPMOST.0 as isize != 0,
                previous_z_order_hwnd: previous
                    .filter(|p| !p.0.is_null())
                    .map(|p| format!("0x{:X}", p.0 as usize)),
            });
        }
        for guard in self.subclasses.borrow_mut().iter_mut() {
            if let Some(state) = guard.state.as_mut() {
                state.probe_mode.set(false);
            }
        }
        *self.style_probes.borrow_mut() = probes;
        Ok(())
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
        if self.demo == "soak" {
            for entry in &self.held {
                entry.pointer_x(x);
            }
        }
        if self.demo == "soak" && tick.is_multiple_of(24) {
            let states = ["idle", "media", "notification", "controls"];
            let selected = states[((tick / 24) % states.len() as u64) as usize];
            for entry in &self.held {
                match entry {
                    OwnedWindow::Top(w, region) => {
                        w.set_demo_state(selected.into());
                        w.set_hub_expanded(tick.is_multiple_of(48));
                        let _ = region.set_island_state(IslandState::from_demo(selected));
                    }
                    OwnedWindow::Island(w, region) => {
                        w.set_demo_state(selected.into());
                        let _ = region.set_island_state(IslandState::from_demo(selected));
                    }
                    OwnedWindow::Hub(w, _) => w.set_expanded(tick.is_multiple_of(48)),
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
            if let Err(error) = place_bottom_center(entry, rect) {
                eprintln!("Dock positioning failed: {error}");
            }
        }
        if let Some(entry) = self
            .held
            .iter()
            .find(|w| matches!(w, OwnedWindow::Top(_, _)))
            && let Err(error) = place_top_center(entry, primary, 4.0)
        {
            eprintln!("Top Host positioning failed: {error}");
        }
        let orb = self
            .held
            .iter()
            .find(|w| matches!(w, OwnedWindow::Orb(_, _)));
        if let Some(entry) = orb
            && let Err(error) = place_top_left(entry, primary, 12.0, 12.0)
        {
            eprintln!("Orb positioning failed: {error}");
        }
        if let Some(entry) = self
            .held
            .iter()
            .find(|w| matches!(w, OwnedWindow::Island(_, _)))
            && let Err(error) = place_top_center(entry, primary, 8.0)
        {
            eprintln!("Island positioning failed: {error}");
        }
        if let Some(entry) = self
            .held
            .iter()
            .find(|w| matches!(w, OwnedWindow::Hub(_, _)))
            && let Err(error) = place_top_right(entry, primary, 12.0, 8.0)
        {
            eprintln!("Hub positioning failed: {error}");
        }
        monitors
    }

    pub fn subclass_report(&self) -> (Vec<SubclassStats>, Vec<SubclassStats>) {
        let installed = self
            .subclasses
            .borrow()
            .iter()
            .map(SubclassGuard::stats)
            .collect();
        (installed, self.subclass_failures.borrow().clone())
    }
    pub fn style_report(&self) -> Vec<StyleWindowProbe> {
        self.style_probes.borrow().clone()
    }
    pub fn hwnd_count(&self) -> usize {
        self.held.iter().filter(|v| v.hwnd().is_some()).count()
            + usize::from(
                self.settings
                    .borrow()
                    .as_ref()
                    .is_some_and(|window| component_hwnd(window.window()).is_some()),
            )
    }
    pub fn settings_open(&self) -> bool {
        self.settings.borrow().as_ref().is_some_and(|window| {
            component_hwnd(window.window()).is_some_and(|h| unsafe { IsWindowVisible(h).as_bool() })
        })
    }
    pub fn settings_created(&self) -> bool {
        self.settings.borrow().is_some()
    }
    pub fn settings_report(&self) -> Option<SettingsWindowSummary> {
        let settings = self.settings.borrow();
        let window = settings.as_ref()?;
        let size = window.window().size();
        let native = component_hwnd(window.window()).map(|hwnd| unsafe {
            let mut rect = RECT::default();
            let mut client = RECT::default();
            let bounds = GetWindowRect(hwnd, &mut rect).is_ok().then_some([
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
            ]);
            let client_bounds = GetClientRect(hwnd, &mut client).is_ok().then_some([
                client.left,
                client.top,
                client.right,
                client.bottom,
            ]);
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let previous = GetWindow(hwnd, GW_HWNDPREV).ok();
            (
                format!("0x{:X}", hwnd.0 as usize),
                IsWindowVisible(hwnd).as_bool(),
                bounds,
                client_bounds,
                GetDpiForWindow(hwnd),
                style,
                style & WS_EX_TOPMOST.0 as isize != 0,
                previous
                    .filter(|value| !value.0.is_null())
                    .map(|value| format!("0x{:X}", value.0 as usize)),
            )
        });
        Some(SettingsWindowSummary {
            hwnd: native.as_ref().map(|value| value.0.clone()),
            visible: native.as_ref().map(|value| value.1),
            bounds: native.as_ref().and_then(|value| value.2),
            client_bounds: native.as_ref().and_then(|value| value.3),
            dpi: native.as_ref().map(|value| value.4),
            extended_style_hex: native.as_ref().map(|value| format!("0x{:X}", value.5)),
            topmost: native.as_ref().map(|value| value.6),
            previous_z_order_hwnd: native.and_then(|value| value.7),
            width_dip: size.width,
            height_dip: size.height,
        })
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

    pub fn region_report(&self) -> Vec<RegionAudit> {
        self.held
            .iter()
            .filter_map(|entry| entry.region().report())
            .collect()
    }

    pub fn shutdown_subclasses(&self) {
        let mut guards = self.subclasses.borrow_mut();
        for guard in guards.iter_mut() {
            if let Err(error) = guard.uninstall() {
                self.subclass_failures.borrow_mut().push(SubclassStats {
                    hwnd: format!("0x{:X}", guard.hwnd.0 as usize),
                    cleanup_errors: vec![error.clone()],
                    ..Default::default()
                });
                eprintln!("subclass shutdown: {error}");
            }
        }
    }
}

fn required_overlay_style() -> isize {
    WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize
}

fn checked_set_window_pos(
    hwnd: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    flags: SET_WINDOW_POS_FLAGS,
) -> Result<(), String> {
    unsafe { SetWindowPos(hwnd, None, x, y, width, height, flags) }
        .map_err(|error| format!("SetWindowPos failed: {error}"))
}

fn has_overlay_style(style: isize) -> bool {
    style & required_overlay_style() == required_overlay_style()
}

fn ensure_overlay_style(hwnd: HWND) -> Result<(), String> {
    if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return Err(format!(
            "cannot set overlay style on invalid HWND 0x{:X}",
            hwnd.0 as usize
        ));
    }
    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let wanted = current | required_overlay_style();
    if wanted == current {
        return Ok(());
    }
    unsafe { SetLastError(WIN32_ERROR(0)) };
    let previous = unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted) };
    let last_error = unsafe { GetLastError() };
    if previous == 0 && last_error != WIN32_ERROR(0) {
        return Err(format!(
            "SetWindowLongPtrW(GWL_EXSTYLE) failed: Win32 {}",
            last_error.0
        ));
    }
    unsafe {
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
        )
    }
    .map_err(|error| format!("SetWindowPos(SWP_FRAMECHANGED) failed: {error}"))?;
    let actual = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    if !has_overlay_style(actual) || actual & current != current {
        return Err(format!(
            "overlay style read-back mismatch: before=0x{current:X}, after=0x{actual:X}"
        ));
    }
    Ok(())
}

fn record_style_transition(
    operation: &'static str,
    style_before: isize,
    style_after: isize,
    operation_error: Option<String>,
) -> StyleTransition {
    let present_before = has_overlay_style(style_after);
    let repair_attempted = !present_before;
    StyleTransition {
        operation,
        style_before: format!("0x{style_before:X}"),
        style_after_transition_before_repair: format!("0x{style_after:X}"),
        required_bits_present_before_repair: present_before,
        repair_attempted,
        repair_succeeded: !repair_attempted,
        style_after_repair: format!("0x{style_after:X}"),
        required_bits_present_after_repair: present_before,
        operation_error,
    }
}

fn repair_transition_style(hwnd: HWND, transition: &mut StyleTransition) {
    if !transition.required_bits_present_before_repair {
        transition.repair_attempted = true;
        match ensure_overlay_style(hwnd) {
            Ok(()) => {
                let actual = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
                transition.style_after_repair = format!("0x{actual:X}");
                transition.required_bits_present_after_repair = has_overlay_style(actual);
                transition.repair_succeeded = transition.required_bits_present_after_repair;
            }
            Err(error) => {
                transition.repair_succeeded = false;
                transition.operation_error = Some(error);
            }
        }
    }
}

fn component_hwnd(window: &slint::Window) -> Option<HWND> {
    let persistent = window.window_handle();
    let handle = persistent.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn settings_request(owner: Rc<RefCell<Option<SettingsWindow>>>) -> impl Fn() + 'static {
    move || open_or_show_settings(&owner)
}

fn open_or_show_settings(owner: &Rc<RefCell<Option<SettingsWindow>>>) {
    if owner.borrow().is_none() {
        match SettingsWindow::new() {
            Ok(window) => {
                let weak = window.as_weak();
                window.on_close_requested(move || {
                    if let Some(settings) = weak.upgrade() {
                        let _ = settings.window().hide();
                    }
                });
                *owner.borrow_mut() = Some(window);
            }
            Err(error) => {
                eprintln!("could not create Settings window: {error}");
                return;
            }
        }
    }
    if let Some(window) = owner.borrow().as_ref() {
        if let Err(error) = place_settings_window(window) {
            eprintln!("Settings positioning failed: {error}");
        }
        if let Err(error) = window.window().show() {
            eprintln!("Settings show failed: {error}");
        }
    }
}

fn primary_bounds() -> Result<[i32; 4], String> {
    let mut monitors: Vec<MonitorSummary> = Vec::new();
    let success = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&mut monitors as *mut _ as isize),
        )
    };
    if !success.as_bool() {
        return Err("EnumDisplayMonitors failed while positioning Settings".into());
    }
    monitors
        .iter()
        .find(|monitor| monitor.primary)
        .map(|monitor| monitor.bounds)
        .or_else(|| monitors.first().map(|monitor| monitor.bounds))
        .ok_or_else(|| "no display monitor was enumerated".into())
}

fn place_settings_window(window: &SettingsWindow) -> Result<(), String> {
    let hwnd = component_hwnd(window.window()).ok_or("Settings HWND unavailable")?;
    let monitor = primary_bounds()?;
    let size = physical_window_size(window.window(), "settings", hwnd)?;
    let x = monitor[0] + (monitor[2] - monitor[0] - size.0) / 2;
    let y = monitor[1] + (monitor[3] - monitor[1] - size.1) / 2;
    position_window(hwnd, x, y, size.0, size.1, false)
}

fn physical_window_size(
    window: &slint::Window,
    role: &str,
    hwnd: HWND,
) -> Result<(i32, i32), String> {
    let expected = window_size_dip(role).ok_or_else(|| format!("unknown window role {role}"))?;
    let logical = window.size();
    if logical.width != expected.0 || logical.height != expected.1 {
        return Err(format!(
            "{role} Slint size is {}x{}, expected {}x{} DIP",
            logical.width, logical.height, expected.0, expected.1
        ));
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let width = dip_to_physical(logical.width as f32, dpi).map_err(str::to_owned)?;
    let height = dip_to_physical(logical.height as f32, dpi).map_err(str::to_owned)?;
    Ok((width, height))
}

fn position_window(
    hwnd: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    topmost: bool,
) -> Result<(), String> {
    let current =
        unsafe { get_window_rect(hwnd) }.ok_or("GetWindowRect failed before positioning")?;
    let already_topmost =
        unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize != 0 };
    if current.left == x
        && current.top == y
        && current.right - current.left == width
        && current.bottom - current.top == height
        && (!topmost || already_topmost)
    {
        return Ok(());
    }
    let insertion = if topmost && !already_topmost {
        Some(HWND_TOPMOST)
    } else {
        None
    };
    let flags = SWP_NOACTIVATE
        | if insertion.is_none() {
            SWP_NOZORDER
        } else {
            SET_WINDOW_POS_FLAGS(0)
        };
    unsafe { SetWindowPos(hwnd, insertion, x, y, width, height, flags) }
        .map_err(|error| format!("SetWindowPos failed: {error}"))
}

fn place_bottom_center(entry: &OwnedWindow, bounds: [i32; 4]) -> Result<(), String> {
    let hwnd = entry.hwnd().ok_or("Dock HWND unavailable")?;
    let size = physical_window_size(entry.window(), entry.role(), hwnd)?;
    position_window(
        hwnd,
        bounds[0] + (bounds[2] - bounds[0] - size.0) / 2,
        bounds[3] - size.1,
        size.0,
        size.1,
        true,
    )
}

fn place_top_center(
    entry: &OwnedWindow,
    bounds: [i32; 4],
    offset_y_dip: f32,
) -> Result<(), String> {
    let hwnd = entry
        .hwnd()
        .ok_or_else(|| format!("{} HWND unavailable", entry.role()))?;
    let size = physical_window_size(entry.window(), entry.role(), hwnd)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let offset_y = dip_to_physical(offset_y_dip, dpi).map_err(str::to_owned)?;
    position_window(
        hwnd,
        bounds[0] + (bounds[2] - bounds[0] - size.0) / 2,
        bounds[1] + offset_y,
        size.0,
        size.1,
        true,
    )
}

fn place_top_left(
    entry: &OwnedWindow,
    bounds: [i32; 4],
    offset_x_dip: f32,
    offset_y_dip: f32,
) -> Result<(), String> {
    let hwnd = entry
        .hwnd()
        .ok_or_else(|| format!("{} HWND unavailable", entry.role()))?;
    let size = physical_window_size(entry.window(), entry.role(), hwnd)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let offset_x = dip_to_physical(offset_x_dip, dpi).map_err(str::to_owned)?;
    let offset_y = dip_to_physical(offset_y_dip, dpi).map_err(str::to_owned)?;
    position_window(
        hwnd,
        bounds[0] + offset_x,
        bounds[1] + offset_y,
        size.0,
        size.1,
        true,
    )
}

fn place_top_right(
    entry: &OwnedWindow,
    bounds: [i32; 4],
    right_margin_dip: f32,
    offset_y_dip: f32,
) -> Result<(), String> {
    let hwnd = entry
        .hwnd()
        .ok_or_else(|| format!("{} HWND unavailable", entry.role()))?;
    let size = physical_window_size(entry.window(), entry.role(), hwnd)?;
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let right_margin = dip_to_physical(right_margin_dip, dpi).map_err(str::to_owned)?;
    let offset_y = dip_to_physical(offset_y_dip, dpi).map_err(str::to_owned)?;
    position_window(
        hwnd,
        bounds[2] - size.0 - right_margin,
        bounds[1] + offset_y,
        size.0,
        size.1,
        true,
    )
}

impl Drop for HarnessWindows {
    fn drop(&mut self) {
        for guard in self.subclasses.get_mut().iter_mut() {
            if let Err(error) = guard.uninstall() {
                eprintln!("subclass shutdown before window destruction: {error}");
            }
        }
        self.held.clear();
        self.settings.borrow_mut().take();
        self.subclasses.get_mut().clear();
    }
}

unsafe fn get_window_rect(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok().map(|_| rect)
}
