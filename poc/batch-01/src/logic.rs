//! Deterministic pure calculations shared by the UI and verification tests.

pub const ICON_COUNT: usize = 8;
pub const ICON_BASE: f32 = 40.0;
pub const ICON_MAX: f32 = 58.0;
pub const ICON_PITCH: f32 = 74.0;
pub const DOCK_HOST_WIDTH: f32 = 640.0;
pub const DOCK_HOST_HEIGHT: f32 = 120.0;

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
}
