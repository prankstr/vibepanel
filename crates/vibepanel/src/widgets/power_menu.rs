//! Power menu opened with `vibepanel power-menu`, e.g. from a keybind.
//!
//! A centered card with one tile per `[power] actions` entry over a dimmed
//! backdrop on the focused monitor. Clicking a tile, its number key, or Enter
//! once it has keyboard focus closes the menu and runs the action. Focus rings
//! stay hidden until the first arrow or Tab key, so an Enter right after
//! opening does nothing.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk::{self, Monitor};
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, EventControllerKey, Grid, Label,
    Orientation, Overlay,
};
use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use tr::tr;
use tracing::warn;

use crate::popover_tracker::PopoverTracker;
use crate::services::background_effect::attach_blur_surface_lifecycle;
use crate::services::compositor::CompositorManager;
use crate::services::config_manager::{ConfigManager, ThemeCallbackGuard};
use crate::services::icons::IconsService;
use crate::services::polkit_agent::PolkitAgent;
use crate::services::power::{self, PowerAction};
use crate::services::surfaces::{SHADOW_MARGIN, SurfaceStyleManager};
use crate::styles::{button, power_menu, surface};
use crate::widgets::layer_shell_popover::{
    AnimDirection, BarPopoverChrome, SurfaceAnimation, create_click_catcher, setup_esc_handler,
};

thread_local! {
    static INSTANCE: RefCell<Option<Rc<PowerMenu>>> = const { RefCell::new(None) };
}

pub struct PowerMenu {
    app: Application,
    /// Built on first open.
    surface: RefCell<Option<Rc<MenuSurface>>>,
}

impl PowerMenu {
    pub fn install(app: &Application) {
        let menu = Rc::new(Self {
            app: app.clone(),
            surface: RefCell::new(None),
        });
        INSTANCE.with(|cell| *cell.borrow_mut() = Some(menu));
    }

    pub fn global() -> Option<Rc<Self>> {
        INSTANCE.with(|cell| cell.borrow().clone())
    }

    pub fn show(&self) {
        // Never take exclusive keyboard focus from an authentication prompt.
        if PolkitAgent::global().is_active() {
            return;
        }
        let surface = self
            .surface
            .borrow_mut()
            .get_or_insert_with(|| MenuSurface::new(&self.app))
            .clone();
        surface.show();
    }

    pub fn hide(&self) {
        let surface = self.surface.borrow().clone();
        if let Some(surface) = surface {
            surface.hide();
        }
    }

    pub fn toggle(&self) {
        let open = self.surface.borrow().as_ref().is_some_and(|s| s.open.get());
        if open {
            self.hide();
        } else {
            self.show();
        }
    }
}

struct MenuSurface {
    window: ApplicationWindow,
    /// Created on show and destroyed on hide: a hidden fullscreen surface
    /// keeps its GPU buffers.
    backdrop: RefCell<Option<ApplicationWindow>>,
    anim: SurfaceAnimation,
    chrome: BarPopoverChrome,
    card: GtkBox,
    grid: Grid,
    /// Indexed by configured position, with empty slots for hidden actions.
    shortcuts: RefCell<Vec<Option<PowerAction>>>,
    /// Logically open, from show() until hide(), even while animating.
    open: Cell<bool>,
    _theme_callback_guard: ThemeCallbackGuard,
}

