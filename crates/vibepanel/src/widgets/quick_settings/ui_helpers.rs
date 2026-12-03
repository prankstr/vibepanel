//! Quick Settings UI helpers - shared card/row builders.
//!
//! Provides reusable UI builders for the quick settings control center panels.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::components::run_row_action;
use crate::services::icons::{IconHandle, IconsService};
use crate::services::tooltip::set_tooltip;
use crate::styles::{button, color, icon, qs, row, state};
use crate::widgets::base::add_ripple_to_row;
use crate::widgets::layer_shell_popover::animate_reveal;
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation, Overlay, Popover,
    Revealer, SelectionMode, ToggleButton,
};

/// Base state for expandable cards (Wi-Fi, Bluetooth, VPN).
///
/// This struct contains the common fields shared by all expandable cards
/// in the Quick Settings panel. Card-specific state should be stored
/// separately and composed with this base.
#[derive(Default)]
pub struct ExpandableCardBase {
    /// The toggle button for power on/off.
    pub toggle: RefCell<Option<ToggleButton>>,
    /// The card icon handle for dynamic updates.
    pub card_icon: RefCell<Option<IconHandle>>,
    /// The subtitle label showing current status.
    pub subtitle: RefCell<Option<Label>>,
    /// The list box containing items (networks/devices/connections).
    pub list_box: RefCell<Option<ListBox>>,
    /// The revealer for accordion expand/collapse.
    pub revealer: RefCell<Option<Revealer>>,
    /// The arrow icon handle for expand indicator.
    pub arrow: RefCell<Option<IconHandle>>,
    /// The open row menu, whose row list rebuilds keep.
    pub open_row_menu: Rc<OpenRowMenu>,
}

impl ExpandableCardBase {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The open row menu's row, reused across a list rebuild.
pub struct KeptRow {
    pub key: String,
    pub row: ListBoxRow,
}

/// Tracks the open row menu so list rebuilds can keep its row; removing the
/// row would close the menu. Each menu's key names its item and the state its
/// actions depend on.
#[derive(Default)]
pub struct OpenRowMenu {
    menu: RefCell<Option<(String, gtk4::glib::WeakRef<ListBoxRow>)>>,
}

impl OpenRowMenu {
    /// The open menu's row. Populating reuses it only for an item with the
    /// same key; otherwise the row is dropped and the menu closes.
    pub fn row_to_keep(&self) -> Option<KeptRow> {
        let menu = self.menu.borrow();
        let (key, row) = menu.as_ref()?;
        Some(KeptRow {
            key: key.clone(),
            row: row.upgrade()?,
        })
    }

    fn opened(&self, key: String, row: &ListBoxRow) {
        *self.menu.borrow_mut() = Some((key, row.downgrade()));
    }

    fn closed(&self) {
        self.menu.borrow_mut().take();
    }
}

/// Replace the rows of `list_box` with `rows`. A row already in the list
/// stays attached (keeping its popover open); the rest are inserted around it.
/// Assumes at most one row of `rows` is already in the list.
pub fn set_list_rows(list_box: &ListBox, rows: &[ListBoxRow]) {
    let mut child = list_box.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        let keep = widget
            .downcast_ref::<ListBoxRow>()
            .is_some_and(|row| rows.contains(row));
        if !keep {
            list_box.remove(&widget);
        }
    }

    for (position, row) in rows.iter().enumerate() {
        if row.parent().as_ref() != Some(list_box.upcast_ref()) {
            list_box.insert(row, position as i32);
        }
    }
}

/// Trait for expandable card state types.
///
/// This trait provides access to the common base fields and allows
/// the AccordionManager to work with different card types uniformly.
pub trait ExpandableCard {
    /// Get a reference to the base state.
    fn base(&self) -> &ExpandableCardBase;
}

/// Set the active state styling on an icon handle's backend widget.
///
/// When active, applies `qs-icon-active` and removes `vp-primary`.
/// When inactive, removes `qs-icon-active` and adds `vp-primary`.
///
/// This uses IconHandle's tracked CSS class methods so the state survives
/// theme switches (when the backend widget is recreated).
pub fn set_icon_active(icon_handle: &IconHandle, active: bool) {
    if active {
        icon_handle.add_css_class(state::ICON_ACTIVE);
        icon_handle.remove_css_class(color::PRIMARY);
    } else {
        icon_handle.remove_css_class(state::ICON_ACTIVE);
        icon_handle.add_css_class(color::PRIMARY);
    }
}

/// Set the active state styling on a subtitle label.
///
/// When active, applies `qs-subtitle-active` (accent color).
/// When inactive, removes `qs-subtitle-active`.
pub fn set_subtitle_active(label: &Label, active: bool) {
    if active {
        label.add_css_class(state::SUBTITLE_ACTIVE);
    } else {
        label.remove_css_class(state::SUBTITLE_ACTIVE);
    }
}

pub fn device_subtitle(
    description: &str,
    port_description: Option<&str>,
    form_factor: Option<&str>,
) -> Option<String> {
    port_description
        .and_then(|subtitle| meaningful_device_subtitle(description, subtitle))
        .map(str::to_owned)
        .or_else(|| {
            form_factor
                .and_then(|factor| meaningful_device_subtitle(description, factor))
                .map(title_case_device_hint)
        })
}

pub fn audio_output_icon_name(
    device_icon_name: Option<&str>,
    form_factor: Option<&str>,
) -> &'static str {
    form_factor
        .and_then(audio_form_factor_icon)
        .or_else(|| device_icon_name.and_then(audio_icon_family))
        .unwrap_or("audio-card-symbolic")
}

pub fn audio_input_icon_name(form_factor: Option<&str>) -> &'static str {
    match form_factor.map(str::trim).map(str::to_ascii_lowercase) {
        Some(form_factor)
            if matches!(form_factor.as_str(), "headset" | "hands-free" | "handsfree") =>
        {
            "audio-headset"
        }
        _ => "audio-input-microphone-symbolic",
    }
}

