//! Power menu card for Quick Settings panel.
//!
//! Provides the `[power]` actions with hold-to-confirm UX:
//! - Toggle card: Hold for [`HOLD_DURATION_MS`] to execute the first action
//! - Chevron: Click to expand/collapse action list
//! - Action rows: Hold for [`HOLD_DURATION_MS`] to execute

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk4::gdk::BUTTON_PRIMARY;
use gtk4::glib::{self, SourceId};
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, EventControllerFocus, EventControllerKey, GestureClick, ListBox,
    ListBoxRow, Orientation, Overlay, Revealer, RevealerTransitionType,
};
use tr::tr;

use crate::services::config_manager::ConfigManager;
use crate::services::icons::IconsService;
use crate::services::power::{self, PowerAction};
use crate::styles::{color, qs, row};

use super::components::{CardLabel, ToggleCard};
use super::ui_helpers::{ExpandableCard, ExpandableCardBase, create_qs_list_box};

/// Animation duration for hold-to-confirm (ms).
const HOLD_DURATION_MS: u64 = 800;

/// State for managing hold-to-confirm gesture (mouse/touch and keyboard).
struct HoldToConfirmState {
    /// Timer ID for the animation completion callback.
    timeout_id: RefCell<Option<SourceId>>,
    /// Timer ID for the animation tick.
    anim_id: RefCell<Option<SourceId>>,
    /// Whether we're currently in the confirming state.
    is_confirming: Cell<bool>,
    /// Stays set after confirmation until release, so key repeat can't rearm it.
    held_key: Cell<Option<u32>>,
    /// Animation start time (ms since epoch, approximate).
    start_time: Cell<u64>,
    /// Weak ref to progress overlay for CSS/size resets.
    progress: glib::WeakRef<GtkBox>,
}

impl HoldToConfirmState {
    fn new(progress: &GtkBox) -> Self {
        let weak = glib::WeakRef::new();
        weak.set(Some(progress));
        Self {
            timeout_id: RefCell::new(None),
            anim_id: RefCell::new(None),
            is_confirming: Cell::new(false),
            held_key: Cell::new(None),
            start_time: Cell::new(0),
            progress: weak,
        }
    }

    /// Cancel any pending confirmation and animation.
    fn cancel(&self) {
        if let Some(id) = self.timeout_id.borrow_mut().take() {
            id.remove();
        }
        if let Some(id) = self.anim_id.borrow_mut().take() {
            id.remove();
        }
        self.is_confirming.set(false);
    }

    fn interrupt(&self) {
        self.held_key.set(None);
        self.cancel_and_reset();
    }

    /// Cancel and reset progress bar visuals (CSS classes + width).
    fn cancel_and_reset(&self) {
        if !self.is_confirming.get() {
            return;
        }
        self.cancel();
        if let Some(progress) = self.progress.upgrade() {
            progress.remove_css_class(qs::POWER_CONFIRMING);
            if let Some(parent) = progress.parent() {
                parent.remove_css_class(qs::POWER_CONFIRMING);
            }
            progress.set_size_request(0, -1);
        }
    }

