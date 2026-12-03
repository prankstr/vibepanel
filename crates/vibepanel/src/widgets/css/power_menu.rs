//! Power menu CSS.

/// Return power menu CSS.
pub fn css() -> &'static str {
    r#"
/* ===== POWER MENU ===== */

/* Other click catchers stay invisible; this one dims the screen while the
   menu is open. */
window.layer-shell-click-catcher.vp-click-catcher.power-menu-backdrop {
    background: rgba(0, 0, 0, 0.35);
}

.popover.power-menu {
    padding: 16px;
}

button.power-menu-tile {
    min-width: 104px;
    min-height: 104px;
    border-radius: var(--radius-widget-lg);
}

/* .icon-root sets its own font-size, so size the glyph here. */
.power-menu-tile-icon.icon-root {
    font-size: 32px;
}
.power-menu-tile-icon .icon {
    -gtk-icon-size: 32px;
}

.power-menu-tile-label {
    font-size: var(--font-size-md);
}

.power-menu-tile-key {
    margin: 8px 10px;
    font-size: var(--font-size-sm);
    color: var(--color-foreground-muted);
}
"#
}