fn audio_icon_family(icon_name: &str) -> Option<&'static str> {
    let icon_name = icon_name.trim();

    [
        ("audio-headphones", "audio-headphones"),
        ("audio-headset", "audio-headset"),
        ("audio-speakers", "audio-speakers"),
        ("audio-card", "audio-card-symbolic"),
    ]
    .into_iter()
    .find_map(|(family, canonical)| {
        icon_name
            .strip_prefix(family)
            .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with('-'))
            .then_some(canonical)
    })
}

fn audio_form_factor_icon(form_factor: &str) -> Option<&'static str> {
    match form_factor.trim().to_ascii_lowercase().as_str() {
        "headphone" | "headphones" => Some("audio-headphones"),
        "headset" | "hands-free" | "handsfree" => Some("audio-headset"),
        "speaker" | "speakers" => Some("audio-speakers"),
        _ => None,
    }
}

pub(super) fn create_device_row(
    description: &str,
    subtitle: Option<&str>,
    icon_name: Option<&str>,
    is_default: bool,
) -> ListBoxRow {
    let list_row = ListBoxRow::new();
    list_row.add_css_class(row::QS);
    list_row.add_css_class(row::BASE);

    let content = GtkBox::new(Orientation::Horizontal, 6);
    content.add_css_class(row::QS_CONTENT);

    if let Some(icon_name) = icon_name {
        let icon_handle = IconsService::global()
            .create_icon(icon_name, &[icon::TEXT, row::QS_ICON, color::PRIMARY]);
        icon_handle.widget().set_valign(Align::Center);
        content.append(&icon_handle.widget());
    }

    let labels = GtkBox::new(Orientation::Vertical, 2);
    labels.set_hexpand(true);

    let title = Label::new(Some(description));
    title.set_xalign(0.0);
    title.set_ellipsize(EllipsizeMode::End);
    title.set_single_line_mode(true);
    title.set_width_chars(22);
    title.set_max_width_chars(22);
    title.add_css_class(row::QS_TITLE);
    title.add_css_class(color::PRIMARY);
    labels.append(&title);

    if let Some(subtitle) = subtitle {
        let label = Label::new(Some(subtitle));
        label.set_xalign(0.0);
        label.set_ellipsize(EllipsizeMode::End);
        label.set_single_line_mode(true);
        label.add_css_class(row::QS_SUBTITLE);
        label.add_css_class(color::MUTED);
        labels.append(&label);
    }

    content.append(&labels);

    if is_default {
        let overlay = Overlay::new();
        overlay.set_valign(Align::Center);
        overlay.set_margin_end(8);

        let background = GtkBox::new(Orientation::Horizontal, 0);
        background.add_css_class(row::QS_INDICATOR_BG);
        overlay.set_child(Some(&background));

        let indicator =
            IconsService::global().create_icon("object-select-symbolic", &[row::QS_INDICATOR]);
        indicator.widget().set_halign(Align::Center);
        indicator.widget().set_valign(Align::Center);
        overlay.add_overlay(&indicator.widget());
        content.append(&overlay);
    } else {
        let indicator = GtkBox::new(Orientation::Horizontal, 0);
        indicator.set_valign(Align::Center);
        indicator.set_margin_end(8);
        indicator.add_css_class(row::QS_RADIO_INDICATOR);
        content.append(&indicator);
    }

    add_ripple_to_row(&list_row, &content);
    list_row.set_activatable(true);
    list_row.set_focusable(true);

    list_row
}

fn meaningful_device_subtitle<'a>(description: &str, subtitle: &'a str) -> Option<&'a str> {
    let subtitle = subtitle.trim();
    if subtitle.is_empty() || subtitle.eq_ignore_ascii_case(description.trim()) {
        return None;
    }

    Some(subtitle)
}

