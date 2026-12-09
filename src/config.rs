//! EaseGUI configuration backed by Sunrise's native `Registrar::register_setting` API.

use mod_api::{ClientHost, Registrar, SettingKey, SettingSpec, SettingValue};

use crate::easing::{AnimationProfile, CascadeDirection, EasingType, PivotPoint};
use crate::screens::ScreenGroup;

const CAT_GLOBAL: &str = "easegui.main.subtitle.global";
const CAT_WIDGETS: &str = "easegui.main.button.button_like";
const CAT_SCREENS: &str = "easegui.main.subtitle.screens";

/// Owner-bound handles minted in `Hooks::register`.
#[derive(Clone, Copy, Debug)]
pub struct SettingKeys {
    pub enabled: SettingKey,
    pub background_duration_ms: SettingKey,
    pub background_easing: SettingKey,
    pub blur_transparent_screens: SettingKey,
    pub background_dimming_intensity: SettingKey,

    pub widget_enabled: SettingKey,
    pub widget_duration_ms: SettingKey,
    pub widget_offset_x: SettingKey,
    pub widget_offset_y: SettingKey,
    pub widget_scale_x: SettingKey,
    pub widget_scale_y: SettingKey,
    pub widget_initial_alpha: SettingKey,
    pub widget_cascade_delay_ms: SettingKey,
    pub widget_cascade_direction: SettingKey,
    pub widget_easing: SettingKey,
    pub widget_pivot: SettingKey,

    pub animate_basic_screens: SettingKey,
    pub animate_world_screens: SettingKey,
    pub animate_editor_screens: SettingKey,
    pub animate_container_screens: SettingKey,
    pub animate_other_screens: SettingKey,
}

/// Live in-memory copy of the user's EaseGUI settings.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeConfig {
    pub enabled: bool,
    pub background_duration_ms: u64,
    pub background_easing: EasingType,
    pub blur_transparent_screens: bool,
    pub background_dimming_intensity: f32,
    pub widget_profile: AnimationProfile,
    pub animate_basic_screens: bool,
    pub animate_world_screens: bool,
    pub animate_editor_screens: bool,
    pub animate_container_screens: bool,
    pub animate_other_screens: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            background_duration_ms: 300,
            background_easing: EasingType::EaseOutCubic,
            blur_transparent_screens: true,
            background_dimming_intensity: 0.20,
            widget_profile: AnimationProfile::default_button_profile(),
            animate_basic_screens: true,
            animate_world_screens: true,
            animate_editor_screens: true,
            // Matches WidgetAnimator.java: individual widgets inside containers are skipped by default.
            animate_container_screens: false,
            // Matches EaseGUIScreenRegistry.OTHER: disabled by default.
            animate_other_screens: false,
        }
    }
}

impl RuntimeConfig {
    /// Whether widget animations are enabled for the given screen group.
    pub fn is_group_enabled(&self, group: ScreenGroup) -> bool {
        if !self.enabled || !self.widget_profile.enabled {
            return false;
        }
        match group {
            ScreenGroup::Basic => self.animate_basic_screens,
            ScreenGroup::Worlds => self.animate_world_screens,
            ScreenGroup::Editors => self.animate_editor_screens,
            ScreenGroup::Containers => self.animate_container_screens,
            ScreenGroup::Other => self.animate_other_screens,
        }
    }

