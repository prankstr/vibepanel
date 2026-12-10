//! Backend factory and detection.
//!
//! Provides automatic compositor detection and backend instantiation.

use std::env;
use tracing::{debug, info};

use super::{
    CompositorBackend, GenericBackend, HyprlandBackend, MangoBackend, NiriBackend, SwayBackend,
    UmbrielBackend,
};

/// Backend kind enum for configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    /// MangoWC (uses Mango's JSON IPC socket).
    Mango,
    /// Hyprland compositor.
    Hyprland,
    /// Niri compositor.
    Niri,
    /// Sway and i3-compatible compositors (Miracle WM, Scroll).
    Sway,
    /// Umbriel compositor.
    Umbriel,
    /// Generic ext-workspace-v1 and wlr-foreign-toplevel-management, for
    /// compositors without native IPC (labwc, COSMIC, river, ...).
    Generic,
    /// Auto-detect from environment.
    Auto,
}

impl BackendKind {
    /// Parse a backend kind from a string (case-insensitive).
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "mango" | "mangowc" => BackendKind::Mango,
            "hyprland" => BackendKind::Hyprland,
            "niri" => BackendKind::Niri,
            "sway" | "miracle" | "miraclewm" | "scroll" => BackendKind::Sway,
            "umbriel" => BackendKind::Umbriel,
            "generic" => BackendKind::Generic,
            "auto" | "" => BackendKind::Auto,
            _ => BackendKind::Auto, // Unknown defaults to auto-detect
        }
    }
}

/// Detect the compositor backend from environment variables.
///
/// Detection order:
/// 1. UMBRIEL_SOCKET and Umbriel in XDG_CURRENT_DESKTOP → Umbriel
/// 2. HYPRLAND_INSTANCE_SIGNATURE → Hyprland
/// 3. NIRI_SOCKET → Niri
/// 4. SWAYSOCK → Sway
/// 5. MIRACLESOCK → Sway (Miracle WM supports i3 IPC)
/// 6. MANGO_INSTANCE_SIGNATURE → MangoWC
/// 7. UMBRIEL_SOCKET → Umbriel
/// 8. ext-workspace-v1 or wlr-foreign-toplevel-management advertised →
///    generic Wayland backend
/// 9. Default → MangoWC
pub fn detect_backend() -> BackendKind {
    detect_from_env(|key| env::var(key).ok())
}

fn detect_from_env(var: impl Fn(&str) -> Option<String>) -> BackendKind {
    // Nested Umbriel inherits its parent's socket variables. Require the desktop
    // match for priority so a leftover Umbriel socket can't override another session.
    let umbriel = var("UMBRIEL_SOCKET").is_some_and(|value| !value.is_empty());
    if umbriel
        && var("XDG_CURRENT_DESKTOP").is_some_and(|desktop| {
            desktop
                .split(':')
                .any(|name| name.eq_ignore_ascii_case("umbriel"))
        })
    {
        debug!("Detected Umbriel via UMBRIEL_SOCKET and XDG_CURRENT_DESKTOP");
        return BackendKind::Umbriel;
    }

    // Check for Hyprland
    if var("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        debug!("Detected Hyprland via HYPRLAND_INSTANCE_SIGNATURE");
        return BackendKind::Hyprland;
    }

    // Check for Niri
    if var("NIRI_SOCKET").is_some() {
        debug!("Detected Niri via NIRI_SOCKET");
        return BackendKind::Niri;
    }

    // Check for Sway
    if var("SWAYSOCK").is_some() {
        debug!("Detected Sway via SWAYSOCK");
        return BackendKind::Sway;
    }

    // Check for Miracle WM (uses same i3 IPC protocol as Sway)
    if var("MIRACLESOCK").is_some() {
        debug!("Detected Miracle WM via MIRACLESOCK");
        return BackendKind::Sway;
    }

    if var("MANGO_INSTANCE_SIGNATURE").is_some_and(|value| !value.is_empty()) {
        debug!("Detected MangoWC via MANGO_INSTANCE_SIGNATURE");
        return BackendKind::Mango;
    }

    // Umbriel also offers the generic protocols, so check it first.
    if umbriel {
        debug!("Detected Umbriel via UMBRIEL_SOCKET");
        return BackendKind::Umbriel;
    }

    let generic = [
        super::ext_workspace::MANAGER_INTERFACE,
        super::foreign_toplevel::MANAGER_INTERFACE,
    ];
    if super::wayland_loop::advertises_any(&generic) {
        debug!("No compositor-specific socket detected, using generic Wayland protocols");
        return BackendKind::Generic;
    }

    // Default to MangoWC
    debug!(
        "No compositor-specific socket or generic Wayland protocol detected, defaulting to MangoWC"
    );
    BackendKind::Mango
}

