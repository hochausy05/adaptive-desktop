//! Deterministic pure calculations shared by the UI and verification tests.

pub const ICON_COUNT: usize = 8;
pub const ICON_BASE: f32 = 40.0;
pub const ICON_MAX: f32 = 58.0;
pub const ICON_PITCH: f32 = 74.0;
pub const DOCK_HOST_WIDTH: f32 = 640.0;
pub const DOCK_HOST_HEIGHT: f32 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandState {
    Idle,
    Media,
    Notification,
    Controls,
}

impl IslandState {
    pub fn from_demo(value: &str) -> Self {
        match value {
            "media" => Self::Media,
            "notification" => Self::Notification,
            "controls" => Self::Controls,
            _ => Self::Idle,
        }
    }

    #[cfg(test)]
    pub fn next(self) -> Self {
        match self {
            Self::Idle => Self::Media,
            Self::Media => Self::Notification,
            Self::Notification => Self::Controls,
            Self::Controls => Self::Idle,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Media => "media",
            Self::Notification => "notification",
            Self::Controls => "controls",
        }
    }

    pub const fn geometry_dip(self) -> (i32, i32) {
        match self {
            Self::Idle => (76, 28),
            Self::Media => (320, 48),
            Self::Notification => (360, 88),
            Self::Controls => (320, 88),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DipRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegionShape {
    RoundedRect(DipRect),
    Ellipse(DipRect),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn dip_to_physical(dip: f32, dpi: u32) -> Result<i32, &'static str> {
    if dpi == 0 {
        return Err("DPI must be non-zero");
    }
    if !dip.is_finite() {
        return Err("DIP value must be finite");
    }
    let physical = (dip as f64 * dpi as f64 / 96.0).round();
    if physical < i32::MIN as f64 || physical > i32::MAX as f64 {
        return Err("physical coordinate is outside i32 range");
    }
    Ok(physical as i32)
}

pub fn dip_rect_to_physical(
    rect: DipRect,
    dpi: u32,
    window_client_offset: (i32, i32),
) -> Result<PhysicalRect, &'static str> {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return Err("region width and height must be positive");
    }
    let x = dip_to_physical(rect.x, dpi)?;
    let y = dip_to_physical(rect.y, dpi)?;
    let width = dip_to_physical(rect.width, dpi)?;
    let height = dip_to_physical(rect.height, dpi)?;
    let left = x
        .checked_add(window_client_offset.0)
        .ok_or("physical left coordinate overflow")?;
    let top = y
        .checked_add(window_client_offset.1)
        .ok_or("physical top coordinate overflow")?;
    Ok(PhysicalRect {
        left,
        top,
        right: left
            .checked_add(width)
            .ok_or("physical right coordinate overflow")?,
        bottom: top
            .checked_add(height)
            .ok_or("physical bottom coordinate overflow")?,
    })
}

pub fn dock_region_shapes() -> Vec<RegionShape> {
    let mut shapes = vec![RegionShape::RoundedRect(DipRect {
        x: 8.0,
        y: 24.0,
        width: 624.0,
        height: 68.0,
        radius: 22.0,
    })];
    for index in 0..ICON_COUNT {
        shapes.push(RegionShape::RoundedRect(DipRect {
            x: 24.0 + index as f32 * ICON_PITCH,
            y: 20.0,
            width: ICON_MAX,
            height: ICON_MAX,
            radius: 10.0,
        }));
    }
    shapes
}

pub fn orb_region_shapes() -> Vec<RegionShape> {
    vec![RegionShape::Ellipse(DipRect {
        x: 12.0,
        y: 12.0,
        width: 40.0,
        height: 40.0,
        radius: 20.0,
    })]
}

pub fn island_region_shapes(state: IslandState) -> Vec<RegionShape> {
    let (width, height) = state.geometry_dip();
    vec![RegionShape::RoundedRect(DipRect {
        x: (392 - width) as f32 / 2.0,
        y: 12.0,
        width: width as f32,
        height: height as f32,
        radius: height.min(48) as f32 / 2.0,
    })]
}

pub fn hub_region_shapes() -> Vec<RegionShape> {
    vec![RegionShape::RoundedRect(DipRect {
        x: 4.0,
        y: 12.0,
        width: 342.0,
        height: 44.0,
        radius: 18.0,
    })]
}

pub fn top_host_region_shapes(state: IslandState) -> Vec<RegionShape> {
    let (width, height) = state.geometry_dip();
    vec![
        RegionShape::Ellipse(DipRect {
            x: 12.0,
            y: 12.0,
            width: 40.0,
            height: 40.0,
            radius: 20.0,
        }),
        RegionShape::RoundedRect(DipRect {
            x: (1920 - width) as f32 / 2.0,
            y: 12.0,
            width: width as f32,
            height: height as f32,
            radius: height.min(48) as f32 / 2.0,
        }),
        RegionShape::RoundedRect(DipRect {
            x: 1560.0,
            y: 12.0,
            width: 344.0,
            height: 44.0,
            radius: 18.0,
        }),
    ]
}

pub fn window_size_dip(role: &str) -> Option<(u32, u32)> {
    match role {
        "dock" => Some((640, 120)),
        "orb" => Some((64, 64)),
        "island" => Some((392, 112)),
        "hub" => Some((350, 72)),
        "top-host" => Some((1920, 112)),
        "settings" => Some((560, 360)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct DockIconFrame {
    pub scale: f32,
    pub x_offset: f32,
    pub y: f32,
    pub size: f32,
}

pub fn dock_hover_frame(pointer_x: Option<f32>, index: usize) -> DockIconFrame {
    let center = 44.0 + index as f32 * ICON_PITCH;
    let Some(pointer_x) =
        pointer_x.filter(|x| x.is_finite() && (0.0..=DOCK_HOST_WIDTH).contains(x))
    else {
        return DockIconFrame {
            scale: 1.0,
            x_offset: 0.0,
            y: 38.0,
            size: ICON_BASE,
        };
    };
    let distance = (pointer_x - center).abs();
    let t = (distance / 148.0).clamp(0.0, 1.0);
    let eased = t * t * (3.0 - 2.0 * t);
    let scale = 1.0 + 0.45 * (1.0 - eased);
    let displacement = (scale - 1.0) * 12.0;
    let x_offset = if center < pointer_x {
        -displacement
    } else if center > pointer_x {
        displacement
    } else {
        0.0
    };
    let size = (ICON_BASE * scale).min(ICON_MAX);
    DockIconFrame {
        scale,
        x_offset,
        y: 78.0 - size,
        size,
    }
}

pub fn renderer_feature(name: &str) -> Option<&'static str> {
    match name {
        "software" => Some("renderer-software"),
        "skia-software" => Some("renderer-skia-software"),
        "skia" => Some("renderer-skia"),
        "femtovg" => Some("renderer-femtovg"),
        _ => None,
    }
}

pub fn renderer_name(name: &str) -> Option<&'static str> {
    match name {
        "software" => Some("software"),
        "skia-software" => Some("skia-software"),
        "skia" => Some("skia"),
        "femtovg" => Some("femtovg"),
        _ => None,
    }
}

pub fn expected_window_count(topology: &str, settings_open: bool) -> Option<usize> {
    topology_roles(topology, settings_open).map(|roles| roles.len())
}

pub fn topology_roles(topology: &str, settings_open: bool) -> Option<Vec<&'static str>> {
    let mut roles = match topology {
        "separate" => vec!["dock-hd", "dock-2k", "orb", "island", "hub"],
        "grouped" => vec!["dock-hd", "dock-2k", "top-host"],
        _ => return None,
    };
    if settings_open {
        roles.push("settings");
    }
    Some(roles)
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct DockEnvelope {
    pub width: f32,
    pub height: f32,
}

pub fn dock_safe_envelope() -> DockEnvelope {
    // Includes 40px body height, icon hover, tooltip and 12px clear margin.
    DockEnvelope {
        width: DOCK_HOST_WIDTH.max(24.0 + 7.0 * ICON_PITCH + ICON_MAX + 12.0),
        height: DOCK_HOST_HEIGHT.max(12.0 + ICON_MAX + 12.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_peak_is_centered_and_bounded() {
        let peak = dock_hover_frame(Some(44.0), 0);
        assert!((peak.size - ICON_MAX).abs() < 0.01);
        assert!(peak.size <= ICON_MAX);
        assert_eq!(dock_hover_frame(None, 0).size, ICON_BASE);
    }

    #[test]
    fn neighbors_scale_down_with_distance_and_move_away() {
        let near = dock_hover_frame(Some(44.0), 1);
        let far = dock_hover_frame(Some(44.0), 2);
        assert!(near.scale > far.scale);
        assert!(near.x_offset > 0.0);
    }

    #[test]
    fn dock_envelope_contains_all_eight_icon_slots() {
        let bounds = dock_safe_envelope();
        assert!(bounds.width >= 24.0 + 7.0 * ICON_PITCH + ICON_MAX + 12.0);
        assert!(bounds.height >= 12.0 + ICON_MAX + 12.0);
    }

    #[test]
    fn renderer_mapping_is_explicit() {
        assert_eq!(renderer_feature("software"), Some("renderer-software"));
        assert_eq!(
            renderer_feature("skia-software"),
            Some("renderer-skia-software")
        );
        assert_eq!(renderer_feature("skia"), Some("renderer-skia"));
        assert_eq!(renderer_feature("femtovg"), Some("renderer-femtovg"));
        assert_eq!(renderer_feature("fallback"), None);
    }

    #[test]
    fn topology_window_counts_include_on_demand_settings() {
        assert_eq!(expected_window_count("separate", false), Some(5));
        assert_eq!(expected_window_count("separate", true), Some(6));
        assert_eq!(expected_window_count("grouped", false), Some(3));
        assert_eq!(expected_window_count("grouped", true), Some(4));
        assert_eq!(expected_window_count("other", false), None);
    }

    #[test]
    fn topology_maps_the_same_components_into_separate_or_grouped_hwnds() {
        assert_eq!(
            topology_roles("separate", false).unwrap(),
            vec!["dock-hd", "dock-2k", "orb", "island", "hub"]
        );
        assert_eq!(
            topology_roles("grouped", false).unwrap(),
            vec!["dock-hd", "dock-2k", "top-host"]
        );
        assert_eq!(
            topology_roles("grouped", true).unwrap(),
            vec!["dock-hd", "dock-2k", "top-host", "settings"]
        );
    }

    #[test]
    fn dip_conversion_scales_and_rounds_using_window_dpi() {
        assert_eq!(dip_to_physical(96.0, 144), Ok(144));
        assert_eq!(dip_to_physical(1.0, 120), Ok(1));
        assert_eq!(dip_to_physical(-8.0, 192), Ok(-16));
    }

    #[test]
    fn invalid_dpi_and_geometry_are_rejected() {
        assert!(dip_to_physical(1.0, 0).is_err());
        assert!(dip_to_physical(f32::NAN, 96).is_err());
        assert!(
            dip_rect_to_physical(
                DipRect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 1.0,
                    radius: 0.0
                },
                96,
                (0, 0)
            )
            .is_err()
        );
    }

    #[test]
    fn window_client_offset_is_added_after_dpi_conversion() {
        let rect = dip_rect_to_physical(
            DipRect {
                x: 8.0,
                y: 24.0,
                width: 624.0,
                height: 68.0,
                radius: 22.0,
            },
            144,
            (7, 31),
        )
        .unwrap();
        assert_eq!(
            rect,
            PhysicalRect {
                left: 19,
                top: 67,
                right: 955,
                bottom: 169
            }
        );
    }

    #[test]
    fn dock_region_includes_body_and_eight_icon_overhangs() {
        let regions = dock_region_shapes();
        assert_eq!(regions.len(), 9);
        assert!(matches!(regions[0], RegionShape::RoundedRect(_)));
        let RegionShape::RoundedRect(last) = regions[8] else {
            panic!("icon shape expected")
        };
        assert_eq!(last.x + last.width, 600.0);
        assert_eq!(last.y, 20.0);
    }

    #[test]
    fn orb_region_is_the_visible_ellipse_only() {
        let shapes = orb_region_shapes();
        let [RegionShape::Ellipse(orb)] = shapes.as_slice() else {
            panic!("ellipse expected")
        };
        assert_eq!(
            (orb.x, orb.y, orb.width, orb.height),
            (12.0, 12.0, 40.0, 40.0)
        );
    }

    #[test]
    fn island_region_tracks_all_four_states_and_centering() {
        let expected = [(76.0, 28.0), (320.0, 48.0), (360.0, 88.0), (320.0, 88.0)];
        for (state, (width, height)) in [
            IslandState::Idle,
            IslandState::Media,
            IslandState::Notification,
            IslandState::Controls,
        ]
        .into_iter()
        .zip(expected)
        {
            let shapes = island_region_shapes(state);
            let [RegionShape::RoundedRect(rect)] = shapes.as_slice() else {
                panic!("rounded island expected")
            };
            assert_eq!((rect.width, rect.height), (width, height));
            assert_eq!(rect.x + rect.width / 2.0, 196.0);
        }
    }

    #[test]
    fn island_state_cycle_returns_to_idle() {
        assert_eq!(IslandState::Idle.next(), IslandState::Media);
        assert_eq!(IslandState::Media.next(), IslandState::Notification);
        assert_eq!(IslandState::Notification.next(), IslandState::Controls);
        assert_eq!(IslandState::Controls.next(), IslandState::Idle);
    }

    #[test]
    fn hub_region_matches_the_visible_surface() {
        let shapes = hub_region_shapes();
        let [RegionShape::RoundedRect(hub)] = shapes.as_slice() else {
            panic!("rounded hub expected")
        };
        assert_eq!(
            (hub.x, hub.y, hub.width, hub.height),
            (4.0, 12.0, 342.0, 44.0)
        );
    }

    #[test]
    fn grouped_region_union_contains_only_the_three_visible_surfaces() {
        let regions = top_host_region_shapes(IslandState::Idle);
        assert_eq!(regions.len(), 3);
        assert!(matches!(regions[0], RegionShape::Ellipse(_)));
        assert!(matches!(regions[1], RegionShape::RoundedRect(_)));
        assert!(matches!(regions[2], RegionShape::RoundedRect(_)));
    }

    #[test]
    fn window_native_dimensions_match_slint_logical_sizes() {
        assert_eq!(window_size_dip("dock"), Some((640, 120)));
        assert_eq!(window_size_dip("orb"), Some((64, 64)));
        assert_eq!(window_size_dip("island"), Some((392, 112)));
        assert_eq!(window_size_dip("hub"), Some((350, 72)));
        assert_eq!(window_size_dip("top-host"), Some((1920, 112)));
        assert_eq!(window_size_dip("settings"), Some((560, 360)));
        assert_eq!(window_size_dip("unknown"), None);
    }
}