fn title_case_device_hint(value: &str) -> String {
    value
        .split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Build a subtitle with an error-colored primary word followed by muted dot-separated parts.
pub fn build_error_subtitle(error_word: &str, extra_parts: &[&str]) -> GtkBox {
    use gtk4::pango::EllipsizeMode;

    let hbox = GtkBox::new(Orientation::Horizontal, 0);

    // Primary word in error color
    let error_label = Label::new(Some(error_word));
    error_label.add_css_class(color::ERROR);
    error_label.add_css_class(row::QS_SUBTITLE);
    hbox.append(&error_label);

    // Remaining parts in muted color
    if !extra_parts.is_empty() {
        let rest = format!(" \u{2022} {}", extra_parts.join(" \u{2022} "));
        let rest_label = Label::new(Some(&rest));
        rest_label.add_css_class(color::MUTED);
        rest_label.add_css_class(row::QS_SUBTITLE);
        rest_label.set_ellipsize(EllipsizeMode::End);
        hbox.append(&rest_label);
    }

    hbox
}

/// Build a subtitle widget with an accent-colored primary word followed by muted parts.
///
/// Creates an HBox containing:
/// - Primary word label with accent color (e.g., "Connected", "Active")
/// - " · part1 · part2 · ..." label with muted color
///
/// Used for Wi-Fi, Ethernet, Bluetooth, and VPN rows.
pub fn build_accent_subtitle(accent_word: &str, extra_parts: &[&str]) -> GtkBox {
    use gtk4::pango::EllipsizeMode;

    let hbox = GtkBox::new(Orientation::Horizontal, 0);

    // Primary word in accent color
    let accent_label = Label::new(Some(accent_word));
    accent_label.add_css_class(color::ACCENT);
    accent_label.add_css_class(row::QS_SUBTITLE);
    hbox.append(&accent_label);

    // Remaining parts in muted color
    if !extra_parts.is_empty() {
        let rest = format!(" \u{2022} {}", extra_parts.join(" \u{2022} "));
        let rest_label = Label::new(Some(&rest));
        rest_label.add_css_class(color::MUTED);
        rest_label.add_css_class(row::QS_SUBTITLE);
        rest_label.set_ellipsize(EllipsizeMode::End);
        hbox.append(&rest_label);
    }

    hbox
}

/// Manages accordion behavior for expandable cards within a single row.
///
/// Each row of cards gets its own `AccordionManager` instance, so cards in
/// different rows are independent. When a card is expanded, all other cards
/// **in the same row** collapse (see [`Self::collapse_others`]).
pub struct AccordionManager {
    /// Registered expandable cards (stored as trait objects).
    cards: RefCell<Vec<Rc<dyn ExpandableCard>>>,
}

impl AccordionManager {
    /// Create a new accordion manager.
    pub fn new() -> Self {
        Self {
            cards: RefCell::new(Vec::new()),
        }
    }

    /// Register an expandable card trait object with the accordion.
    pub fn register_dyn(&self, card: Rc<dyn ExpandableCard>) {
        self.cards.borrow_mut().push(card);
    }

    /// Collapse all cards except the one with the given revealer.
    ///
    /// This should be called when a card is about to expand.
    ///
    /// With `animate`, the others slide shut while the expanding card slides
    /// open, so the popover's total height moves steadily instead of dropping
    /// and growing back. Their details turn transparent at once, so only
    /// empty space closes, and they move below the expanding card, so its
    /// details always slide in from the top with nothing over them.
    /// Otherwise they collapse instantly.
    pub fn collapse_others(&self, except_revealer: &Revealer, animate: bool) {
        for card in self.cards.borrow().iter() {
            let base = card.base();
            if let Some(revealer) = base.revealer.borrow().as_ref() {
                // Skip the card that's being expanded
                if revealer == except_revealer {
                    continue;
                }
                // Collapse this card if it's expanded
                if revealer.reveals_child() {
                    if animate {
                        hide_until_collapsed(revealer);
                        move_below(revealer, except_revealer);
                        animate_reveal(revealer, false);
                    } else {
                        collapse_revealer_instant(revealer);
                    }
                    if let Some(arrow) = base.arrow.borrow().as_ref() {
                        arrow.widget().remove_css_class(state::EXPANDED);
                    }
                } else if animate && revealer.is_child_revealed() {
                    // Already closing, e.g. its own expander was just clicked.
                    hide_until_collapsed(revealer);
                    move_below(revealer, except_revealer);
                }
            }
        }
    }

    /// Set up accordion behavior with an optional post-toggle callback.
    ///
    /// The callback is invoked after the revealer and arrow state are updated.
    /// The callback receives `true` if expanding, `false` if collapsing.
    ///
    /// Use this for cards that need custom behavior on expand/collapse,
    /// such as updating a subtitle label.
    pub fn setup_expander_with_callback(
        accordion: &Rc<Self>,
        card: &Rc<dyn ExpandableCard>,
        expander_btn: &Button,
        on_toggle: Option<Rc<dyn Fn(bool)>>,
    ) -> gtk4::glib::SignalHandlerId {
        let accordion = Rc::clone(accordion);
        let revealer = card.base().revealer.borrow().clone();
        let arrow = card.base().arrow.borrow().clone();

        expander_btn.connect_clicked(move |_| {
            let Some(revealer) = revealer.as_ref() else {
                return;
            };

            let expanding = !revealer.reveals_child();

            // Collapse other cards first (accordion behavior)
            if expanding {
                accordion.collapse_others(revealer, true);
            }

            animate_reveal(revealer, expanding);

            if let Some(ref arrow) = arrow {
                if expanding {
                    arrow.widget().add_css_class(state::EXPANDED);
                } else {
                    arrow.widget().remove_css_class(state::EXPANDED);
                }
            }

            // Invoke custom callback if provided
            if let Some(ref callback) = on_toggle {
                callback(expanding);
            }
        })
    }
}

impl Default for AccordionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Add a placeholder row to a list box (e.g., "No networks found").
pub fn add_placeholder_row(list_box: &ListBox, text: &str) {
    let label = Label::new(Some(text));
    label.add_css_class(qs::MUTED_LABEL);
    label.add_css_class(color::MUTED);
    label.set_xalign(0.0);

    let list_row = ListBoxRow::new();
    list_row.set_child(Some(&label));
    list_row.set_activatable(false);
    list_box.append(&list_row);
}

/// Create a hamburger menu button for list rows with multiple actions.
///
/// Returns the button and its icon handle. The icon handle can be used to
/// toggle the `expanded` CSS class for rotation animation when the popover
/// opens and closes.
///
/// # CSS Classes Applied
///
/// - `.qs-row-menu-button` and `.vp-btn-reset` on the button
/// - `.qs-row-menu-icon` on the menu icon
pub fn create_row_menu_button() -> (Button, IconHandle) {
    let menu_btn = crate::widgets::base::vp_button();
    menu_btn.set_has_frame(false);
    menu_btn.add_css_class(row::QS_MENU_BUTTON);
    menu_btn.add_css_class(button::RESET);

    // Use IconsService so Material mapping is applied
    let icons = IconsService::global();
    let icon_handle = icons.create_icon("open-menu-symbolic", &[row::QS_MENU_ICON, color::PRIMARY]);

    // Center the icon within the button's hover area
    let icon_widget = icon_handle.widget();
    icon_widget.set_halign(gtk4::Align::Center);
    icon_widget.set_valign(gtk4::Align::Center);
    menu_btn.set_child(Some(&icon_widget));

    (menu_btn, icon_handle)
}

/// Close and detach a row menu before its parent button can be removed.
pub fn close_row_menu_popover(popover: &Popover) {
    if popover.parent().is_none() {
        return;
    }

    popover.popdown();
    if popover.parent().is_some() {
        popover.unparent();
    }
}

/// Attach and present a row menu with cleanup for dynamic list rebuilds.
/// `menu_key` identifies the row's item and the state its actions depend on.
pub fn present_row_menu_popover(
    popover: &Popover,
    button: &Button,
    menu_icon: &impl IsA<gtk4::Widget>,
    open_row_menu: &Rc<OpenRowMenu>,
    menu_key: String,
) {
    popover.set_parent(button);
    if let Some(row) = button
        .ancestor(ListBoxRow::static_type())
        .and_downcast::<ListBoxRow>()
    {
        open_row_menu.opened(menu_key, &row);
    }

    let menu_icon = menu_icon.as_ref();
    menu_icon.add_css_class(state::EXPANDED);
    let unmap_handler = Rc::new(RefCell::new(None));
    let popover_weak = popover.downgrade();
    let id = button.connect_unmap(move |_| {
        if let Some(popover) = popover_weak.upgrade() {
            close_row_menu_popover(&popover);
        }
    });
    *unmap_handler.borrow_mut() = Some(id);

    let icon_for_close = menu_icon.clone();
    let button_weak = button.downgrade();
    let unmap_handler_for_close = Rc::clone(&unmap_handler);
    let open_row_menu = Rc::clone(open_row_menu);
    popover.connect_closed(move |popover| {
        if let Some(button) = button_weak.upgrade()
            && let Some(id) = unmap_handler_for_close.borrow_mut().take()
        {
            button.disconnect(id);
        }
        icon_for_close.remove_css_class(state::EXPANDED);
        if popover.parent().is_some() {
            popover.unparent();
        }
        open_row_menu.closed();
    });

    popover.popup();
}

/// Create a menu action button for row context menus.
///
/// Use this inside popover menus created from `create_row_menu_button`.
/// The button has a left-aligned label and ghost styling.
///
/// # CSS Classes Applied
///
/// - `.qs-row-menu-item` and `.vp-btn-ghost` on the button
/// - `.vp-primary` on the label
pub fn create_row_menu_action<F>(label_text: &str, on_click: F) -> Button
where
    F: Fn() + 'static,
{
    let btn = crate::widgets::base::vp_button();
    btn.set_has_frame(false);
    btn.set_focus_on_click(false);
    btn.add_css_class(qs::ROW_MENU_ITEM);
    btn.add_css_class(button::GHOST);

    let lbl = Label::new(Some(label_text));
    lbl.set_xalign(0.0);
    lbl.add_css_class(color::PRIMARY);
    btn.set_child(Some(&lbl));

    btn.connect_clicked(move |_| {
        on_click();
    });

    btn
}

/// Collapse a revealer instantly without animation.
///
/// This temporarily sets the transition duration to 0, collapses the revealer,
/// then restores the original duration. Used where a card closes without
/// a visible transition: row rebuilds, closing every card, and accordion
/// swaps with animations off.
pub fn collapse_revealer_instant(revealer: &Revealer) {
    if revealer.reveals_child() {
        let old_dur = revealer.transition_duration();
        revealer.set_transition_duration(0);
        revealer.set_reveal_child(false);
        revealer.set_transition_duration(old_dur);
    }
}

const HIDE_UNTIL_COLLAPSED_HOOK_KEY: &str = "vibepanel-hide-until-collapsed-hook";

/// Move `closing` to just below `opening` in the box they share. A closing
/// card above the opening one would otherwise shrink over its details: they
/// would stand still and seem uncovered instead of sliding in. `closing` is
/// transparent and `opening` usually has no height yet, so the move isn't
/// seen. Reopening a card before a swap finishes cuts straight to it.
fn move_below(closing: &Revealer, opening: &Revealer) {
    if let Some(parent) = opening.parent().and_downcast::<GtkBox>()
        && closing.parent().as_ref() == Some(parent.upcast_ref())
    {
        parent.reorder_child_after(closing, Some(opening));
    }
}

/// Make `revealer`'s child transparent, and unreachable by pointer and
/// keyboard, while it collapses. It comes back once collapsed, or as soon as
/// the revealer opens again.
fn hide_until_collapsed(revealer: &Revealer) {
    if let Some(child) = revealer.child() {
        child.set_opacity(0.0);
        child.set_can_target(false);
        child.set_can_focus(false);
    }
    unsafe {
        if revealer
            .data::<bool>(HIDE_UNTIL_COLLAPSED_HOOK_KEY)
            .is_some()
        {
            return;
        }
        revealer.set_data(HIDE_UNTIL_COLLAPSED_HOOK_KEY, true);
    }
    let show = |revealer: &Revealer| {
        if let Some(child) = revealer.child() {
            child.set_opacity(1.0);
            child.set_can_target(true);
            child.set_can_focus(true);
        }
    };
    revealer.connect_reveal_child_notify(move |revealer| {
        if revealer.reveals_child() {
            show(revealer);
        }
    });
    revealer.connect_child_revealed_notify(move |revealer| {
        if !revealer.is_child_revealed() {
            show(revealer);
        }
    });
}

/// Clear all children from a ListBox.
pub fn clear_list_box(list_box: &ListBox) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }
}