/// Create a compositor backend based on kind and config.
///
/// # Arguments
///
/// * `kind` - The backend kind to create (or Auto for detection).
///
/// # Returns
///
/// The resolved backend kind and a boxed backend implementation ready for use.
pub fn create_backend(kind: BackendKind) -> (BackendKind, Box<dyn CompositorBackend>) {
    let resolved_kind = if kind == BackendKind::Auto {
        detect_backend()
    } else {
        kind
    };

    info!("Creating compositor backend: {:?}", resolved_kind);

    let backend: Box<dyn CompositorBackend> = match resolved_kind {
        BackendKind::Mango => Box::new(MangoBackend::new()),
        BackendKind::Hyprland => Box::new(HyprlandBackend::new()),
        BackendKind::Niri => Box::new(NiriBackend::new()),
        BackendKind::Sway => Box::new(SwayBackend::new()),
        BackendKind::Umbriel => Box::new(UmbrielBackend::new()),
        BackendKind::Generic => Box::new(GenericBackend::new()),
        BackendKind::Auto => {
            // Should never reach here after resolution, but handle gracefully
            Box::new(MangoBackend::new())
        }
    };
    (resolved_kind, backend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_umbriel_prefers_the_current_desktop() {
        let detect = |desktop: &str, socket: &str, parent: Option<&str>| {
            detect_from_env(|key| match key {
                "XDG_CURRENT_DESKTOP" => Some(desktop.into()),
                "UMBRIEL_SOCKET" => Some(socket.into()),
                "NIRI_SOCKET" => parent.map(str::to_owned),
                _ => None,
            })
        };
        assert_eq!(
            detect("Wayland:Umbriel", "u", Some("n")),
            BackendKind::Umbriel
        );
        assert_eq!(detect("niri", "u", Some("n")), BackendKind::Niri);
        assert_eq!(detect("umbriel", "", Some("n")), BackendKind::Niri);
        assert_eq!(detect("", "u", None), BackendKind::Umbriel);
    }

    #[test]
    fn test_backend_kind_from_str() {
        assert_eq!(BackendKind::from_str("mango"), BackendKind::Mango);
        assert_eq!(BackendKind::from_str("MangoWC"), BackendKind::Mango);
        assert_eq!(BackendKind::from_str("hyprland"), BackendKind::Hyprland);
        assert_eq!(BackendKind::from_str("HYPRLAND"), BackendKind::Hyprland);
        assert_eq!(BackendKind::from_str("niri"), BackendKind::Niri);
        assert_eq!(BackendKind::from_str("Niri"), BackendKind::Niri);
        assert_eq!(BackendKind::from_str("sway"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("Sway"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("miracle"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("miraclewm"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("MiracleWM"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("scroll"), BackendKind::Sway);
        assert_eq!(BackendKind::from_str("Umbriel"), BackendKind::Umbriel);
        assert_eq!(BackendKind::from_str("generic"), BackendKind::Generic);
        assert_eq!(BackendKind::from_str("auto"), BackendKind::Auto);
        assert_eq!(BackendKind::from_str(""), BackendKind::Auto);
        assert_eq!(BackendKind::from_str("unknown"), BackendKind::Auto);
    }
}
