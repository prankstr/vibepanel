//! Power actions (shut down, reboot, suspend, ...) shared by quick settings
//! and the power menu.
//!
//! Which actions are shown and the command each one runs come from the
//! `[power]` config section. The legacy `*_command` options in
//! `[widgets.quick_settings]` still work and win over `[power]`.

use std::cell::Cell;
use std::process::{Command, Stdio};

use gtk4::{gio, glib};
use tr::tr;
use tracing::{debug, warn};
use vibepanel_core::Config;
use vibepanel_core::config::PowerConfig;

use crate::services::compositor::CompositorManager;
use crate::services::config_manager::ConfigManager;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Shutdown,
    Reboot,
    Suspend,
    Hibernate,
    Lock,
    Logout,
}

impl PowerAction {
    /// Parse a `power.actions` entry. Config validation rejects unknown ids.
    fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "shutdown" => Self::Shutdown,
            "reboot" => Self::Reboot,
            "suspend" => Self::Suspend,
            "hibernate" => Self::Hibernate,
            "lock" => Self::Lock,
            "logout" => Self::Logout,
            _ => return None,
        })
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Shutdown => "shutdown",
            Self::Reboot => "reboot",
            Self::Suspend => "suspend",
            Self::Hibernate => "hibernate",
            Self::Lock => "lock",
            Self::Logout => "logout",
        }
    }

    /// Icon name (GTK/Material mapped by `IconsService`).
    pub fn icon(self) -> &'static str {
        match self {
            Self::Shutdown => "system-shutdown-symbolic",
            Self::Reboot => "system-reboot-symbolic",
            Self::Suspend => "system-suspend-symbolic",
            Self::Hibernate => "system-hibernate-symbolic",
            Self::Lock => "system-lock-screen-symbolic",
            Self::Logout => "system-log-out-symbolic",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Shutdown => tr!("Shut Down"),
            Self::Reboot => tr!("Reboot"),
            Self::Suspend => tr!("Suspend"),
            Self::Hibernate => tr!("Hibernate"),
            Self::Lock => tr!("Lock"),
            Self::Logout => tr!("Log Out"),
        }
    }

    /// Subtitle for a control that runs this action when held.
    pub fn hold_hint(self) -> String {
        match self {
            Self::Shutdown => tr!("Hold to shut down"),
            Self::Reboot => tr!("Hold to reboot"),
            Self::Suspend => tr!("Hold to suspend"),
            Self::Hibernate => tr!("Hold to hibernate"),
            Self::Lock => tr!("Hold to lock"),
            Self::Logout => tr!("Hold to log out"),
        }
    }

    fn command(self, power: &PowerConfig) -> &str {
        match self {
            Self::Shutdown => &power.shutdown_command,
            Self::Reboot => &power.reboot_command,
            Self::Suspend => &power.suspend_command,
            Self::Hibernate => &power.hibernate_command,
            Self::Lock => &power.lock_command,
            Self::Logout => &power.logout_command,
        }
    }
}

/// `[power]` with the legacy `[widgets.quick_settings]` command overrides applied.
fn effective_config(config: &Config) -> PowerConfig {
    let mut power = config.power.clone();
    let Some(quick_settings) = config.widgets.get_options("quick_settings") else {
        return power;
    };
    let legacy = [
        ("shutdown_command", &mut power.shutdown_command),
        ("reboot_command", &mut power.reboot_command),
        ("suspend_command", &mut power.suspend_command),
        ("lock_command", &mut power.lock_command),
        ("logout_command", &mut power.logout_command),
    ];
    for (key, command) in legacy {
        if let Some(value) = quick_settings.options.get(key).and_then(|v| v.as_str()) {
            *command = value.to_string();
        }
    }
    power
}

thread_local! {
    /// logind's answer to `CanHibernate`, once [`probe_hibernate`] has it.
    static CAN_HIBERNATE: Cell<bool> = const { Cell::new(false) };
}