impl MenuSurface {
    fn new(app: &Application) -> Rc<Self> {
        let window = ApplicationWindow::builder()
            .application(app)
            .title(tr!("Power Menu"))
            .decorated(false)
            .resizable(false)
            .build();
        window.add_css_class(surface::LAYER_SHELL_POPOVER);
        window.init_layer_shell();
        window.set_namespace(Some("vibepanel-power-menu"));
        window.set_layer(Layer::Overlay);
        window.set_exclusive_zone(0);

        let card = GtkBox::new(Orientation::Vertical, 0);
        card.add_css_class(surface::POPOVER);
        card.add_css_class(surface::SURFACE_POPOVER);
        card.add_css_class(power_menu::CARD);
        card.set_halign(Align::Center);
        card.set_valign(Align::Center);
        let grid = Grid::new();
        grid.set_row_spacing(12);
        grid.set_column_spacing(12);
        grid.set_row_homogeneous(true);
        grid.set_column_homogeneous(true);
        card.append(&grid);

        let wrapper = GtkBox::new(Orientation::Vertical, 0);
        wrapper.add_css_class(surface::POPOVER_WRAPPER);
        // Focus rings stay hidden until keyboard navigation starts.
        wrapper.add_css_class(surface::NO_FOCUS);
        wrapper.set_margin_top(SHADOW_MARGIN);
        wrapper.set_margin_bottom(SHADOW_MARGIN);
        wrapper.set_margin_start(SHADOW_MARGIN);
        wrapper.set_margin_end(SHADOW_MARGIN);
        let anim = SurfaceAnimation::new();
        anim.shell().set_child(&card);
        wrapper.append(anim.shell());
        window.set_child(Some(&wrapper));

        let card_for_blur = card.clone();
        let theme_callback_guard = attach_blur_surface_lifecycle(
            &window,
            move |_: &ApplicationWindow| Some(card_for_blur.clone().upcast()),
            || ConfigManager::global().surface_border_radius() as i32,
        );

        let menu = Rc::new(Self {
            window,
            backdrop: RefCell::new(None),
            anim,
            chrome: BarPopoverChrome::default(),
            card,
            grid,
            shortcuts: RefCell::new(Vec::new()),
            open: Cell::new(false),
            _theme_callback_guard: theme_callback_guard,
        });

        {
            let menu_weak = Rc::downgrade(&menu);
            setup_esc_handler(&menu.window, move || {
                if let Some(menu) = menu_weak.upgrade() {
                    menu.hide();
                }
            });
        }
        {
            let menu_weak = Rc::downgrade(&menu);
            let quick_keys = EventControllerKey::new();
            quick_keys.connect_key_pressed(move |_, keyval, _, state| {
                let Some(menu) = menu_weak.upgrade() else {
                    return Propagation::Proceed;
                };
                let action = quick_key_index(keyval, state)
                    .and_then(|index| menu.shortcuts.borrow().get(index).copied().flatten());
                match action {
                    Some(action) => {
                        menu.run(action);
                        Propagation::Stop
                    }
                    None => Propagation::Proceed,
                }
            });
            menu.window.add_controller(quick_keys);
        }
        {
            let menu_weak = Rc::downgrade(&menu);
            menu.window.connect_close_request(move |_| {
                if let Some(menu) = menu_weak.upgrade() {
                    menu.hide();
                }
                Propagation::Stop
            });
        }

        menu
    }

    fn show(self: &Rc<Self>) {
        if self.open.get() {
            return;
        }
        self.sync_tiles();
        if self.shortcuts.borrow().iter().all(Option::is_none) {
            warn!("Power menu: none of the configured actions are available, not opening");
            return;
        }
        PopoverTracker::global().dismiss_active();
        self.open.set(true);
        SurfaceStyleManager::global().apply_pango_attrs_all(&self.card);

        // Always a fresh open, never reversing a close in flight: the menu must
        // map after the backdrop to stay above it on the shared Overlay layer.
        let monitor = focused_monitor();
        self.window.set_visible(false);
        self.window.set_monitor(monitor.as_ref());
        self.layout_tiles(monitor.as_ref());

        // Covers the bar too, unlike bar popovers' catchers, and on Overlay so
        // it also covers fullscreen windows. Created per open, so the namespace
        // can still be set.
        let backdrop = self
            .backdrop
            .borrow_mut()
            .get_or_insert_with(|| {
                let app = self
                    .window
                    .application()
                    .expect("power menu window must have an application");
                let menu_weak = Rc::downgrade(self);
                let catcher = create_click_catcher(&app, 0, move || {
                    if let Some(menu) = menu_weak.upgrade() {
                        menu.hide();
                    }
                });
                // Tinted, unlike other catchers. Its own namespace lets
                // compositors with layer rules (Hyprland, mango) blur it.
                catcher.add_css_class(power_menu::BACKDROP);
                catcher.set_namespace(Some("vibepanel-power-menu-backdrop"));
                catcher.set_layer(Layer::Overlay);
                catcher
            })
            .clone();
        backdrop.set_monitor(monitor.as_ref());
        backdrop.present();

        // Exclusive even on Hyprland (unlike popover_keyboard_mode()): opened
        // from a keybind, nothing else has focus to hand over, and blocking
        // other surfaces is fine for a modal menu.
        self.window.set_keyboard_mode(KeyboardMode::Exclusive);

        let generation = self.anim.next_generation();
        let menu_weak = Rc::downgrade(self);
        self.anim
            .present_hidden_then(&self.window, generation, move || {
                if let Some(menu) = menu_weak.upgrade() {
                    menu.animate(AnimDirection::Opening, generation);
                }
            });

        // present() focuses the first tile; clear it after mapping so nothing
        // has focus (and Enter does nothing) until keyboard navigation starts.
        self.chrome.prepare_keynav(&self.window);
    }

