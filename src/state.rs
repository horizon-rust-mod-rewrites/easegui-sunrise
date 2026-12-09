//! Runtime screen and widget animation state tracker.

use mod_api::{ClientHost, ScreenView, ScreenWidgetId, ScreenWidgets};

use crate::config::{RuntimeConfig, SettingKeys};
use crate::easing::{
    BASELINE_HEIGHT, BASELINE_WIDTH, calculate_progress, evaluate_widget_frame,
};
use crate::screens::classify_screen;

/// Vanilla transparent screen background base RGB (`0x101010`).
const TRANSPARENT_BG_RGB: u32 = 0x0010_1010;

/// Per-widget animation tracking record captured on `screen_init_post`.
#[derive(Clone, Copy, Debug)]
struct TrackedWidget {
    id: ScreenWidgetId,
    base_rect: [f32; 4],
    base_alpha: f32,
    start_ms: u64,
    delay_ms: u64,
    finished: bool,
}

/// Mutable client state for EaseGUI screen and widget animations.
#[derive(Debug)]
pub struct EaseGuiState {
    pub config: RuntimeConfig,
    pub config_synced: bool,
    screen_id: Option<String>,
    screen_open_ms: Option<u64>,
    gui_size: [f32; 2],
    resize_grace_frames: u32,
    widgets: Vec<TrackedWidget>,
}

impl Default for EaseGuiState {
    fn default() -> Self {
        Self {
            config: RuntimeConfig::default(),
            config_synced: false,
            screen_id: None,
            screen_open_ms: None,
            gui_size: [BASELINE_WIDTH, BASELINE_HEIGHT],
            resize_grace_frames: 0,
            widgets: Vec::new(),
        }
    }
}

impl EaseGuiState {
    /// Lazily reads persisted settings from Sunrise on the first `ClientHost` call.
    pub fn ensure_config_synced(&mut self, host: &dyn ClientHost, keys: Option<&SettingKeys>) {
        if !self.config_synced {
            if let Some(keys) = keys {
                self.config.read_from_host(host, keys);
                self.config_synced = true;
            }
        }
    }

    /// Updates cached GUI window size (in GUI pixels).
    pub fn update_gui_size(&mut self, width: f32, height: f32) {
        if width > 0.0 && height > 0.0 {
            self.gui_size = [width, height];
        }
    }

    /// Called on `Hooks::window_resize` so resizing finishes active animations cleanly
    /// instead of replaying them (matching `ScreenStateTracker.resizeGraceFrames`).
    pub fn on_window_resize(&mut self, gui_width: u32, gui_height: u32, host: &mut dyn ClientHost) {
        self.update_gui_size(gui_width as f32, gui_height as f32);
        self.resize_grace_frames = 3;
        self.finish_all_widgets(host);
    }

    /// Called on `Hooks::screen_opening` when the foreground screen is transitioning.
    pub fn on_screen_opening(&mut self, current_id: &str, new_id: &str) {
        if current_id == new_id && new_id != "chat" {
            return;
        }
        self.screen_id = if new_id == "playing" {
            None
        } else {
            Some(new_id.to_owned())
        };
        self.screen_open_ms = None;
        self.resize_grace_frames = 0;
        self.widgets.clear();
    }

    /// Called on `Hooks::screen_closing`.
    pub fn on_screen_closing(&mut self) {
        self.widgets.clear();
    }

    /// Captures all initialized widgets on `screen_init_post` and applies their `t = 0`
    /// starting bounds and opacity immediately so there is no one-frame flash.
    pub fn on_screen_init_post(
        &mut self,
        now_ms: u64,
        screen: &ScreenView<'_>,
        widgets: &mut dyn ScreenWidgets,
    ) {
        self.widgets.clear();
        self.screen_id = Some(screen.id.to_owned());
        if self.screen_open_ms.is_none() {
            self.screen_open_ms = Some(now_ms);
        }

        // For non-container screens `screen.rect` is the full window in GUI pixels.
        if screen.menu.is_none() && screen.rect[2] > 0.0 && screen.rect[3] > 0.0 {
            self.gui_size = [screen.rect[2], screen.rect[3]];
        }

        if self.resize_grace_frames > 0 {
            return;
        }

        let group = classify_screen(screen.id);
        if !self.config.is_group_enabled(group) {
            return;
        }

        let profile = self.config.widget_profile;
        if profile.duration_ms == 0 {
            return;
        }

        let [gui_w, gui_h] = self.gui_size;
        let snapshot: Vec<TrackedWidget> = widgets
            .children()
            .iter()
            .filter(|child| child.visible && child.rect[2] > 0.0 && child.rect[3] > 0.0)
            .map(|child| {
                let delay_ms = profile.cascade_delay_for(child.rect[0], child.rect[1], gui_w, gui_h);
                TrackedWidget {
                    id: child.id,
                    base_rect: child.rect,
                    base_alpha: child.alpha,
                    start_ms: now_ms,
                    delay_ms,
                    finished: false,
                }
            })
            .collect();

        // Place widgets at their starting pose immediately on init.
        for item in &snapshot {
            let initial = evaluate_widget_frame(item.base_rect, item.base_alpha, &profile, 0.0);
            let _ = widgets.set_bounds(item.id, initial.rect);
            let _ = widgets.set_alpha(item.id, initial.alpha);
        }

        self.widgets = snapshot;
    }