    /// Reads all registered settings from `host`.
    pub fn read_from_host(&mut self, host: &dyn ClientHost, keys: &SettingKeys) {
        if let Ok(v) = host.setting_bool(keys.enabled) {
            self.enabled = v;
        }
        if let Ok(v) = host.setting_f64(keys.background_duration_ms) {
            self.background_duration_ms = v.max(0.0).round() as u64;
        }
        if let Ok(v) = host.setting_choice(keys.background_easing) {
            self.background_easing = EasingType::from_index(v as usize);
        }
        if let Ok(v) = host.setting_bool(keys.blur_transparent_screens) {
            self.blur_transparent_screens = v;
        }
        if let Ok(v) = host.setting_f64(keys.background_dimming_intensity) {
            self.background_dimming_intensity = (v as f32).clamp(0.0, 1.0);
        }

        if let Ok(v) = host.setting_bool(keys.widget_enabled) {
            self.widget_profile.enabled = v;
        }
        if let Ok(v) = host.setting_f64(keys.widget_duration_ms) {
            self.widget_profile.duration_ms = v.max(0.0).round() as u64;
        }
        if let Ok(v) = host.setting_f64(keys.widget_offset_x) {
            self.widget_profile.initial_offset[0] = v as f32;
        }
        if let Ok(v) = host.setting_f64(keys.widget_offset_y) {
            self.widget_profile.initial_offset[1] = v as f32;
        }
        if let Ok(v) = host.setting_f64(keys.widget_scale_x) {
            self.widget_profile.initial_scale[0] = (v as f32).max(0.05);
        }
        if let Ok(v) = host.setting_f64(keys.widget_scale_y) {
            self.widget_profile.initial_scale[1] = (v as f32).max(0.05);
        }
        if let Ok(v) = host.setting_f64(keys.widget_initial_alpha) {
            self.widget_profile.initial_alpha = (v as f32).clamp(0.0, 1.0);
        }
        if let Ok(v) = host.setting_f64(keys.widget_cascade_delay_ms) {
            self.widget_profile.cascade_delay_ms = v.max(0.0).round() as u64;
        }
        if let Ok(v) = host.setting_choice(keys.widget_cascade_direction) {
            self.widget_profile.cascade_direction = CascadeDirection::from_index(v as usize);
        }
        if let Ok(v) = host.setting_choice(keys.widget_easing) {
            self.widget_profile.easing = EasingType::from_index(v as usize);
        }
        if let Ok(v) = host.setting_choice(keys.widget_pivot) {
            self.widget_profile.pivot = PivotPoint::from_index(v as usize);
        }

        if let Ok(v) = host.setting_bool(keys.animate_basic_screens) {
            self.animate_basic_screens = v;
        }
        if let Ok(v) = host.setting_bool(keys.animate_world_screens) {
            self.animate_world_screens = v;
        }
        if let Ok(v) = host.setting_bool(keys.animate_editor_screens) {
            self.animate_editor_screens = v;
        }
        if let Ok(v) = host.setting_bool(keys.animate_container_screens) {
            self.animate_container_screens = v;
        }
        if let Ok(v) = host.setting_bool(keys.animate_other_screens) {
            self.animate_other_screens = v;
        }
    }