/// Lists are rebuilt on every change, including activating a row. Rows are
/// named after their item so focus can return to the same one.
pub(super) fn focused_row_key(list_box: &ListBox) -> Option<String> {
    focused_row_of(list_box).map(|row| row.widget_name().to_string())
}

/// After a rebuild, return focus to `row` if the rebuild dropped it: to the
/// row itself, or to its first focusable child (e.g. the menu of a busy row).
pub(super) fn restore_row_focus(list_box: &ListBox, row: Option<&ListBoxRow>) {
    let Some(row) = row else { return };
    if focused_row_of(list_box).is_some() {
        // Focus survived, e.g. in a row kept for its open menu.
        return;
    }
    if row.is_focusable() {
        row.grab_focus();
    } else if let Some(child) = row.child() {
        child.child_focus(gtk4::DirectionType::TabForward);
    }
}

pub(super) fn append_device_row(
    list_box: &ListBox,
    row: &ListBoxRow,
    device: &str,
    focused: Option<&str>,
) {
    row.set_widget_name(device);
    list_box.append(row);
    if focused == Some(device) {
        row.grab_focus();
    }
}

/// Add a disabled state placeholder to a list box.
///
/// Creates a centered container with an icon and message label.
/// Used when a service is disabled (e.g., Wi-Fi off, Bluetooth powered off).
///
/// # Arguments
///
/// * `list_box` - The list box to add the placeholder to
/// * `icon_name` - The symbolic icon name (e.g., "bluetooth-disabled-symbolic")
/// * `message` - The message to display (e.g., "Bluetooth is disabled")
///
/// # CSS Classes Applied
///
/// - `.qs-disabled-state` on the container
/// - `.qs-disabled-state-icon` and `.vp-muted` on the icon
/// - `.qs-disabled-state-label` and `.vp-muted` on the label
pub fn add_disabled_placeholder(list_box: &ListBox, icon_name: &str, message: &str) {
    let icons = IconsService::global();

    let container = GtkBox::new(Orientation::Vertical, 6);
    container.add_css_class(qs::DISABLED_STATE);
    container.set_valign(Align::Center);
    container.set_halign(Align::Center);
    container.set_hexpand(true);

    // Icon
    let icon_handle = icons.create_icon(icon_name, &[qs::DISABLED_STATE_ICON, color::MUTED]);
    let icon_widget = icon_handle.widget();
    icon_widget.set_halign(Align::Center);
    container.append(&icon_widget);

    // Message
    let label = Label::new(Some(message));
    label.add_css_class(qs::DISABLED_STATE_LABEL);
    label.add_css_class(color::MUTED);
    label.set_halign(Align::Center);
    label.set_justify(gtk4::Justification::Center);
    container.append(&label);

    let row = ListBoxRow::new();
    row.set_child(Some(&container));
    row.set_activatable(false);
    list_box.append(&row);
}

