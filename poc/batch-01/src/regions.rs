use crate::logic::{
    DipRect, IslandState, RegionShape, dip_rect_to_physical, dip_to_physical, dock_region_shapes,
    hub_region_shapes, island_region_shapes, orb_region_shapes, top_host_region_shapes,
};
use serde::Serialize;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{
        ClientToScreen, CombineRgn, CreateEllipticRgn, CreateRectRgn, CreateRoundRectRgn,
        DeleteObject, HGDIOBJ, HRGN, RGN_OR, SetWindowRgn,
    },
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{GetWindowRect, IsWindow},
    },
};

#[derive(Clone)]
enum RegionKind {
    Dock,
    Orb,
    Island(Rc<Cell<IslandState>>),
    Hub,
    TopHost(Rc<Cell<IslandState>>),
}

#[derive(Clone)]
pub struct RegionBinding {
    role: &'static str,
    kind: RegionKind,
    hwnd: Rc<RefCell<Option<HWND>>>,
    last_audit: Rc<RefCell<Option<RegionAudit>>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RegionAudit {
    pub role: &'static str,
    pub hwnd: String,
    pub dpi: u32,
    pub window_client_offset_px: [i32; 2],
    pub shape_count: usize,
    pub set_window_region_succeeded: bool,
    pub region_bounds_px: [i32; 4],
}

impl RegionBinding {
    pub fn new(role: &'static str, state: Rc<Cell<IslandState>>) -> Self {
        let kind = match role {
            "dock" => RegionKind::Dock,
            "orb" => RegionKind::Orb,
            "island" => RegionKind::Island(state),
            "hub" => RegionKind::Hub,
            "top-host" => RegionKind::TopHost(state),
            _ => panic!("unsupported native region role: {role}"),
        };
        Self {
            role,
            kind,
            hwnd: Rc::new(RefCell::new(None)),
            last_audit: Rc::new(RefCell::new(None)),
        }
    }

    pub fn attach(&self, hwnd: HWND) {
        *self.hwnd.borrow_mut() = Some(hwnd);
    }

    pub fn apply_current(&self) -> Result<(), String> {
        let hwnd = self
            .hwnd
            .borrow()
            .as_ref()
            .copied()
            .ok_or_else(|| format!("{} HWND is not attached yet", self.role))?;
        self.apply(hwnd)
    }

    pub fn apply(&self, hwnd: HWND) -> Result<(), String> {
        if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            return Err(format!("{} HWND is invalid", self.role));
        }
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        if dpi == 0 {
            return Err(format!("GetDpiForWindow failed for {}", self.role));
        }
        let mut client_origin = POINT { x: 0, y: 0 };
        if !unsafe { ClientToScreen(hwnd, &mut client_origin) }.as_bool() {
            return Err(format!("ClientToScreen failed for {}", self.role));
        }
        let mut window_rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut window_rect) }
            .map_err(|error| format!("GetWindowRect failed for {}: {error}", self.role))?;
        let offset = (
            client_origin.x - window_rect.left,
            client_origin.y - window_rect.top,
        );
        let shapes = self.shapes();
        let (region, bounds) = build_union_region(&shapes, dpi, offset)
            .map_err(|error| format!("{} region build failed: {error}", self.role))?;
        let region_handle = region.0;
        let result = unsafe { SetWindowRgn(hwnd, Some(region_handle), true) };
        if result == 0 {
            return Err(format!("SetWindowRgn failed for {}", self.role));
        }
        std::mem::forget(region);
        *self.last_audit.borrow_mut() = Some(RegionAudit {
            role: self.role,
            hwnd: format!("0x{:X}", hwnd.0 as usize),
            dpi,
            window_client_offset_px: [offset.0, offset.1],
            shape_count: shapes.len(),
            set_window_region_succeeded: true,
            region_bounds_px: bounds,
        });
        *self.hwnd.borrow_mut() = Some(hwnd);
        Ok(())
    }

    pub fn set_island_state(&self, state: IslandState) -> Result<(), String> {
        match &self.kind {
            RegionKind::Island(current) | RegionKind::TopHost(current) => current.set(state),
            _ => return Err(format!("{} has no Island state", self.role)),
        }
        self.apply_current()
    }

    pub fn report(&self) -> Option<RegionAudit> {
        self.last_audit.borrow().clone()
    }

    fn shapes(&self) -> Vec<RegionShape> {
        match &self.kind {
            RegionKind::Dock => dock_region_shapes(),
            RegionKind::Orb => orb_region_shapes(),
            RegionKind::Island(state) => island_region_shapes(state.get()),
            RegionKind::Hub => hub_region_shapes(),
            RegionKind::TopHost(state) => top_host_region_shapes(state.get()),
        }
    }
}

struct OwnedRegion(HRGN);

impl Drop for OwnedRegion {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            let _ = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };
        }
    }
}

fn build_union_region(
    shapes: &[RegionShape],
    dpi: u32,
    client_offset: (i32, i32),
) -> Result<(OwnedRegion, [i32; 4]), String> {
    if shapes.is_empty() {
        return Err("at least one visible region is required".into());
    }
    let empty = unsafe { CreateRectRgn(0, 0, 0, 0) };
    if empty.0.is_null() {
        return Err("CreateRectRgn returned null".into());
    }
    let target = OwnedRegion(empty);
    let mut all_bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for shape in shapes {
        let part = create_shape(*shape, dpi, client_offset)?;
        let part_bounds = shape_bounds(*shape, dpi, client_offset)?;
        all_bounds[0] = all_bounds[0].min(part_bounds[0]);
        all_bounds[1] = all_bounds[1].min(part_bounds[1]);
        all_bounds[2] = all_bounds[2].max(part_bounds[2]);
        all_bounds[3] = all_bounds[3].max(part_bounds[3]);
        let combined = unsafe { CombineRgn(Some(target.0), Some(target.0), Some(part.0), RGN_OR) };
        if combined.0 == 0 {
            return Err("CombineRgn(RGN_OR) failed".into());
        }
    }
    Ok((target, all_bounds))
}

fn create_shape(
    shape: RegionShape,
    dpi: u32,
    client_offset: (i32, i32),
) -> Result<OwnedRegion, String> {
    let rect = match shape {
        RegionShape::RoundedRect(rect) | RegionShape::Ellipse(rect) => {
            dip_rect_to_physical(rect, dpi, client_offset).map_err(str::to_owned)?
        }
    };
    let region = unsafe {
        match shape {
            RegionShape::RoundedRect(dip) => {
                let diameter = dip_to_physical(dip.radius * 2.0, dpi).map_err(str::to_owned)?;
                CreateRoundRectRgn(
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    diameter,
                    diameter,
                )
            }
            RegionShape::Ellipse(_) => {
                CreateEllipticRgn(rect.left, rect.top, rect.right, rect.bottom)
            }
        }
    };
    if region.0.is_null() {
        Err("GDI region creation returned null".into())
    } else {
        Ok(OwnedRegion(region))
    }
}

fn shape_bounds(
    shape: RegionShape,
    dpi: u32,
    client_offset: (i32, i32),
) -> Result<[i32; 4], String> {
    let rect: DipRect = match shape {
        RegionShape::RoundedRect(rect) | RegionShape::Ellipse(rect) => rect,
    };
    let rect = dip_rect_to_physical(rect, dpi, client_offset).map_err(str::to_owned)?;
    Ok([rect.left, rect.top, rect.right, rect.bottom])
}