    /// Applies an incremental update from `Hooks::setting_changed`.
    pub fn apply_change(&mut self, key: &str, value: SettingValue) {
        match (key, value) {
            ("enabled", SettingValue::Toggle(v)) => self.enabled = v,
            ("background_duration_ms", SettingValue::Range(v)) => {
                self.background_duration_ms = v.max(0.0).round() as u64;
            }
            ("background_easing", SettingValue::Choice(v)) => {
                self.background_easing = EasingType::from_index(v);
            }
            ("blur_transparent_screens", SettingValue::Toggle(v)) => {
                self.blur_transparent_screens = v;
            }
            ("background_dimming_intensity", SettingValue::Range(v)) => {
                self.background_dimming_intensity = (v as f32).clamp(0.0, 1.0);
            }
            ("widget_enabled", SettingValue::Toggle(v)) => self.widget_profile.enabled = v,
            ("widget_duration_ms", SettingValue::Range(v)) => {
                self.widget_profile.duration_ms = v.max(0.0).round() as u64;
            }
            ("widget_offset_x", SettingValue::Range(v)) => {
                self.widget_profile.initial_offset[0] = v as f32;
            }
            ("widget_offset_y", SettingValue::Range(v)) => {
                self.widget_profile.initial_offset[1] = v as f32;
            }
            ("widget_scale_x", SettingValue::Range(v)) => {
                self.widget_profile.initial_scale[0] = (v as f32).max(0.05);
            }
            ("widget_scale_y", SettingValue::Range(v)) => {
                self.widget_profile.initial_scale[1] = (v as f32).max(0.05);
            }
            ("widget_initial_alpha", SettingValue::Range(v)) => {
                self.widget_profile.initial_alpha = (v as f32).clamp(0.0, 1.0);
            }
            ("widget_cascade_delay_ms", SettingValue::Range(v)) => {
                self.widget_profile.cascade_delay_ms = v.max(0.0).round() as u64;
            }
            ("widget_cascade_direction", SettingValue::Choice(v)) => {
                self.widget_profile.cascade_direction = CascadeDirection::from_index(v);
            }
            ("widget_easing", SettingValue::Choice(v)) => {
                self.widget_profile.easing = EasingType::from_index(v);
            }
            ("widget_pivot", SettingValue::Choice(v)) => {
                self.widget_profile.pivot = PivotPoint::from_index(v);
            }
            ("animate_basic_screens", SettingValue::Toggle(v)) => self.animate_basic_screens = v,
            ("animate_world_screens", SettingValue::Toggle(v)) => self.animate_world_screens = v,
            ("animate_editor_screens", SettingValue::Toggle(v)) => self.animate_editor_screens = v,
            ("animate_container_screens", SettingValue::Toggle(v)) => {
                self.animate_container_screens = v;
            }
            ("animate_other_screens", SettingValue::Toggle(v)) => self.animate_other_screens = v,
            _ => {}
        }
    }
}

fn reg(r: &mut dyn Registrar, category: &str, spec: SettingSpec) -> Option<SettingKey> {
    let key_name = spec.key.clone();
    let handle = r.register_setting(spec).ok()?;
    let _ = r.categorize_setting(&key_name, category);
    Some(handle)
}

