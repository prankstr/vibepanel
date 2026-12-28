//! Notification popover content for displaying the notification list.
//!
//! This module handles the popover that appears when clicking the notification
//! bell icon, showing a scrollable list of notifications with dismiss controls.

use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Image, Label, Orientation, PolicyType, Revealer,
    RevealerTransitionType, ScrolledWindow, glib,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use tr::tr;

use crate::services::config_manager::ConfigManager;
use crate::services::icons::IconsService;
use crate::services::notification::{
    Notification, NotificationService, URGENCY_CRITICAL, URGENCY_LOW,
};
use crate::services::tooltip::set_tooltip;
use crate::styles::{button, card, color, notification as notif, surface};

use super::css::DISMISS_ANIMATION_MS;
use super::notifications_common::{
    POPOVER_WIDTH, app_label_text, create_notification_body, create_notification_image_widget,
    format_timestamp,
};

/// Callback type for closing the popover from within the content.
pub type ClosePopoverCallback = Rc<dyn Fn()>;

/// Dismiss animation as a Duration for timeout callbacks.
const DISMISS_ANIMATION_DURATION: Duration = Duration::from_millis(DISMISS_ANIMATION_MS);

/// Build the full popover content widget.
///
/// # Arguments
/// * `on_close` - Optional callback to close the popover. Called when user clicks
///   action buttons (like "Open") that should dismiss the popover. Dismissing a
///   single notification does NOT close the popover.
/// * `suppress_rebuild` - Flag set by dismiss handlers to prevent the service
///   update listener from rebuilding the popover (since the row was already removed).
pub(super) fn build_popover_content(
    on_close: Option<ClosePopoverCallback>,
    suppress_rebuild: Rc<Cell<bool>>,
) -> gtk4::Widget {
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.add_css_class(notif::POPOVER);
    root.set_size_request(POPOVER_WIDTH, -1);

    let header = build_header(on_close.clone());
    root.append(&header);

    let notification_list = GtkBox::new(Orientation::Vertical, 4);
    notification_list.add_css_class(notif::LIST);

    let last_scroll = Rc::new(Cell::new(0));
    populate_notification_list(
        &notification_list,
        on_close,
        &suppress_rebuild,
        &last_scroll,
    );

    let scrolled = ScrolledWindow::new();
    scrolled.set_policy(PolicyType::Never, PolicyType::Automatic);
    scrolled.set_propagate_natural_height(true);
    scrolled.add_css_class(notif::SCROLL);
    let last_scroll_for_adjustment = Rc::clone(&last_scroll);
    scrolled.vadjustment().connect_value_changed(move |_| {
        last_scroll_for_adjustment.set(glib::monotonic_time());
    });

    scrolled.set_child(Some(&notification_list));
    root.append(&scrolled);

    root.upcast()
}