/// Create a new ListBox configured for quick settings panels.
///
/// # CSS Classes Applied
///
/// - `.qs-list` on the list box
pub fn create_qs_list_box() -> ListBox {
    let list_box = ListBox::new();
    list_box.add_css_class(qs::LIST);
    list_box.set_selection_mode(SelectionMode::None);
    list_box.connect_row_activated(|_, row| run_row_action(row));
    list_box.connect_move_cursor(move_focus_between_rows);
    list_box.connect_keynav_failed(|list_box, _| {
        // Default is an error bell plus claiming the key; let it pass so
        // focus can leave the list instead. Popover keyboard navigation
        // (`move_focus_for_arrow`) relies on this to detect a list's ends.
        if focused_row_of(list_box).is_some() {
            list_box.stop_signal_emission_by_name("keynav-failed");
        }
        gtk4::glib::Propagation::Proceed
    });
    list_box
}

fn focused_row_of(list_box: &ListBox) -> Option<ListBoxRow> {
    list_box
        .root()
        .and_then(|root| root.focus())
        .and_then(|focus| focus.ancestor(ListBoxRow::static_type()))
        .filter(|row| row.parent().as_ref() == Some(list_box.upcast_ref()))
        .and_downcast()
}

/// GTK's Shift/Ctrl+Up/Down focus the next row, which silently fails for rows
/// that delegate focus to a trailing button. Move into the adjacent row
/// instead, and past the ends to the surrounding widgets. Plain arrows and
/// j/k don't come here: the popover navigation handles them. Relies on the
/// `keynav-failed` override, without which `child_focus` claims success at
/// the ends.
fn move_focus_between_rows(
    list_box: &ListBox,
    step: gtk4::MovementStep,
    count: i32,
    _extend: bool,
    _modify: bool,
) {
    if step != gtk4::MovementStep::DisplayLines || focused_row_of(list_box).is_none() {
        return;
    }
    list_box.stop_signal_emission_by_name("move-cursor");

    let direction = if count < 0 {
        gtk4::DirectionType::Up
    } else {
        gtk4::DirectionType::Down
    };
    if !list_box.child_focus(direction)
        && let Some(content) = list_box
            .root()
            .and_downcast::<gtk4::Window>()
            .and_then(|window| window.child())
    {
        content.child_focus(direction);
    }
}

/// Self-contained scan/refresh icon button with spinner state.
///
/// This provides a consistent scan/refresh button used by Wi-Fi, Bluetooth,
/// and Updates cards. It shows a refresh icon (from the configured icon
/// theme) and swaps it for a Cairo-drawn spinner while active.
///
/// # CSS Classes Applied
///
/// - `.qs-scan-button` on the button
/// - `.qs-scan-icon` and `.vp-primary` on the icon
/// - `.scanning` on the button while active
pub struct ScanButton {
    button: Button,
    icon: IconHandle,
    /// Whether the button had keyboard-navigated focus when it was made
    /// insensitive (i.e. `focus_visible` was active on the window).
    had_keyboard_focus: Cell<bool>,
}

impl ScanButton {
    /// Create a new scan button.
    ///
    /// - `tooltip`: Tooltip text describing the action (e.g., "Scan", "Refresh")
    /// - `on_click`: Callback invoked when the button is clicked
    pub fn new<F>(tooltip: &str, on_click: F) -> Rc<Self>
    where
        F: Fn() + 'static,
    {
        let button = crate::widgets::base::vp_button();
        button.add_css_class(qs::SCAN_BUTTON);
        button.set_has_frame(false);
        button.set_valign(Align::Center);
        set_tooltip(&button, Some(tooltip));

        let icon = IconsService::global()
            .create_icon("view-refresh-symbolic", &[qs::SCAN_ICON, color::PRIMARY]);
        let icon_widget = icon.widget();
        icon_widget.set_halign(Align::Center);
        icon_widget.set_valign(Align::Center);
        button.set_child(Some(&icon_widget));

        button.connect_clicked(move |_| on_click());

        Rc::new(Self {
            button,
            icon,
            had_keyboard_focus: Cell::new(false),
        })
    }