    /// Advances all active widget animations once per frame in `Hooks::render_frame_pre`.
    pub fn on_render_frame_pre(&mut self, host: &mut dyn ClientHost) {
        if self.resize_grace_frames > 0 {
            self.resize_grace_frames -= 1;
        }

        if self.widgets.is_empty() {
            return;
        }

        // Drop stale widget state if no screen is open.
        if host.observed_screen_id().is_none() {
            self.widgets.clear();
            self.screen_open_ms = None;
            return;
        }

        let now_ms = host.millis();
        let profile = self.config.widget_profile;

        let Some(screen_widgets) = host.screen_widgets() else {
            return;
        };

        let mut any_active = false;
        for item in &mut self.widgets {
            if item.finished {
                continue;
            }

            let elapsed_ms = now_ms as i64 - item.start_ms as i64 - item.delay_ms as i64;
            if elapsed_ms >= profile.duration_ms as i64 || !self.config.enabled || !profile.enabled {
                let _ = screen_widgets.set_bounds(item.id, item.base_rect);
                let _ = screen_widgets.set_alpha(item.id, item.base_alpha);
                item.finished = true;
            } else {
                let raw_progress = if elapsed_ms <= 0 {
                    0.0
                } else {
                    (elapsed_ms as f32 / profile.duration_ms as f32).clamp(0.0, 1.0)
                };
                let frame = evaluate_widget_frame(item.base_rect, item.base_alpha, &profile, raw_progress);
                let _ = screen_widgets.set_bounds(item.id, frame.rect);
                let _ = screen_widgets.set_alpha(item.id, frame.alpha);
                any_active = true;
            }
        }

        if !any_active {
            self.widgets.clear();
        }
    }

    /// Computes the animated ARGB dimming color for `Hooks::screen_transparent_background`.
    pub fn transparent_background_argb(&mut self, now_ms: u64) -> u32 {
        let open_ms = *self.screen_open_ms.get_or_insert(now_ms);
        let elapsed_ms = now_ms.saturating_sub(open_ms) as i64;
        let progress = calculate_progress(
            elapsed_ms,
            self.config.background_duration_ms,
            self.config.background_easing,
        );

        let target_alpha = (self.config.background_dimming_intensity * 255.0)
            .round()
            .clamp(0.0, 255.0);
        let final_alpha = (target_alpha * progress).round().clamp(0.0, 255.0) as u32;
        (final_alpha << 24) | TRANSPARENT_BG_RGB
    }

    fn finish_all_widgets(&mut self, host: &mut dyn ClientHost) {
        if self.widgets.is_empty() {
            return;
        }
        if let Some(screen_widgets) = host.screen_widgets() {
            for item in &mut self.widgets {
                if !item.finished {
                    let _ = screen_widgets.set_bounds(item.id, item.base_rect);
                    let _ = screen_widgets.set_alpha(item.id, item.base_alpha);
                    item.finished = true;
                }
            }
        }
        self.widgets.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_background_fades_from_zero_to_target_intensity() {
        let mut state = EaseGuiState::default();
        state.config.background_duration_ms = 300;
        state.config.background_dimming_intensity = 0.20;

        let start = state.transparent_background_argb(1000);
        assert_eq!(start >> 24, 0);
        assert_eq!(start & 0x00FF_FFFF, TRANSPARENT_BG_RGB);

        let mid = state.transparent_background_argb(1150);
        let mid_alpha = mid >> 24;
        assert!(mid_alpha > 0 && mid_alpha < 51);

        let end = state.transparent_background_argb(1300);
        assert_eq!(end >> 24, 51); // round(0.20 * 255) = 51
    }
}
