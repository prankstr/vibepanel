//! Compositor backend abstraction for workspace and window title tracking.
//!
//! This module provides a pluggable backend system for different Wayland compositors:
//! - MangoWC (via socket IPC with JSON protocol)
//! - Niri (via socket IPC with JSON protocol)
//! - Hyprland (via socket IPC with JSON protocol)
//! - Sway / Miracle WM / Scroll (via i3 IPC binary protocol over Unix socket)
//! - Umbriel (via socket IPC with JSON protocol)
//! - Any other compositor offering ext-workspace-v1 (workspaces, also merged
//!   over the Hyprland backend, see `ext_workspace::overlay`) and/or
//!   wlr-foreign-toplevel-management (window titles)
//!
//! The backend trait feeds both:
//! - `WorkspaceService` (workspace/tag state)
//! - the window title widget (focused window info)
//!
//! # Usage
//!
//! Services should use `CompositorManager::global()` to get a shared backend instance,
//! then register callbacks via `register_workspace_callback` and `register_window_callback`.

mod ext_workspace;
mod factory;
mod foreign_toplevel;
mod generic;
mod hyprland;
pub mod layout_names;
mod manager;
mod mango;
pub mod mango_layouts;
mod niri;
mod sway;
pub mod types;
mod umbriel;
pub mod visibility;
mod wayland_loop;

pub use factory::BackendKind;
pub use generic::GenericBackend;
pub use hyprland::HyprlandBackend;
pub use manager::CompositorManager;
pub use mango::MangoBackend;
pub use niri::NiriBackend;
pub use sway::SwayBackend;
pub use types::*; // Includes KeyboardLayoutInfo, KeyboardLayoutCallback
pub use umbriel::UmbrielBackend;