    fn hide(&self) {
        if !self.open.replace(false) {
            return;
        }
        // Releases the keyboard and restores focus-ring suppression.
        self.chrome.close(&self.window);
        if let Some(backdrop) = self.backdrop.borrow_mut().take() {
            // hide() can run from the backdrop's own click handler.
            backdrop.set_visible(false);
            glib::idle_add_local_once(move || backdrop.close());
        }
        let generation = self.anim.next_generation();
        self.animate(AnimDirection::Closing, generation);
    }

    fn animate(&self, direction: AnimDirection, generation: u32) {
        self.anim.run(
            direction,
            generation,
            &self.window,
            self.card.upcast_ref(),
            || {},
        );
    }

    /// Build tiles for the configured actions, unless they're already current.
    fn sync_tiles(self: &Rc<Self>) {
        let config = ConfigManager::global().config_snapshot();
        let actions = power::actions(&config.power);
        let shortcuts = menu_shortcuts(&config.power.actions, &actions);
        if *self.shortcuts.borrow() == shortcuts {
            return;
        }
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let visible = shortcuts
            .iter()
            .enumerate()
            .filter_map(|(slot, action)| action.map(|action| (slot, action)));
        for (index, (slot, action)) in visible.enumerate() {
            let tile = self.build_tile(action, slot);
            self.grid.attach(&tile, index as i32, 0, 1, 1);
        }
        *self.shortcuts.borrow_mut() = shortcuts;
    }

    fn layout_tiles(&self, monitor: Option<&Monitor>) {
        // Measure the styled buttons, independent of how the last open wrapped them.
        let tiles: Vec<_> =
            std::iter::successors(self.grid.first_child(), |w| w.next_sibling()).collect();
        let capacity = monitor.map_or(5, |monitor| {
            let width = |w: &gtk4::Widget| w.measure(Orientation::Horizontal, -1).1;
            let tile = tiles.iter().map(width).max().unwrap_or_default();
            let gap = self.grid.column_spacing() as i32;
            let padding = width(self.card.upcast_ref()) - width(self.grid.upcast_ref());
            let available = monitor.geometry().width() - padding - 2 * SHADOW_MARGIN;
            ((available + gap) / (tile + gap)).max(1) as usize
        });
        let columns = menu_columns(tiles.len(), capacity);
        for (index, tile) in tiles.iter().enumerate() {
            let col = (index % columns) as i32;
            let row = (index / columns) as i32;
            if self.grid.query_child(tile) != (col, row, 1, 1) {
                self.grid.remove(tile);
                self.grid.attach(tile, col, row, 1, 1);
            }
        }
    }

    /// Close the menu, then run `action`. Closing first keeps a screen locker
    /// from coming up under the menu.
    fn run(&self, action: PowerAction) {
        // The window stays clickable while it fades out: don't run twice.
        if !self.open.get() {
            return;
        }
        self.hide();
        power::execute(action);
    }