    /// Begin the hold-to-confirm animation and completion timer.
    fn begin(
        self: &Rc<Self>,
        width_widget_weak: &glib::WeakRef<gtk4::Widget>,
        on_confirmed: &Rc<dyn Fn()>,
    ) {
        self.cancel();

        let Some(progress) = self.progress.upgrade() else {
            return;
        };

        progress.add_css_class(qs::POWER_CONFIRMING);
        if let Some(parent) = progress.parent() {
            parent.add_css_class(qs::POWER_CONFIRMING);
        }
        self.is_confirming.set(true);

        let start = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        self.start_time.set(start);
        progress.set_size_request(0, -1);

        // Animation loop
        let state_anim = Rc::clone(self);
        let width_weak = width_widget_weak.clone();
        let anim_id = glib::timeout_add_local(Duration::from_millis(ANIM_FRAME_MS), move || {
            if !state_anim.is_confirming.get() {
                state_anim.anim_id.take();
                return glib::ControlFlow::Break;
            }
            let (Some(progress), Some(width_widget)) =
                (state_anim.progress.upgrade(), width_weak.upgrade())
            else {
                state_anim.anim_id.take();
                state_anim.cancel_and_reset();
                return glib::ControlFlow::Break;
            };

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let elapsed = now.saturating_sub(state_anim.start_time.get());
            let ratio = (elapsed as f64 / HOLD_DURATION_MS as f64).min(1.0);
            let target_width = width_widget.width();
            let current_width = (target_width as f64 * ratio) as i32;
            progress.set_size_request(current_width, -1);

            glib::ControlFlow::Continue
        });
        *self.anim_id.borrow_mut() = Some(anim_id);

        // Completion timer
        let state_timeout = Rc::clone(self);
        let on_confirmed = Rc::clone(on_confirmed);
        let timeout_id =
            glib::timeout_add_local_once(Duration::from_millis(HOLD_DURATION_MS), move || {
                if state_timeout.is_confirming.get() {
                    state_timeout.timeout_id.take();
                    state_timeout.cancel_and_reset();
                    on_confirmed();
                }
            });
        *self.timeout_id.borrow_mut() = Some(timeout_id);
    }
}

/// Animation frame interval in milliseconds (~60fps).
const ANIM_FRAME_MS: u64 = 16;

/// Set up hold-to-confirm gesture on a widget (mouse/touch + keyboard).
///
/// # Arguments
/// * `gesture_widget` - The widget to attach the gesture to (receives click events)
/// * `width_widget` - The widget to use for progress bar width calculation
/// * `progress_overlay` - A GtkBox that will animate width during hold
/// * `on_confirmed` - Callback when hold completes
///
/// The progress_overlay should be positioned as an overlay on top of the content.
/// It will grow from 0 to full width during the hold duration.
fn setup_hold_to_confirm<W1, W2, F>(
    gesture_widget: &W1,
    width_widget: &W2,
    progress_overlay: &GtkBox,
    on_confirmed: F,
) -> Rc<HoldToConfirmState>
where
    W1: IsA<gtk4::Widget>,
    W2: IsA<gtk4::Widget>,
    F: Fn() + 'static,
{
    let state = Rc::new(HoldToConfirmState::new(progress_overlay));
    let width_widget_weak: glib::WeakRef<gtk4::Widget> = glib::WeakRef::new();
    width_widget_weak.set(Some(width_widget.upcast_ref()));
    let on_confirmed: Rc<dyn Fn()> = Rc::new(on_confirmed);

    // A hidden or unfocused control may never receive the release event.
    {
        let state = Rc::clone(&state);
        gesture_widget.connect_unmap(move |_| state.interrupt());
    }
    {
        let state = Rc::clone(&state);
        let focus = EventControllerFocus::new();
        focus.connect_leave(move |_| state.interrupt());
        gesture_widget.add_controller(focus);
    }

    // --- Mouse / touch: GestureClick ---
    let gesture = GestureClick::new();
    gesture.set_button(BUTTON_PRIMARY);
    gesture.set_propagation_phase(gtk4::PropagationPhase::Capture);

    {
        let state = Rc::clone(&state);
        let width_weak = width_widget_weak.clone();
        let on_confirmed = Rc::clone(&on_confirmed);
        gesture.connect_pressed(move |gesture, _, _, _| {
            state.begin(&width_weak, &on_confirmed);
            gesture.set_state(gtk4::EventSequenceState::Claimed);
        });
    }
    {
        let state = Rc::clone(&state);
        gesture.connect_released(move |_, _, _, _| {
            state.cancel_and_reset();
        });
    }
    {
        let state = Rc::clone(&state);
        gesture.connect_cancel(move |_, _| {
            state.cancel_and_reset();
        });
    }

    gesture_widget.add_controller(gesture);

    // --- Keyboard: Enter / Space hold ---
    let key_ctrl = EventControllerKey::new();
    {
        let state = Rc::clone(&state);
        let width_weak = width_widget_weak.clone();
        let on_confirmed = Rc::clone(&on_confirmed);
        key_ctrl.connect_key_pressed(move |_, keyval, keycode, _| {
            if !is_confirm_key(keyval) {
                return glib::Propagation::Proceed;
            }
            if state.held_key.get().is_none() && !state.is_confirming.get() {
                state.held_key.set(Some(keycode));
                state.begin(&width_weak, &on_confirmed);
            }
            glib::Propagation::Stop
        });
    }
    {
        let state = Rc::clone(&state);
        key_ctrl.connect_key_released(move |_, _, keycode, _| {
            if state.held_key.get() == Some(keycode) {
                state.interrupt();
            }
        });
    }

    gesture_widget.add_controller(key_ctrl);
    state
}