fn build_header(on_close: Option<ClosePopoverCallback>) -> GtkBox {
    let header = GtkBox::new(Orientation::Horizontal, 8);
    header.add_css_class(notif::HEADER);

    let title = Label::new(Some(&tr!("Notifications")));
    title.add_css_class(surface::POPOVER_TITLE);
    title.set_hexpand(true);
    title.set_xalign(0.0);
    title.set_valign(Align::Start);
    header.append(&title);

    let service = NotificationService::global();
    let icons = IconsService::global();

    // Mute toggle button (always visible)
    let mute_btn = crate::widgets::base::vp_button();
    mute_btn.set_has_frame(false);
    mute_btn.set_focus_on_click(false);
    mute_btn.add_css_class(surface::POPOVER_ICON_BTN);
    mute_btn.set_valign(Align::Start);

    let is_muted = service.is_muted();
    let mute_icon_handle = icons.create_icon(
        if is_muted {
            "notifications-disabled"
        } else {
            "notifications"
        },
        &[color::PRIMARY, notif::HEADER_ICON],
    );
    let mute_icon_widget = mute_icon_handle.widget();
    mute_icon_widget.set_halign(Align::Center);
    mute_icon_widget.set_valign(Align::Center);
    mute_btn.set_child(Some(&mute_icon_widget));
    set_tooltip(
        &mute_btn,
        Some(&if is_muted {
            tr!("Unmute notifications")
        } else {
            tr!("Mute notifications")
        }),
    );

    // Store icon handle in RefCell for the click handler
    let mute_icon_handle = Rc::new(RefCell::new(mute_icon_handle));
    let mute_icon_handle_clone = Rc::clone(&mute_icon_handle);

    mute_btn.connect_clicked(move |btn| {
        let service = NotificationService::global();
        service.toggle_muted();

        // Update icon and tooltip
        let is_muted = service.is_muted();
        mute_icon_handle_clone.borrow().set_icon(if is_muted {
            "notifications-disabled"
        } else {
            "notifications"
        });
        set_tooltip(
            btn,
            Some(&if is_muted {
                tr!("Unmute notifications")
            } else {
                tr!("Mute notifications")
            }),
        );
    });

    header.append(&mute_btn);

    // Clear all button (only when there are history notifications)
    let count = service.history_count();

    if count > 0 {
        let clear_btn = crate::widgets::base::vp_button();
        clear_btn.set_has_frame(false);
        clear_btn.set_focus_on_click(false);
        clear_btn.add_css_class(surface::POPOVER_ICON_BTN);
        clear_btn.set_valign(Align::Start);
        set_tooltip(&clear_btn, Some(&tr!("Clear all notifications")));

        let clear_icon =
            icons.create_icon("user-trash-symbolic", &[color::PRIMARY, notif::HEADER_ICON]);
        let clear_icon_widget = clear_icon.widget();
        clear_icon_widget.set_halign(Align::Center);
        clear_icon_widget.set_valign(Align::Center);
        clear_btn.set_child(Some(&clear_icon_widget));

        clear_btn.connect_clicked(move |_| {
            NotificationService::global().close_all();
            // Close popover after clearing all - user is done with notifications
            if let Some(ref close_cb) = on_close {
                close_cb();
            }
        });

        header.append(&clear_btn);
    }

    header
}