    fn build_tile(self: &Rc<Self>, action: PowerAction, index: usize) -> Button {
        let content = GtkBox::new(Orientation::Vertical, 8);
        content.set_halign(Align::Center);
        content.set_valign(Align::Center);
        // Sits slightly low (by half of this) to balance the key above it.
        content.set_margin_top(10);
        let icon = IconsService::global().create_icon(action.icon(), &[power_menu::TILE_ICON]);
        icon.widget().set_halign(Align::Center);
        content.append(&icon.widget());
        let label = Label::new(Some(&action.label()));
        label.add_css_class(power_menu::TILE_LABEL);
        content.append(&label);

        // Its quick key, centered since a round tile has no corner to put it in.
        let key = Label::new(Some(&(index + 1).to_string()));
        key.add_css_class(power_menu::TILE_KEY);
        key.set_halign(Align::Center);
        key.set_valign(Align::Start);
        key.set_can_target(false);
        let overlay = Overlay::new();
        overlay.set_child(Some(&content));
        overlay.add_overlay(&key);

        let tile = Button::new();
        tile.set_focus_on_click(false);
        tile.add_css_class(button::CARD);
        tile.add_css_class(power_menu::TILE);
        tile.set_child(Some(&overlay));

        let menu_weak = Rc::downgrade(self);
        tile.connect_clicked(move |_| {
            if let Some(menu) = menu_weak.upgrade() {
                menu.run(action);
            }
        });
        tile
    }
}

fn menu_shortcuts(configured: &[String], available: &[PowerAction]) -> Vec<Option<PowerAction>> {
    configured
        .iter()
        .map(|id| available.iter().copied().find(|action| action.id() == id))
        .collect()
}

/// Balance the rows so five tiles wrap to 3+2 rather than 4+1.
fn menu_columns(n: usize, capacity: usize) -> usize {
    let rows = n.div_ceil(capacity.clamp(1, 5));
    n.div_ceil(rows.max(1))
}

/// The configured index for a quick key: 1-6 on the main row or keypad. Shift is
/// allowed since some layouts (AZERTY) need it for digits; other modifiers
/// are left to their bindings.
fn quick_key_index(keyval: gdk::Key, state: gdk::ModifierType) -> Option<usize> {
    let blocked = gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK
        | gdk::ModifierType::SUPER_MASK
        | gdk::ModifierType::META_MASK
        | gdk::ModifierType::HYPER_MASK;
    if state.intersects(blocked) {
        return None;
    }
    let digit = match keyval {
        gdk::Key::_1 | gdk::Key::KP_1 => 1,
        gdk::Key::_2 | gdk::Key::KP_2 => 2,
        gdk::Key::_3 | gdk::Key::KP_3 => 3,
        gdk::Key::_4 | gdk::Key::KP_4 => 4,
        gdk::Key::_5 | gdk::Key::KP_5 => 5,
        gdk::Key::_6 | gdk::Key::KP_6 => 6,
        _ => return None,
    };
    Some(digit - 1)
}

/// The GDK monitor the user is working on, if the compositor reports it.
/// `None` lets the compositor pick.
fn focused_monitor() -> Option<Monitor> {
    let monitors = gdk::Display::default()?.monitors();
    if monitors.n_items() == 1 {
        return monitors.item(0).and_downcast::<Monitor>();
    }
    let name = CompositorManager::global().focused_output_name()?;
    (0..monitors.n_items())
        .filter_map(|i| monitors.item(i).and_downcast::<Monitor>())
        .find(|monitor| monitor.connector().as_deref() == Some(name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_row_up_to_five_then_balanced_rows() {
        for (n, capacity, columns) in [
            (1, 5, 1),
            (5, 5, 5),
            (6, 6, 3),
            (5, 4, 3),
            (4, 3, 2),
            (5, 2, 2),
        ] {
            assert_eq!(
                menu_columns(n, capacity),
                columns,
                "{n} tiles, capacity {capacity}"
            );
        }
    }

    #[test]
    fn hidden_hibernate_leaves_its_shortcut_unused() {
        use PowerAction::{Lock, Shutdown};
        let configured = ["hibernate", "lock", "shutdown"].map(String::from);
        assert_eq!(
            menu_shortcuts(&configured, &[Lock, Shutdown]),
            [None, Some(Lock), Some(Shutdown)]
        );
    }

    #[test]
    fn quick_keys_map_digits_to_tiles() {
        let none = gdk::ModifierType::empty();
        assert_eq!(quick_key_index(gdk::Key::_1, none), Some(0));
        assert_eq!(quick_key_index(gdk::Key::KP_6, none), Some(5));
        let ctrl = gdk::ModifierType::CONTROL_MASK;
        assert_eq!(quick_key_index(gdk::Key::_1, ctrl), None);
    }
}
