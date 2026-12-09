//! EaseGUI for Sunrise: a port of EaseGUI (https://modrinth.com/mod/easegui), started with Hopper.
//!
//! Ported from EaseGUI's public source code (<https://github.com/Weyne1/EaseGUI>, LGPL-3.0-or-later).
//!
//! ## What is ported via Sunrise's public `mod_api`
//! - Full easing curve library (all 13 `EasingType` curves), `PivotPoint`, `CascadeDirection`,
//!   `AnimationProfile`, and resolution-independent cascade timing (`960x540` virtual baseline).
//! - Native Sunrise `Options > Mods` settings (`Registrar::register_setting`, `categorize_setting`,
//!   `Hooks::setting_changed`) covering global animation toggles, background dimming/blur, widget
//!   animation profile parameters, and screen-group toggles.
//! - Per-screen widget animations (offset, pivot-anchored scale, cubic-eased alpha fade, and
//!   directional cascade) driven through `Hooks::screen_init_post` + `Hooks::render_frame_pre`
//!   and `ClientHost::screen_widgets()`.
//! - Animated transparent screen background dimming and optional menu background blur via
//!   `Hooks::screen_transparent_background` + `ClientHost::apply_screen_blur()`.
//! - Screen transition tracking (`Hooks::screen_opening`, `Hooks::screen_closing`) and window
//!   resize grace handling (`Hooks::window_resize`).
//!
//! ## Not yet possible in Sunrise build `814d486` (left as TODOs)
//! - TODO: Container panel/slot/item/text/PiP pose-stack animation (`AbstractContainerScreen`,
//!   `GuiItemRenderState`, `GuiTextRenderState`, `PictureInPictureRenderer`): Sunrise's
//!   `DrawContext` does not wrap the game's own container panel or item rendering in a mod-controlled
//!   pose stack.
//! - TODO: Title screen logo letter-by-letter animation (`LogoRenderer`) and splash text scale
//!   animation (`SplashRenderer`): Sunrise does not expose logo or splash draw hooks or hide toggles.
//! - TODO: Per-entry animations inside `AbstractSelectionList` and `AdvancementsScreen` window/tab
//!   animations: list entries and advancement tabs are not exposed as `ScreenChild` widgets.
//! - TODO: Fractional per-frame blur radius easing (`Options#getMenuBackgroundBlurriness`):
//!   `ClientHost::apply_screen_blur()` uses the player's configured `menu_blur_radius()` without a
//!   per-frame radius override.

pub mod config;
pub mod easing;
pub mod screens;
pub mod state;

use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, ClientHost, Flow, Hooks, Host, Registrar, RegistrationContext, RenderFramePreEvent,
    ScreenClosingEvent, ScreenInitPostEvent, ScreenOpening, ScreenOpeningEvent,
    ScreenTransparentBackgroundEvent, SettingChangedEvent, WindowResizeEvent,
};

use crate::config::{SettingKeys, register_settings};
use crate::screens::is_background_effect_allowed;
use crate::state::EaseGuiState;

pub const ID: &str = "easegui";

#[derive(Default)]
struct Easegui {
    keys: OnceLock<SettingKeys>,
    state: Mutex<EaseGuiState>,
}

#[mod_api::sunrise_mod]
impl Hooks for Easegui {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        if let Some(keys) = register_settings(r) {
            let _ = self.keys.set(keys);
        }
    }

    fn setting_changed(&self, _host: &dyn Host, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != ID {
            return;
        }
        if let Ok(mut state) = self.state.lock() {
            state.config.apply_change(event.key, event.value);
        }
    }

    fn window_resize(&self, host: &mut dyn ClientHost, event: &mut WindowResizeEvent) {
        if let Ok(mut state) = self.state.lock() {
            state.ensure_config_synced(host, self.keys.get());
            state.on_window_resize(event.gui_width, event.gui_height, host);
        }
    }

    fn screen_opening(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        if let Ok(mut state) = self.state.lock() {
            state.ensure_config_synced(host, self.keys.get());
            state.on_screen_opening(event.current.id, event.new.id);
        }
        None
    }

    fn screen_closing(&self, _host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        if let Ok(mut state) = self.state.lock() {
            state.on_screen_closing();
        }
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if let Ok(mut state) = self.state.lock() {
            state.ensure_config_synced(host, self.keys.get());
            let now_ms = host.millis();
            state.on_screen_init_post(now_ms, event.screen, event.widgets);
        }
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _event: &mut RenderFramePreEvent) {
        if let Ok(mut state) = self.state.lock() {
            state.ensure_config_synced(host, self.keys.get());
            state.on_render_frame_pre(host);
        }
    }

    fn screen_transparent_background(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenTransparentBackgroundEvent<'_>,
    ) -> Flow {
        if !is_background_effect_allowed(event.screen) {
            return Flow::Continue;
        }

        let [w, h] = event.batch.size();
        let (blur_enabled, animated_argb) = {
            let Ok(mut state) = self.state.lock() else {
                return Flow::Continue;
            };
            state.ensure_config_synced(host, self.keys.get());
            state.update_gui_size(w, h);
            let now_ms = host.millis();
            let argb = state.transparent_background_argb(now_ms);
            (state.config.blur_transparent_screens, argb)
        };

        if blur_enabled && host.menu_blur_radius() > 0.0 {
            let _ = host.apply_screen_blur();
        }

        event
            .batch
            .fill_gradient([0.0, 0.0, w, h], animated_argb, animated_argb);
        Flow::Cancel
    }
}