/// Whether a key is a hold-to-confirm activation key (Return/Enter/Space).
fn is_confirm_key(keyval: gtk4::gdk::Key) -> bool {
    matches!(
        keyval,
        gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter | gtk4::gdk::Key::space
    )
}

/// State for the Power card (expander variant).
pub struct PowerCardExpanderState {
    /// Base expandable card state.
    pub base: ExpandableCardBase,
    holds: Vec<Rc<HoldToConfirmState>>,
}

impl PowerCardExpanderState {
    fn new() -> Self {
        Self {
            base: ExpandableCardBase::new(),
            holds: Vec::new(),
        }
    }

    pub(super) fn cancel_holds(&self) {
        for hold in &self.holds {
            hold.interrupt();
        }
    }
}

impl ExpandableCard for PowerCardExpanderState {
    fn base(&self) -> &ExpandableCardBase {
        &self.base
    }
}

/// Build power card with expander and ListRows.
///
/// - Toggle button: Hold-to-confirm for the first action in `power.actions`
/// - Chevron button: Caller is responsible for setting up click handler
/// - Rows: Hold-to-confirm for each action
///
/// Returns `(card, revealer, state, expander_button)` - caller is responsible for
/// setting up the expander button click handler via `AccordionManager::setup_expander`,
/// which handles accordion behavior, revealer toggling, and arrow CSS updates.
/// Returns `None` when no action is available (e.g. only hibernate is
/// configured and the system can't hibernate).
pub fn build_power_card_expander(
    actions: &[PowerAction],
) -> Option<(
    gtk4::Widget,
    Revealer,
    Rc<PowerCardExpanderState>,
    Option<Button>,
)> {
    let primary = *actions.first()?;
    let mut state = PowerCardExpanderState::new();

    // Build the card using ToggleCard pattern
    let card = ToggleCard::builder()
        .icon(primary.icon())
        .label(&tr!("Power"))
        .subtitle(&primary.hold_hint())
        .active(false)
        .sensitive(true)
        .icon_active(false)
        .with_expander(true)
        .with_ripple(false)
        .build();

    // Store base references
    *state.base.card_icon.borrow_mut() = Some(card.icon_handle.clone());
    *state.base.arrow.borrow_mut() = card.expander_icon.clone();

    // Build revealer with power action rows
    let revealer = Revealer::new();
    revealer.set_reveal_child(false);
    revealer.set_transition_type(RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(ConfigManager::global().animation_duration(250));

    let details = build_power_details(actions, &mut state);
    revealer.set_child(Some(&details.container));

    *state.base.revealer.borrow_mut() = Some(revealer.clone());
    *state.base.list_box.borrow_mut() = Some(details.list_box);

    // Create an overlay wrapper for the entire card (for hold-to-confirm progress)
    let card_overlay = Overlay::new();
    card_overlay.add_css_class(qs::POWER_CARD);
    card_overlay.set_hexpand(false); // Don't expand beyond card content
    // Clip progress fill to rounded corners
    card_overlay.set_overflow(gtk4::Overflow::Hidden);

    // Progress bar as base child (behind)
    let progress = GtkBox::new(Orientation::Horizontal, 0);
    progress.add_css_class(qs::POWER_PROGRESS);
    progress.set_halign(Align::Start);
    progress.set_valign(Align::Fill);
    progress.set_vexpand(true);

    // Progress as base child, card content as overlay (text visible above progress)
    card_overlay.set_child(Some(&progress));
    card_overlay.add_overlay(&card.card);
    card_overlay.set_measure_overlay(&card.card, true);

    // Set up TOGGLE BUTTON: Hold-to-confirm for the primary action
    // Gesture on toggle button, but width calculated from card_overlay (full card width)
    let hold = setup_hold_to_confirm(&card.toggle, &card_overlay, &progress, move || {
        power::execute(primary);
    });
    state.holds.push(hold);

    // NOTE: Chevron button click handler is NOT connected here.
    // The caller must set up the handler to ensure proper accordion behavior
    // (collapse_others must be called BEFORE toggling the revealer).

    // Wrap overlay in a box to return (matching expected return type)
    let wrapper = GtkBox::new(Orientation::Horizontal, 0);
    wrapper.append(&card_overlay);
    // Don't hexpand the wrapper - let it size from the card content

    Some((
        wrapper.upcast(),
        revealer,
        Rc::new(state),
        card.expander_button,
    ))
}

/// Result of building power details section.
struct PowerDetailsResult {
    container: GtkBox,
    list_box: ListBox,
}

fn build_power_details(
    actions: &[PowerAction],
    state: &mut PowerCardExpanderState,
) -> PowerDetailsResult {
    let container = GtkBox::new(Orientation::Vertical, 0);
    container.add_css_class(qs::POWER_DETAILS);

    let list_box = create_qs_list_box();

    // Add a row for each power action
    for &action in actions {
        list_box.append(&build_power_action_row(action, state));
    }

    container.append(&list_box);

    PowerDetailsResult {
        container,
        list_box,
    }
}

/// Build a power action row with hold-to-confirm.
fn build_power_action_row(action: PowerAction, state: &mut PowerCardExpanderState) -> ListBoxRow {
    let list_row = ListBoxRow::new();
    list_row.add_css_class(row::QS);
    list_row.add_css_class(row::BASE);
    list_row.add_css_class(qs::POWER_ROW);
    list_row.set_activatable(false); // We handle activation via hold
    list_row.set_overflow(gtk4::Overflow::Hidden);

    // Overlay structure: progress as base child (behind), content as overlay (on top)
    let overlay = Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);

    // Progress bar as base child (behind)
    let progress = GtkBox::new(Orientation::Horizontal, 0);
    progress.add_css_class(qs::POWER_PROGRESS);
    progress.set_halign(Align::Start);
    progress.set_valign(Align::Fill);
    progress.set_vexpand(true);
    overlay.set_child(Some(&progress));

    // Row content as overlay (text visible above progress)
    let hbox = GtkBox::new(Orientation::Horizontal, 6);
    hbox.add_css_class(row::QS_CONTENT);
    hbox.add_css_class(qs::POWER_ROW_CONTENT);
    hbox.set_hexpand(true);
    hbox.set_vexpand(true);

    // Icon
    let icons = IconsService::global();
    let icon = icons.create_icon(action.icon(), &[row::QS_ICON, color::PRIMARY]);
    hbox.append(&icon.widget());

    // Title using CardLabel for consistency
    let label_result = CardLabel::new(&action.label())
        .width_chars(22)
        .title_class(row::QS_TITLE)
        .build();
    hbox.append(&label_result.container);

    // Add overlay first, then set measure (must be in this order)
    overlay.add_overlay(&hbox);
    overlay.set_measure_overlay(&hbox, true);

    list_row.set_child(Some(&overlay));

    // Set up hold-to-confirm on the row
    let hold = setup_hold_to_confirm(&list_row, &list_row, &progress, move || {
        power::execute(action);
    });
    state.holds.push(hold);

    list_row
}