/// Registers all EaseGUI settings in Sunrise's `Options > Mods` screen.
pub fn register_settings(r: &mut dyn Registrar) -> Option<SettingKeys> {
    let defaults = RuntimeConfig::default();
    let wp = defaults.widget_profile;

    Some(SettingKeys {
        enabled: reg(
            r,
            CAT_GLOBAL,
            SettingSpec::toggle("enabled", "easegui.setting.enabled", defaults.enabled)
                .tooltip("easegui.main.enable_animations.tooltip"),
        )?,
        background_duration_ms: reg(
            r,
            CAT_GLOBAL,
            SettingSpec::range(
                "background_duration_ms",
                "easegui.setting.background_duration_ms",
                0.0,
                1500.0,
                50.0,
                defaults.background_duration_ms as f64,
            )
            .tooltip("easegui.main.smooth_blur.tooltip"),
        )?,
        background_easing: reg(
            r,
            CAT_GLOBAL,
            SettingSpec::choice(
                "background_easing",
                "easegui.setting.background_easing",
                EasingType::TRANSLATION_KEYS,
                defaults.background_easing.as_index(),
            ),
        )?,
        blur_transparent_screens: reg(
            r,
            CAT_GLOBAL,
            SettingSpec::toggle(
                "blur_transparent_screens",
                "easegui.setting.blur_transparent_screens",
                defaults.blur_transparent_screens,
            )
            .tooltip("easegui.main.smooth_blur.tooltip"),
        )?,
        background_dimming_intensity: reg(
            r,
            CAT_GLOBAL,
            SettingSpec::range(
                "background_dimming_intensity",
                "easegui.setting.background_dimming_intensity",
                0.0,
                1.0,
                0.05,
                defaults.background_dimming_intensity as f64,
            ),
        )?,

        widget_enabled: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::toggle("widget_enabled", "easegui.setting.widget_enabled", wp.enabled)
                .tooltip("easegui.editor.button.enabled.tooltip"),
        )?,
        widget_duration_ms: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_duration_ms",
                "easegui.setting.widget_duration_ms",
                0.0,
                1500.0,
                25.0,
                wp.duration_ms as f64,
            )
            .tooltip("easegui.editor.field.duration.tooltip"),
        )?,
        widget_offset_x: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_offset_x",
                "easegui.setting.widget_offset_x",
                -200.0,
                200.0,
                5.0,
                wp.initial_offset[0] as f64,
            )
            .tooltip("easegui.editor.field.offset_x.tooltip"),
        )?,
        widget_offset_y: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_offset_y",
                "easegui.setting.widget_offset_y",
                -200.0,
                200.0,
                5.0,
                wp.initial_offset[1] as f64,
            )
            .tooltip("easegui.editor.field.offset_y.tooltip"),
        )?,
        widget_scale_x: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_scale_x",
                "easegui.setting.widget_scale_x",
                0.1,
                2.0,
                0.05,
                wp.initial_scale[0] as f64,
            )
            .tooltip("easegui.editor.field.scale_x.tooltip"),
        )?,
        widget_scale_y: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_scale_y",
                "easegui.setting.widget_scale_y",
                0.1,
                2.0,
                0.05,
                wp.initial_scale[1] as f64,
            )
            .tooltip("easegui.editor.field.scale_y.tooltip"),
        )?,
        widget_initial_alpha: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_initial_alpha",
                "easegui.setting.widget_initial_alpha",
                0.0,
                1.0,
                0.05,
                wp.initial_alpha as f64,
            )
            .tooltip("easegui.editor.field.alpha.tooltip"),
        )?,
        widget_cascade_delay_ms: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::range(
                "widget_cascade_delay_ms",
                "easegui.setting.widget_cascade_delay_ms",
                0.0,
                200.0,
                5.0,
                wp.cascade_delay_ms as f64,
            )
            .tooltip("easegui.editor.field.cascade_delay.tooltip"),
        )?,
        widget_cascade_direction: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::choice(
                "widget_cascade_direction",
                "easegui.setting.widget_cascade_direction",
                CascadeDirection::TRANSLATION_KEYS,
                wp.cascade_direction.as_index(),
            )
            .tooltip("easegui.editor.button.cascade_dir.tooltip"),
        )?,
        widget_easing: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::choice(
                "widget_easing",
                "easegui.setting.widget_easing",
                EasingType::TRANSLATION_KEYS,
                wp.easing.as_index(),
            )
            .tooltip("easegui.editor.button.easing.tooltip"),
        )?,
        widget_pivot: reg(
            r,
            CAT_WIDGETS,
            SettingSpec::choice(
                "widget_pivot",
                "easegui.setting.widget_pivot",
                PivotPoint::TRANSLATION_KEYS,
                wp.pivot.as_index(),
            )
            .tooltip("easegui.editor.button.pivot.tooltip"),
        )?,

        animate_basic_screens: reg(
            r,
            CAT_SCREENS,
            SettingSpec::toggle(
                "animate_basic_screens",
                "easegui.screen_group.basic",
                defaults.animate_basic_screens,
            ),
        )?,
        animate_world_screens: reg(
            r,
            CAT_SCREENS,
            SettingSpec::toggle(
                "animate_world_screens",
                "easegui.screen_group.worlds",
                defaults.animate_world_screens,
            ),
        )?,
        animate_editor_screens: reg(
            r,
            CAT_SCREENS,
            SettingSpec::toggle(
                "animate_editor_screens",
                "easegui.screen_group.editors",
                defaults.animate_editor_screens,
            ),
        )?,
        animate_container_screens: reg(
            r,
            CAT_SCREENS,
            SettingSpec::toggle(
                "animate_container_screens",
                "easegui.screen_group.containers",
                defaults.animate_container_screens,
            ),
        )?,
        animate_other_screens: reg(
            r,
            CAT_SCREENS,
            SettingSpec::toggle(
                "animate_other_screens",
                "easegui.screen_group.other",
                defaults.animate_other_screens,
            ),
        )?,
    })
}