    /// Get the button widget for adding to a container.
    pub fn widget(&self) -> &Button {
        &self.button
    }

    /// Set button sensitivity.
    ///
    /// When becoming insensitive, records whether the button had
    /// keyboard-navigated focus (i.e. `focus_visible` was active) so it
    /// can be restored when scanning ends.
    pub fn set_sensitive(&self, sensitive: bool) {
        if !sensitive && self.button.has_focus() {
            // Record that we had focus *and* that keyboard nav was active.
            // We check focus_visible now because GTK may clear it once the
            // focused widget becomes insensitive.
            let kbd_nav = self
                .button
                .root()
                .and_then(|r| r.downcast::<gtk4::Window>().ok())
                .is_some_and(|w| gtk4::prelude::GtkWindowExt::gets_focus_visible(&w));
            self.had_keyboard_focus.set(kbd_nav);
        }
        self.button.set_sensitive(sensitive);
    }

    /// Set button visibility.
    pub fn set_visible(&self, visible: bool) {
        self.button.set_visible(visible);
    }

    /// Update active/scanning state.
    ///
    /// When `active` is true, replaces the icon with a spinner.  When false,
    /// restores the icon.  If the button had keyboard-navigated focus before
    /// scanning started, focus is restored automatically and `focus_visible`
    /// is re-enabled on the window.
    pub fn set_scanning(&self, active: bool) {
        if active {
            self.button.add_css_class(state::SCANNING);
        } else {
            self.button.remove_css_class(state::SCANNING);
        }
        self.icon.set_spinning(active);
        if !active {
            // Restore focus if the button had keyboard-nav focus before it
            // was made insensitive.  We also re-enable focus_visible since
            // GTK may have cleared it when focus was lost.
            if self.had_keyboard_focus.replace(false) && self.button.is_sensitive() {
                if let Some(root) = self.button.root()
                    && let Some(window) = root.downcast_ref::<gtk4::Window>()
                {
                    gtk4::prelude::GtkWindowExt::set_focus_visible(window, true);
                }
                self.button.grab_focus();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccordionManager, ExpandableCard, ExpandableCardBase, OpenRowMenu, audio_input_icon_name,
        audio_output_icon_name, create_qs_list_box, device_subtitle, focused_row_key,
        present_row_menu_popover, restore_row_focus, set_list_rows,
    };
    use crate::widgets::layer_shell_popover::animate_reveal;
    use crate::widgets::quick_settings::components::ListRow;
    use gtk4::prelude::*;
    use std::rc::Rc;

    #[test]
    #[ignore = "UI regression test: needs a GTK display; run under Xvfb"]
    fn test_ui_regression_accordion_swap_hides_replaced_card() {
        crate::ui_regression_test_support::run_ignored_contract_subprocess(
            "widgets::quick_settings::ui_helpers::tests::accordion_runner",
            "VIBEPANEL_ACCORDION_UI_REGRESSION_TEST",
            "accordion.swap",
            "accordion swap test",
        );
    }

    #[test]
    #[ignore = "internal runner for the accordion subprocess"]
    fn accordion_runner() {
        match std::env::var("VIBEPANEL_ACCORDION_UI_REGRESSION_TEST").as_deref() {
            Ok("accordion.swap") => run_test_accordion_swap(),
            Ok(other) => panic!("unknown accordion test: {other}"),
            Err(_) => eprintln!("skipping accordion test: no test case selected"),
        }
    }

    #[test]
    #[ignore = "UI regression test: needs a GTK display; run under Xvfb"]
    fn test_ui_regression_row_menu_survives_list_rebuild() {
        crate::ui_regression_test_support::run_ignored_contract_subprocess(
            "widgets::quick_settings::ui_helpers::tests::rows_runner",
            "VIBEPANEL_ROWS_UI_REGRESSION_TEST",
            "row_menu.rebuild",
            "row menu rebuild test",
        );
    }

    #[test]
    #[ignore = "UI regression test: needs a GTK display; run under Xvfb"]
    fn test_ui_regression_row_activation_runs_action() {
        crate::ui_regression_test_support::run_ignored_contract_subprocess(
            "widgets::quick_settings::ui_helpers::tests::rows_runner",
            "VIBEPANEL_ROWS_UI_REGRESSION_TEST",
            "row.activate",
            "row activation test",
        );
    }

    #[test]
    #[ignore = "UI regression test: needs a GTK display; run under Xvfb"]
    fn test_ui_regression_row_focus_survives_list_rebuild() {
        crate::ui_regression_test_support::run_ignored_contract_subprocess(
            "widgets::quick_settings::ui_helpers::tests::rows_runner",
            "VIBEPANEL_ROWS_UI_REGRESSION_TEST",
            "row.focus",
            "row focus rebuild test",
        );
    }

    #[test]
    #[ignore = "internal runner for the list row subprocess"]
    fn rows_runner() {
        match std::env::var("VIBEPANEL_ROWS_UI_REGRESSION_TEST").as_deref() {
            Ok("row_menu.rebuild") => run_test_row_menu_survives_list_rebuild(),
            Ok("row.activate") => run_test_row_activation_runs_action(),
            Ok("row.focus") => run_test_row_focus_survives_list_rebuild(),
            Ok(other) => panic!("unknown list row test: {other}"),
            Err(_) => eprintln!("skipping list row test: no test case selected"),
        }
    }

    /// Rebuilding a list returns focus to the row for the same item, or to
    /// its menu if that row can't take focus, and leaves focus that survived.
    fn run_test_row_focus_survives_list_rebuild() {
        if !crate::ui_regression_test_support::init_gtk_or_skip("row focus rebuild test") {
            return;
        }
        let clickable_row = |key: &str| {
            let row = ListRow::builder().title(key).on_activate(|| {}).build().row;
            row.set_widget_name(key);
            row
        };
        let list_box = create_qs_list_box();
        let (first, second) = (clickable_row("a"), clickable_row("b"));
        set_list_rows(&list_box, &[first, second.clone()]);
        let window = gtk4::Window::builder().child(&list_box).build();
        window.present();
        run_until(|| second.is_mapped());
        let focus = || gtk4::prelude::RootExt::focus(&window);

        // The focused row is replaced by a new row for the same item.
        second.grab_focus();
        let focused = focused_row_key(&list_box);
        assert_eq!(focused.as_deref(), Some("b"));
        let (new_first, new_second) = (clickable_row("a"), clickable_row("b"));
        set_list_rows(&list_box, &[new_first.clone(), new_second.clone()]);
        restore_row_focus(&list_box, Some(&new_second));
        assert_eq!(
            focus(),
            Some(new_second.clone().upcast()),
            "same item's row"
        );

        // The replacement can't take focus (e.g. while connecting): its menu does.
        let menu = gtk4::Button::new();
        let busy = ListRow::builder()
            .title("b")
            .trailing_widget(menu.clone().upcast())
            .build()
            .row;
        set_list_rows(&list_box, &[new_first.clone(), busy.clone()]);
        restore_row_focus(&list_box, Some(&busy));
        assert_eq!(focus(), Some(menu.clone().upcast()), "busy row's menu");

        // Focus still in the list is left alone.
        restore_row_focus(&list_box, Some(&new_first));
        assert_eq!(focus(), Some(menu.upcast()), "surviving focus stays");

        window.close();
    }

    /// Activating a row runs its action once, unless it can't be activated.
    fn run_test_row_activation_runs_action() {
        if !crate::ui_regression_test_support::init_gtk_or_skip("row activation test") {
            return;
        }
        let runs = Rc::new(std::cell::Cell::new(0));
        let runs_for_action = Rc::clone(&runs);
        let row = ListRow::builder()
            .title("Network")
            .on_activate(move || runs_for_action.set(runs_for_action.get() + 1))
            .build()
            .row;
        let list_box = create_qs_list_box();
        list_box.append(&row);
        let window = gtk4::Window::builder().child(&list_box).build();
        window.present();
        run_until(|| row.is_mapped());

        row.emit_activate();
        assert_eq!(runs.get(), 1, "activation runs the action once");

        row.set_activatable(false);
        row.emit_activate();
        assert_eq!(runs.get(), 1, "a row that can't be activated runs nothing");

        window.close();
    }

    /// #300: a list rebuild while a row menu is open closed the menu.
    fn run_test_row_menu_survives_list_rebuild() {
        if !crate::ui_regression_test_support::init_gtk_or_skip("row menu rebuild test") {
            return;
        }
        let list_box = gtk4::ListBox::new();
        let (kept, button) = (gtk4::ListBoxRow::new(), gtk4::Button::new());
        let stale = gtk4::ListBoxRow::new();
        kept.set_child(Some(&button));
        list_box.append(&stale);
        list_box.append(&kept);
        let window = gtk4::Window::builder().child(&list_box).build();
        window.present();
        run_until(|| button.is_mapped());

        let open_row_menu = Rc::new(OpenRowMenu::default());
        let popover = gtk4::Popover::new();
        present_row_menu_popover(&popover, &button, &button, &open_row_menu, "key".into());
        run_until(|| popover.is_visible());

        let keep = open_row_menu.row_to_keep().expect("open menu has a row");
        assert_eq!(keep.key, "key");
        let rows = [gtk4::ListBoxRow::new(), keep.row, gtk4::ListBoxRow::new()];
        set_list_rows(&list_box, &rows);
        for (position, row) in rows.iter().enumerate() {
            assert_eq!(row.index(), position as i32);
        }
        assert!(stale.parent().is_none(), "rows not passed in are removed");
        assert!(popover.is_visible(), "menu stays open");

        window.close();
    }

    struct Card(ExpandableCardBase);

    impl ExpandableCard for Card {
        fn base(&self) -> &ExpandableCardBase {
            &self.0
        }
    }

    #[track_caller]
    fn run_until(done: impl Fn() -> bool) {
        let ctx = gtk4::glib::MainContext::default();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while !done() && std::time::Instant::now() < until {
            ctx.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(done(), "timed out");
    }

    /// The replaced card's details vanish at once while it slides shut, and
    /// come back once it's closed or when it's opened again mid-way.
    fn run_test_accordion_swap() {
        if !crate::ui_regression_test_support::init_gtk_or_skip("accordion swap test") {
            return;
        }
        let mut config = vibepanel_core::Config::default();
        config.theme.animations = true;
        crate::services::config_manager::ConfigManager::replace_global_for_test(config);

        let accordion = AccordionManager::new();
        let column = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        let card = |revealed: bool| {
            let details = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
            details.set_size_request(200, 150);
            let revealer = gtk4::Revealer::builder()
                .transition_type(gtk4::RevealerTransitionType::SlideDown)
                .transition_duration(300)
                .reveal_child(revealed)
                .child(&details)
                .build();
            column.append(&revealer);
            let base = ExpandableCardBase::new();
            *base.revealer.borrow_mut() = Some(revealer.clone());
            accordion.register_dyn(Rc::new(Card(base)));
            (revealer, details)
        };
        let (old, old_details) = card(true);
        let (new, _) = card(false);
        let window = gtk4::Window::builder()
            .decorated(false)
            .default_width(200)
            .default_height(400)
            .child(&column)
            .build();
        window.present();
        run_until(|| old.is_mapped() && old.height() == 150);

        let swap = |opening: &gtk4::Revealer| {
            accordion.collapse_others(opening, true);
            animate_reveal(opening, true);
        };
        // Where `details` sits in the window on every frame.
        let track = |details: &gtk4::Widget| {
            let tops: Rc<std::cell::RefCell<Vec<i32>>> = Rc::default();
            let (tops_for_tick, details, window_for_tick) =
                (Rc::clone(&tops), details.clone(), window.clone());
            let tick = window.add_tick_callback(move |_, _| {
                if let Some(bounds) = details.compute_bounds(&window_for_tick) {
                    tops_for_tick.borrow_mut().push(bounds.y().round() as i32);
                }
                gtk4::glib::ControlFlow::Continue
            });
            (tops, tick)
        };
        // The new card's details slide down into place from the top, with
        // the closing card below them.
        let assert_slides_in = |tops: &[i32]| {
            // Frames before the first layout still show the old place.
            let start = (0..tops.len()).min_by_key(|i| tops[*i]).expect("frames");
            let tops = &tops[start..];
            let last = *tops.last().expect("frames");
            assert_eq!(last, 0, "ends at the top: {tops:?}");
            assert!(tops[0] < last - 50, "slides in from the top: {tops:?}");
            assert!(
                tops.windows(2).all(|p| p[1] >= p[0]),
                "moves one way: {tops:?}"
            );
        };

        let new_details = new.child().unwrap();
        let (tops, tick) = track(&new_details);
        swap(&new);
        assert_eq!(old_details.opacity(), 0.0, "replaced card hides at once");
        assert!(!old_details.can_target(), "hidden details take no clicks");
        run_until(|| old.height() < 140 && old.height() > 10);
        assert_eq!(old_details.opacity(), 0.0, "stays hidden while it closes");
        run_until(|| !old.is_child_revealed() && new.is_child_revealed());
        tick.remove();
        assert_eq!(old_details.opacity(), 1.0, "opaque again once closed");
        assert!(old_details.can_target(), "and clickable");
        assert_slides_in(&tops.borrow());

        // The same the other way round.
        let (tops, tick) = track(&old_details.clone().upcast());
        swap(&old);
        run_until(|| old.is_child_revealed() && !new.is_child_revealed());
        tick.remove();
        assert_slides_in(&tops.borrow());

        // Swap, and reopen the closing card before it's shut.
        swap(&new);
        run_until(|| new.is_child_revealed());
        swap(&old);
        assert_eq!(new_details.opacity(), 0.0);
        run_until(|| new.height() < 140);
        swap(&new);
        assert_eq!(
            new_details.opacity(),
            1.0,
            "reopened mid-way, the card shows at once"
        );
        assert_eq!(
            old.child().unwrap().opacity(),
            0.0,
            "and the other one hides"
        );
        run_until(|| !old.is_child_revealed() && new.is_child_revealed());
        assert_eq!(old.child().unwrap().opacity(), 1.0);

        // A card already closing on its own is hidden and moved below too.
        swap(&old);
        run_until(|| old.is_child_revealed() && !new.is_child_revealed());
        animate_reveal(&old, false);
        run_until(|| old.height() < 140);
        let (tops, tick) = track(&new_details);
        swap(&new);
        assert_eq!(old.child().unwrap().opacity(), 0.0, "closing card hides");
        run_until(|| !old.is_child_revealed() && new.is_child_revealed());
        tick.remove();
        assert_slides_in(&tops.borrow());

        // With animations off, nothing is left hidden.
        let mut config = vibepanel_core::Config::default();
        config.theme.animations = false;
        crate::services::config_manager::ConfigManager::replace_global_for_test(config);
        old.set_transition_duration(0);
        new.set_transition_duration(0);
        swap(&old);
        assert_eq!(
            new.child().unwrap().opacity(),
            1.0,
            "instant collapse stays opaque"
        );

        window.close();
    }

    #[test]
    fn device_subtitle_cases() {
        let cases = [
            (
                "port description keeps casing",
                Some("HDMI / DisplayPort 2"),
                Some("speaker"),
                "HDMI / DisplayPort 2",
            ),
            (
                "form factor fallback is title-cased",
                None,
                Some("headset-microphone"),
                "Headset Microphone",
            ),
        ];

        for (name, port_description, form_factor, expected) in cases {
            assert_eq!(
                device_subtitle("USB Audio", port_description, form_factor),
                Some(expected.to_string()),
                "{name}"
            );
        }
    }

    #[test]
    fn audio_icon_name_cases() {
        let output_cases = [
            (
                "bluetooth speakers normalized",
                Some("audio-speakers-bluetooth"),
                None,
                "audio-speakers",
            ),
            (
                "usb card normalized",
                Some("audio-card-analog-usb"),
                None,
                "audio-card-symbolic",
            ),
            (
                "symbolic headphones normalized",
                Some("audio-headphones-symbolic"),
                None,
                "audio-headphones",
            ),
            (
                "unknown hint falls back to headset form factor",
                Some("vendor-specific-device"),
                Some("headset"),
                "audio-headset",
            ),
            (
                "generic card defers to headset form factor",
                Some("audio-card-analog"),
                Some("headset"),
                "audio-headset",
            ),
            (
                "unknown hint and internal form factor fall back to card",
                Some("vendor-specific-device"),
                Some("internal"),
                "audio-card-symbolic",
            ),
        ];
        for (name, icon_hint, form_factor, expected) in output_cases {
            assert_eq!(
                audio_output_icon_name(icon_hint, form_factor),
                expected,
                "output: {name}"
            );
        }

        let input_cases = [
            ("headset", Some("headset"), "audio-headset"),
            (
                "microphone",
                Some("microphone"),
                "audio-input-microphone-symbolic",
            ),
            ("no form factor", None, "audio-input-microphone-symbolic"),
        ];
        for (name, form_factor, expected) in input_cases {
            assert_eq!(
                audio_input_icon_name(form_factor),
                expected,
                "input: {name}"
            );
        }
    }
}