/// Ask logind whether the system can hibernate, without blocking. Until the
/// answer arrives (normally within milliseconds), hibernate is hidden.
pub fn probe_hibernate() {
    gio::bus_get(gio::BusType::System, None::<&gio::Cancellable>, |result| {
        let connection = match result {
            Ok(connection) => connection,
            Err(e) => {
                debug!("Power: no system bus, hiding hibernate: {}", e);
                CAN_HIBERNATE.set(false);
                return;
            }
        };
        connection.call(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
            "CanHibernate",
            None,
            Some(glib::VariantTy::new("(s)").expect("valid variant type")),
            gio::DBusCallFlags::NONE,
            5000,
            None::<&gio::Cancellable>,
            |result| {
                let answer = match result {
                    Ok(reply) => reply.get::<(String,)>().map(|(answer,)| answer),
                    Err(e) => {
                        debug!("Power: CanHibernate failed: {}", e);
                        None
                    }
                };
                let supported = hibernate_supported(answer.as_deref());
                debug!(
                    "Power: logind CanHibernate = {:?}, hibernate {}",
                    answer,
                    if supported { "shown" } else { "hidden" }
                );
                CAN_HIBERNATE.set(supported);
            },
        );
    });
}

/// Whether logind's `CanHibernate` answer means hibernate can be offered.
/// "challenge" means it needs authentication, which polkit handles.
fn hibernate_supported(answer: Option<&str>) -> bool {
    matches!(answer, Some("yes" | "challenge"))
}

/// The configured actions, in display order, without hibernate when the
/// system can't hibernate.
pub fn actions(power: &PowerConfig) -> Vec<PowerAction> {
    available_actions(power, CAN_HIBERNATE.get())
}

fn available_actions(power: &PowerConfig, can_hibernate: bool) -> Vec<PowerAction> {
    power
        .actions
        .iter()
        .filter_map(|id| PowerAction::from_id(id))
        .filter(|&action| action != PowerAction::Hibernate || can_hibernate)
        .collect()
}

/// Run `action` with the command currently configured, read when it runs so
/// config edits apply without rebuilding anything.
pub fn execute(action: PowerAction) {
    let power = effective_config(&ConfigManager::global().config_snapshot());
    // A reload can remove an action while its tile or row is still visible.
    if !actions(&power).contains(&action) {
        debug!("Power action {} no longer available, ignoring", action.id());
        return;
    }
    let command = action.command(&power).trim();

    // Logout quits the compositor through its IPC unless overridden.
    if action == PowerAction::Logout && command.is_empty() {
        debug!("Executing logout via compositor IPC");
        CompositorManager::global().quit_compositor();
        return;
    }

    if command.is_empty() {
        warn!("Power action {} has no command", action.id());
        return;
    }

    debug!("Executing power action {}: sh -c {}", action.id(), command);

    let action_id = action.id();
    let command = command.to_string();
    match Command::new("sh")
        .arg("-c")
        .arg(&command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => {
            debug!("Power action {} spawned successfully", action_id);
            std::thread::spawn(move || match child.wait_with_output() {
                Ok(output) if output.status.success() => {}
                Ok(output) => {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let stderr = stderr.trim();
                    if stderr.is_empty() {
                        warn!(
                            "Power action {} command {:?} exited with {}",
                            action_id, command, output.status
                        );
                    } else {
                        warn!(
                            "Power action {} command {:?} exited with {}: {}",
                            action_id, command, output.status, stderr
                        );
                    }
                }
                Err(e) => warn!(
                    "Failed to wait for power action {} command {:?}: {}",
                    action_id, command, e
                ),
            });
        }
        Err(e) => warn!(
            "Failed to execute power action {} with command {:?}: {}",
            action_id, command, e
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_quick_settings_commands_win_over_power() {
        let config: Config = toml::from_str(
            r#"
            [power]
            reboot_command = "loginctl reboot"
            lock_command = "hyprlock"

            [widgets.quick_settings]
            lock_command = "swaylock"
            logout_command = "niri msg action quit"
            "#,
        )
        .expect("config should parse");

        let power = effective_config(&config);
        assert_eq!(power.shutdown_command, "systemctl poweroff");
        assert_eq!(power.reboot_command, "loginctl reboot");
        assert_eq!(power.lock_command, "swaylock");
        assert_eq!(power.logout_command, "niri msg action quit");
        assert_eq!(effective_config(&Config::default()), PowerConfig::default());
    }

    #[test]
    fn actions_follow_config_order_and_hide_unsupported_hibernate() {
        let power = PowerConfig {
            actions: ["lock", "hibernate", "shutdown"].map(String::from).to_vec(),
            ..PowerConfig::default()
        };
        assert_eq!(
            available_actions(&power, true),
            [
                PowerAction::Lock,
                PowerAction::Hibernate,
                PowerAction::Shutdown
            ]
        );
        assert_eq!(
            available_actions(&power, false),
            [PowerAction::Lock, PowerAction::Shutdown]
        );
    }
}