/// Populate the notification list with current notifications or empty state.
fn populate_notification_list(
    list: &GtkBox,
    on_close: Option<ClosePopoverCallback>,
    suppress_rebuild: &Rc<Cell<bool>>,
    last_scroll: &Rc<Cell<i64>>,
) {
    let service = NotificationService::global();

    if !service.backend_available() {
        add_empty_state(
            list,
            &tr!(
                "Another notification daemon is running.\nDisable it to use this notification center."
            ),
        );
        return;
    }

    // Transient notifications bypass the popover history per the freedesktop spec.
    let mut notifications: Vec<Notification> = service.history_notifications();

    if notifications.is_empty() {
        add_empty_state(list, &tr!("No notifications"));
        return;
    }

    // Sort by timestamp (newest first)
    notifications.sort_by(|a, b| {
        b.timestamp
            .partial_cmp(&a.timestamp)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for notification in &notifications {
        let revealer = Revealer::new();
        revealer.set_transition_type(RevealerTransitionType::SlideDown);
        revealer.set_transition_duration(
            ConfigManager::global().animation_duration(DISMISS_ANIMATION_MS as u32),
        );
        revealer.set_reveal_child(true);

        let row = build_notification_row(
            notification,
            on_close.clone(),
            list,
            &revealer,
            suppress_rebuild,
            last_scroll,
        );
        revealer.set_child(Some(&row));
        list.append(&revealer);
    }
}

fn add_empty_state(list: &GtkBox, message: &str) {
    let empty = GtkBox::new(Orientation::Vertical, 8);
    empty.add_css_class(notif::EMPTY);
    empty.set_valign(Align::Center);
    empty.set_halign(Align::Center);
    empty.set_vexpand(true);

    // Icon
    let empty_icon = Image::from_icon_name("notifications-disabled-symbolic");
    empty_icon.set_pixel_size(32);
    empty_icon.add_css_class(notif::EMPTY_ICON);
    empty_icon.add_css_class(color::MUTED);
    empty_icon.set_opacity(0.5);
    empty.append(&empty_icon);

    // Message
    let label = Label::new(Some(message));
    label.add_css_class(notif::EMPTY_LABEL);
    label.add_css_class(color::MUTED);
    label.set_justify(gtk4::Justification::Center);
    label.set_wrap(true);
    label.set_max_width_chars(50);
    empty.append(&label);

    list.append(&empty);
}

fn build_notification_row(
    notification: &Notification,
    on_close: Option<ClosePopoverCallback>,
    list: &GtkBox,
    revealer: &Revealer,
    suppress_rebuild: &Rc<Cell<bool>>,
    last_scroll: &Rc<Cell<i64>>,
) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 0);
    card.add_css_class(notif::ROW);
    card.add_css_class(card::BASE);

    // Add urgency class
    if notification.urgency == URGENCY_CRITICAL {
        card.add_css_class(notif::CRITICAL);
    } else if notification.urgency == URGENCY_LOW {
        card.add_css_class(notif::LOW);
    }

    // Main content row: icon + text + dismiss
    let main_row = GtkBox::new(Orientation::Horizontal, 8);
    card.append(&main_row);

    // App icon / avatar in a centered column
    let icon_container = GtkBox::new(Orientation::Vertical, 0);
    icon_container.set_halign(Align::Center);
    icon_container.set_valign(Align::Start);
    icon_container.set_width_request(56);

    let icon = create_notification_image_widget(notification);
    icon.add_css_class(notif::ROW_ICON);
    icon.set_halign(Align::Center);
    icon_container.append(&icon);

    main_row.append(&icon_container);

    // Content area
    let content = GtkBox::new(Orientation::Vertical, 2);
    content.set_hexpand(true);
    content.add_css_class(notif::ROW_CONTENT);

    // Top row: app name + timestamp
    let top_row = GtkBox::new(Orientation::Horizontal, 4);

    let app_label = Label::new(Some(&app_label_text(notification)));
    app_label.add_css_class(notif::APP_NAME);
    app_label.add_css_class(color::MUTED);
    app_label.set_xalign(0.0);
    app_label.set_hexpand(true);
    app_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    top_row.append(&app_label);

    let time_label = Label::new(Some(&format_timestamp(notification.timestamp)));
    time_label.add_css_class(notif::TIMESTAMP);
    time_label.add_css_class(color::MUTED);
    top_row.append(&time_label);

    content.append(&top_row);

    // Summary
    if !notification.summary.is_empty() {
        let summary_label = Label::new(Some(&notification.summary));
        summary_label.add_css_class(notif::SUMMARY);
        summary_label.set_xalign(0.0);
        summary_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        summary_label.set_single_line_mode(true);
        content.append(&summary_label);
    }

    let mut body_expand_button = None;

    if !notification.body.is_empty() {
        let on_close_link = on_close.clone();
        let body = create_notification_body(
            &notification.body,
            notif::BODY,
            None,
            Some(Rc::clone(last_scroll)),
            move || {
                if let Some(ref close_cb) = on_close_link {
                    close_cb();
                }
            },
        );

        content.append(&body.root);
        if let Some(controller) = body.prewarm_controller {
            card.add_controller(controller);
        }
        body_expand_button = Some(body.expand_button);
    }

    main_row.append(&content);

    let dismiss_btn = Button::new();
    dismiss_btn.set_has_frame(false);
    dismiss_btn.add_css_class(notif::DISMISS_BTN);
    dismiss_btn.add_css_class(button::RESET);
    dismiss_btn.set_valign(Align::Start);
    set_tooltip(&dismiss_btn, Some(&tr!("Dismiss")));

    let dismiss_icon = Image::from_icon_name("window-close-symbolic");
    dismiss_icon.add_css_class(notif::DISMISS_ICON);
    dismiss_icon.set_halign(Align::Center);
    dismiss_icon.set_valign(Align::Center);
    dismiss_btn.set_child(Some(&dismiss_icon));

    let notification_id = notification.id;
    // The button is a descendant of all three. Strong captures would keep
    // the entire list alive after the popover drops its content.
    let card_for_dismiss = card.downgrade();
    let revealer_for_dismiss = revealer.downgrade();
    let list_for_dismiss = list.downgrade();
    let suppress = Rc::clone(suppress_rebuild);
    let on_close_dismiss = on_close.clone();
    dismiss_btn.connect_clicked(move |btn| {
        let (Some(card), Some(revealer), Some(list)) = (
            card_for_dismiss.upgrade(),
            revealer_for_dismiss.upgrade(),
            list_for_dismiss.upgrade(),
        ) else {
            return;
        };

        // Prevent double-clicks from leaving suppress_rebuild stuck.
        btn.set_sensitive(false);

        suppress.set(true);
        NotificationService::global().close(notification_id);

        // Fade out the row content and collapse height via the Revealer
        card.add_css_class(notif::ROW_DISMISSING);
        crate::widgets::layer_shell_popover::animate_reveal(&revealer, false);

        // Remove immediately when animations are disabled.
        let duration = if ConfigManager::global().animations_enabled() {
            DISMISS_ANIMATION_DURATION
        } else {
            Duration::ZERO
        };

        let on_close = on_close_dismiss.clone();
        glib::timeout_add_local_once(duration, move || {
            list.remove(&revealer);
            // Close the popover when the last notification is dismissed
            if list.first_child().is_none()
                && let Some(ref close_cb) = on_close
            {
                close_cb();
            }
        });
    });

    main_row.append(&dismiss_btn);

    // Actions at the bottom (non-default actions) and optional expand button
    let non_default_actions: Vec<_> = notification
        .actions
        .iter()
        .filter(|(id, _)| id != "default")
        .collect();

    let has_expand = body_expand_button.is_some();

    // Determine primary action (default or explicit "Open")
    let mut default_action: Option<String> = None;
    let mut open_action: Option<String> = None;

    for (id, label) in &notification.actions {
        if id == "default" {
            default_action = Some(id.clone());
        } else if label == "Open" && open_action.is_none() {
            open_action = Some(id.clone());
        }
    }

    let primary_action = default_action.clone().or(open_action.clone());
    let has_other_actions = !non_default_actions.is_empty() || primary_action.is_some();

    if !non_default_actions.is_empty() || has_expand || primary_action.is_some() {
        let actions_row = GtkBox::new(Orientation::Horizontal, 8);
        actions_row.add_css_class(notif::ACTIONS);

        if let Some(expand_btn) = body_expand_button {
            actions_row.append(&expand_btn);

            if !has_other_actions {
                expand_btn
                    .bind_property("visible", &actions_row, "visible")
                    .sync_create()
                    .build();
            }
        }

        // Spacer between expand button and actions
        if has_expand && has_other_actions {
            let spacer = GtkBox::new(Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            actions_row.append(&spacer);
        } else if !has_expand {
            actions_row.set_halign(Align::End);
        }

        // Primary "Open" action button, if available
        if let Some(primary_id) = primary_action {
            let open_btn = crate::widgets::base::vp_button_with_label(&tr!("Open"));
            open_btn.add_css_class(notif::ACTION_BTN);
            open_btn.add_css_class(button::GHOST);

            let notification_id = notification.id;
            let on_close_for_open = on_close.clone();
            open_btn.connect_clicked(move |_| {
                NotificationService::global().invoke_action(notification_id, &primary_id);
                // Close popover when user opens/activates a notification
                if let Some(ref close_cb) = on_close_for_open {
                    close_cb();
                }
            });

            actions_row.append(&open_btn);
        }

        // Action buttons on the right (non-default actions like "Mark as Read", "Reply", etc.)
        // These do NOT close the popover - user may be processing multiple notifications
        for (action_id, action_label) in non_default_actions {
            let action_btn = crate::widgets::base::vp_button_with_label(action_label);
            action_btn.add_css_class(notif::ACTION_BTN);
            action_btn.add_css_class(button::GHOST);

            let notification_id = notification.id;
            let action_id = action_id.clone();
            action_btn.connect_clicked(move |_| {
                NotificationService::global().invoke_action(notification_id, &action_id);
            });

            actions_row.append(&action_btn);
        }

        card.append(&actions_row);
    }

    card
}

#[cfg(test)]
#[gtk4::test]
#[ignore = "UI regression test: requires a GTK display"]
fn test_ui_regression_notification_list_released_on_close() {
    let mut config = vibepanel_core::Config::default();
    config.theme.mode = "dark".into();
    ConfigManager::replace_global_for_test(config);

    // Closing the popover drops its content without clicking dismiss.
    let (list, revealer, card) = {
        let list = GtkBox::new(Orientation::Vertical, 0);
        let revealer = Revealer::new();
        let card = build_notification_row(
            &super::notifications_common::test_notification(URGENCY_LOW),
            None,
            &list,
            &revealer,
            &Rc::new(Cell::new(false)),
            &Rc::new(Cell::new(0)),
        );
        revealer.set_child(Some(&card));
        list.append(&revealer);
        (list.downgrade(), revealer.downgrade(), card.downgrade())
    };
    assert!(list.upgrade().is_none(), "notification list retained");
    assert!(revealer.upgrade().is_none(), "row revealer retained");
    assert!(card.upgrade().is_none(), "notification card retained");
}
