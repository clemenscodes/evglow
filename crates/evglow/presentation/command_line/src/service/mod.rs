mod error;

pub(crate) use error::ServiceError;

use crate::arguments::Arguments;
use crate::composition::Composition;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use evglow_application::broadcast::KeyboardBroadcast;
use evglow_application::composition::Adapters;
use evglow_application::port::journal::Journal as _;
use evglow_application::port::journal::entry::JournalEntry;
use evglow_application::port::setting_repository::SettingRepository as _;
use evglow_application::setting::Setting;
use evglow_infrastructure_concurrency_futures::Concurrency;
use evglow_infrastructure_device_hub_evdev::DeviceHub;
use evglow_infrastructure_journal_tracing_subscriber::Journal;
use evglow_infrastructure_keyboard_channel_tokio::KeyboardChannel;
use evglow_infrastructure_pattern_regular_expression::{Pattern, PatternError};
use evglow_infrastructure_pause_tokio::Pause;
use evglow_infrastructure_request_listener_axum::RequestListener;
use evglow_infrastructure_setting_repository_toml::SettingRepository;
use evglow_infrastructure_window_focus_hyprland::WindowFocus;
use tokio::runtime::{Handle, Runtime};

#[derive(Debug)]
pub(crate) struct KeyboardService {
    setting: Setting,
    journal: Journal,
    runtime: Runtime,
}

impl Layer for KeyboardService {
    type Layer = PresentationLayer;
}

impl KeyboardService {
    pub(crate) fn journal(&self) -> &Journal {
        &self.journal
    }

    pub(crate) fn try_broadcast_keys(&self) -> Result<(), ServiceError> {
        let entry = JournalEntry::Setting {
            setting: &self.setting,
        };
        self.journal.write_entry(&entry);
        let broadcast = self.try_compose_broadcast(self.runtime.handle())?;
        self.runtime
            .block_on(broadcast.try_broadcast_keys())
            .map_err(ServiceError::from)
    }

    fn try_compose_broadcast(
        &self,
        runtime: &Handle,
    ) -> Result<KeyboardBroadcast<Composition>, ServiceError> {
        let setting = &self.setting;
        let window_setting = setting.window_setting();
        let maybe_class_pattern = Self::try_compile_pattern(window_setting.maybe_class_pattern())?;
        let maybe_title_pattern = Self::try_compile_pattern(window_setting.maybe_title_pattern())?;
        let overlay_record = setting.try_compose_overlay()?;
        let keyboard_channel = KeyboardChannel::from(runtime);
        let request_listener = RequestListener::from((keyboard_channel.clone(), overlay_record));
        let adapters = Adapters::from((
            Concurrency::from(()),
            DeviceHub::from(()),
            self.journal.clone(),
            keyboard_channel,
            Pause::from(()),
            request_listener,
            WindowFocus::from(()),
        ));
        let device_setting = setting.device_setting().clone();
        let socket_address = setting.compose_socket_address();
        Ok(KeyboardBroadcast::from((
            adapters,
            device_setting,
            maybe_class_pattern,
            maybe_title_pattern,
            socket_address,
        )))
    }

    fn try_compile_pattern(maybe_pattern: Option<&str>) -> Result<Option<Pattern>, PatternError> {
        maybe_pattern.map(Pattern::try_from).transpose()
    }

    fn try_compose_setting(arguments: Arguments) -> Result<Setting, ServiceError> {
        let file_setting = arguments
            .maybe_setting_path()
            .map_or(Ok(Setting::default()), |path| {
                SettingRepository::from(()).try_read_setting(path)
            })?;
        Ok(Setting::from(arguments).merge_setting(file_setting))
    }
}

impl TryFrom<Arguments> for KeyboardService {
    type Error = ServiceError;

    fn try_from(arguments: Arguments) -> Result<Self, Self::Error> {
        let setting = Self::try_compose_setting(arguments)?;
        let journal = Journal::try_from(setting.maybe_log_path())?;
        Runtime::new()
            .map(|runtime| Self {
                setting,
                journal,
                runtime,
            })
            .map_err(ServiceError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn a_value_that_is_wrong_is_an_error() {
        let texts = [
            "--class (",
            "--title (",
            "--layout dvorak",
            "--device-path /dev/null",
        ];

        let errors = texts.map(|text| {
            let texts = "evglow".split(' ').chain(text.split(' '));
            let arguments = Arguments::parse_from(texts);
            let service = KeyboardService::try_from(arguments).unwrap();
            service.try_broadcast_keys().unwrap_err()
        });

        assert!(matches!(
            errors,
            [
                ServiceError::Pattern { .. },
                ServiceError::Pattern { .. },
                ServiceError::Overlay { .. },
                ServiceError::Broadcast { .. },
            ]
        ));
    }

    #[test]
    fn a_log_that_does_not_open_is_an_error() {
        let arguments = Arguments::parse_from(["evglow", "--log", "/dev/null/evglow.log"]);

        let outcome = KeyboardService::try_from(arguments);

        assert!(matches!(outcome, Err(ServiceError::Journal { .. })));
    }
}
