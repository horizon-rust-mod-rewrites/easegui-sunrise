//! Easing curves, pivot points, cascade directions, and animation math ported from EaseGUI.

use std::f32::consts::PI;

/// Virtual baseline dimensions used by EaseGUI so cascade timing stays consistent
/// across GUI scales and monitor resolutions.
pub const BASELINE_WIDTH: f32 = 960.0;
pub const BASELINE_HEIGHT: f32 = 540.0;

/// Easing curves ported from `net.weyne1.easegui.api.animation.EasingType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum EasingType {
    Linear = 0,
    EaseInQuad = 1,
    EaseOutQuad = 2,
    EaseInOutQuad = 3,
    EaseInCubic = 4,
    EaseOutCubic = 5,
    EaseInOutCubic = 6,
    EaseOutQuint = 7,
    EaseOutExpo = 8,
    EaseInBack = 9,
    EaseOutBack = 10,
    EaseOutElastic = 11,
    EaseOutBounce = 12,
}

impl EasingType {
    pub const ALL: [Self; 13] = [
        Self::Linear,
        Self::EaseInQuad,
        Self::EaseOutQuad,
        Self::EaseInOutQuad,
        Self::EaseInCubic,
        Self::EaseOutCubic,
        Self::EaseInOutCubic,
        Self::EaseOutQuint,
        Self::EaseOutExpo,
        Self::EaseInBack,
        Self::EaseOutBack,
        Self::EaseOutElastic,
        Self::EaseOutBounce,
    ];

    pub const TRANSLATION_KEYS: [&'static str; 13] = [
        "easegui.easing.linear",
        "easegui.easing.ease_in_quad",
        "easegui.easing.ease_out_quad",
        "easegui.easing.ease_in_out_quad",
        "easegui.easing.ease_in_cubic",
        "easegui.easing.ease_out_cubic",
        "easegui.easing.ease_in_out_cubic",
        "easegui.easing.ease_out_quint",
        "easegui.easing.ease_out_expo",
        "easegui.easing.ease_in_back",
        "easegui.easing.ease_out_back",
        "easegui.easing.ease_out_elastic",
        "easegui.easing.ease_out_bounce",
    ];

    pub const fn from_index(index: usize) -> Self {
        if index < Self::ALL.len() {
            Self::ALL[index]
        } else {
            Self::EaseOutQuad
        }
    }

    pub const fn as_index(self) -> usize {
        self as usize
    }

    /// Evaluates the easing curve for normalized input `t` in `0.0..=1.0`.
    pub fn ease(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::EaseInQuad => t * t,
            Self::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Self::EaseInCubic => t * t * t,
            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::EaseOutQuint => 1.0 - (1.0 - t).powi(5),
            Self::EaseOutExpo => {
                if t == 1.0 {
                    1.0
                } else {
                    1.0 - 2.0_f32.powf(-10.0 * t)
                }
            }
            Self::EaseInBack => {
                let c1 = 1.70158_f32;
                let c3 = c1 + 1.0;
                c3 * t * t * t - c1 * t * t
            }
            Self::EaseOutBack => {
                let c1 = 1.70158_f32;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            Self::EaseOutElastic => {
                if t == 0.0 {
                    return 0.0;
                }
                if t == 1.0 {
                    return 1.0;
                }
                let c4 = (2.0 * PI) / 3.0;
                2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
            }
            Self::EaseOutBounce => {
                let n1 = 7.5625_f32;
                let d1 = 2.75_f32;
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t2 = t - 1.5 / d1;
                    n1 * t2 * t2 + 0.75
                } else if t < 2.5 / d1 {
                    let t2 = t - 2.25 / d1;
                    n1 * t2 * t2 + 0.9375
                } else {
                    let t2 = t - 2.625 / d1;
                    n1 * t2 * t2 + 0.984375
                }
            }
        }
    }
}

/// Cascade ordering direction ported from `net.weyne1.easegui.api.animation.CascadeDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum CascadeDirection {
    TopToBottom = 0,
    BottomToTop = 1,
    LeftToRight = 2,
    RightToLeft = 3,
}

impl CascadeDirection {
    pub const ALL: [Self; 4] = [
        Self::TopToBottom,
        Self::BottomToTop,
        Self::LeftToRight,
        Self::RightToLeft,
    ];

    pub const TRANSLATION_KEYS: [&'static str; 4] = [
        "easegui.cascade.top_to_bottom",
        "easegui.cascade.bottom_to_top",
        "easegui.cascade.left_to_right",
        "easegui.cascade.right_to_left",
    ];

    pub const fn from_index(index: usize) -> Self {
        if index < Self::ALL.len() {
            Self::ALL[index]
        } else {
            Self::BottomToTop
        }
    }

    pub const fn as_index(self) -> usize {
        self as usize
    }

    /// Computes resolution-independent virtual distance matching `WidgetAnimator.getDistance`.
    pub fn virtual_distance(self, x: f32, y: f32, screen_width: f32, screen_height: f32) -> f32 {
        let w = screen_width.max(1.0);
        let h = screen_height.max(1.0);
        match self {
            Self::TopToBottom => (y.max(0.0) / h) * BASELINE_HEIGHT,
            Self::BottomToTop => ((h - y).max(0.0) / h) * BASELINE_HEIGHT,
            Self::LeftToRight => (x.max(0.0) / w) * BASELINE_WIDTH,
            Self::RightToLeft => ((w - x).max(0.0) / w) * BASELINE_WIDTH,
        }
    }
}

/// Anchor pivot for scale transformations ported from `net.weyne1.easegui.api.animation.PivotPoint`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum PivotPoint {
    TopLeft = 0,
    TopCenter = 1,
    TopRight = 2,
    CenterLeft = 3,
    Center = 4,
    CenterRight = 5,
    BottomLeft = 6,
    BottomCenter = 7,
    BottomRight = 8,
}

impl PivotPoint {
    pub const ALL: [Self; 9] = [
        Self::TopLeft,
        Self::TopCenter,
        Self::TopRight,
        Self::CenterLeft,
        Self::Center,
        Self::CenterRight,
        Self::BottomLeft,
        Self::BottomCenter,
        Self::BottomRight,
    ];

    pub const TRANSLATION_KEYS: [&'static str; 9] = [
        "easegui.pivot.top_left",
        "easegui.pivot.top_center",
        "easegui.pivot.top_right",
        "easegui.pivot.center_left",
        "easegui.pivot.center",
        "easegui.pivot.center_right",
        "easegui.pivot.bottom_left",
        "easegui.pivot.bottom_center",
        "easegui.pivot.bottom_right",
    ];

    pub const fn from_index(index: usize) -> Self {
        if index < Self::ALL.len() {
            Self::ALL[index]
        } else {
            Self::Center
        }
    }

    pub const fn as_index(self) -> usize {
        self as usize
    }

    pub const fn factors(self) -> (f32, f32) {
        match self {
            Self::TopLeft => (0.0, 0.0),
            Self::TopCenter => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::CenterLeft => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::CenterRight => (1.0, 0.5),
            Self::BottomLeft => (0.0, 1.0),
            Self::BottomCenter => (0.5, 1.0),
            Self::BottomRight => (1.0, 1.0),
        }
    }

    pub fn pivot_x(self, x: f32, width: f32) -> f32 {
        x + width * self.factors().0
    }

    pub fn pivot_y(self, y: f32, height: f32) -> f32 {
        y + height * self.factors().1
    }
}

/// Configuration profile for element animations, ported from `AnimationProfile.java`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationProfile {
    pub enabled: bool,
    pub duration_ms: u64,
    pub initial_offset: [f32; 2],
    pub initial_scale: [f32; 2],
    pub initial_alpha: f32,
    pub cascade_delay_ms: u64,
    pub pivot: PivotPoint,
    pub easing: EasingType,
    pub cascade_direction: CascadeDirection,
}

impl AnimationProfile {
    /// Default button/widget profile matching `EaseGUIConfigFactory::createButtonProfile`.
    pub const fn default_button_profile() -> Self {
        Self {
            enabled: true,
            duration_ms: 400,
            initial_offset: [0.0, 15.0],
            initial_scale: [1.0, 1.0],
            initial_alpha: 0.0,
            cascade_delay_ms: 45,
            pivot: PivotPoint::Center,
            easing: EasingType::EaseOutBack,
            cascade_direction: CascadeDirection::BottomToTop,
        }
    }

    /// Computes cascade delay in milliseconds for a widget at `(x, y)` on a screen of
    /// `(screen_width, screen_height)`.
    pub fn cascade_delay_for(&self, x: f32, y: f32, screen_width: f32, screen_height: f32) -> u64 {
        if self.cascade_delay_ms == 0 {
            return 0;
        }
        let distance = self
            .cascade_direction
            .virtual_distance(x, y, screen_width, screen_height);
        let delay_multiplier = self.cascade_delay_ms as f32 / 100.0;
        (distance * delay_multiplier).max(0.0) as u64
    }
}

/// Linear interpolation matching `AnimationMath.lerp`.
pub fn lerp(start: f32, end: f32, progress: f32) -> f32 {
    start + (end - start) * progress
}

/// Offset decay matching `AnimationMath.calculateCurrentOffset`.
pub fn current_offset(base_offset: f32, progress: f32) -> f32 {
    base_offset * (1.0 - progress)
}

/// Calculates eased progress in `0.0..=1.0` matching `AnimationMath.calculateProgress`.
pub fn calculate_progress(elapsed_ms: i64, duration_ms: u64, easing: EasingType) -> f32 {
    if duration_ms == 0 {
        return 1.0;
    }
    if elapsed_ms <= 0 {
        return 0.0;
    }
    if elapsed_ms as u64 >= duration_ms {
        return 1.0;
    }
    let t = elapsed_ms as f32 / duration_ms as f32;
    easing.ease(t)
}

/// Result of evaluating a widget's animation at a point in time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatedWidgetFrame {
    pub rect: [f32; 4],
    pub alpha: f32,
}

/// Computes the animated `[x, y, width, height]` rectangle (scaled around `profile.pivot`
/// and shifted by `profile.initial_offset`) and cubic-eased alpha matching `AnimationSystem.begin`.
pub fn evaluate_widget_frame(
    base_rect: [f32; 4],
    base_alpha: f32,
    profile: &AnimationProfile,
    raw_progress: f32,
) -> AnimatedWidgetFrame {
    let clamped_raw = raw_progress.clamp(0.0, 1.0);
    let spatial_progress = profile.easing.ease(clamped_raw);

    let alpha_progress = EasingType::EaseOutCubic.ease(clamped_raw);
    let lerped_alpha = lerp(profile.initial_alpha, 1.0, alpha_progress);
    let final_alpha = (base_alpha * lerped_alpha).clamp(0.0, 1.0);

    let [bx, by, bw, bh] = base_rect;
    let offset_x = current_offset(profile.initial_offset[0], spatial_progress);
    let offset_y = current_offset(profile.initial_offset[1], spatial_progress);

    // Clamp scale slightly above zero so `ScreenWidgets::set_bounds` never rejects negative sizes
    // when an overshoot easing curve dips below zero on extreme initial scales.
    let scale_x = lerp(profile.initial_scale[0], 1.0, spatial_progress).max(0.01);
    let scale_y = lerp(profile.initial_scale[1], 1.0, spatial_progress).max(0.01);

    let px = profile.pivot.pivot_x(bx, bw);
    let py = profile.pivot.pivot_y(by, bh);

    let new_w = (bw * scale_x).max(0.0);
    let new_h = (bh * scale_y).max(0.0);
    let new_x = px + (bx - px) * scale_x + offset_x;
    let new_y = py + (by - py) * scale_y + offset_y;

    AnimatedWidgetFrame {
        rect: [new_x, new_y, new_w, new_h],
        alpha: final_alpha,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_easings_hit_endpoints() {
        for easing in EasingType::ALL {
            assert!(
                (easing.ease(0.0) - 0.0).abs() < 1e-4,
                "{easing:?} at 0.0 was {}",
                easing.ease(0.0)
            );
            assert!(
                (easing.ease(1.0) - 1.0).abs() < 1e-4,
                "{easing:?} at 1.0 was {}",
                easing.ease(1.0)
            );
        }
    }

    #[test]
    fn calculate_progress_clamps_bounds() {
        assert_eq!(calculate_progress(-10, 400, EasingType::Linear), 0.0);
        assert_eq!(calculate_progress(0, 400, EasingType::Linear), 0.0);
        assert_eq!(calculate_progress(200, 400, EasingType::Linear), 0.5);
        assert_eq!(calculate_progress(400, 400, EasingType::Linear), 1.0);
        assert_eq!(calculate_progress(800, 400, EasingType::Linear), 1.0);
        assert_eq!(calculate_progress(0, 0, EasingType::Linear), 1.0);
    }

    #[test]
    fn evaluate_widget_frame_restores_base_at_end() {
        let profile = AnimationProfile::default_button_profile();
        let base = [100.0, 200.0, 150.0, 20.0];

        let start = evaluate_widget_frame(base, 1.0, &profile, 0.0);
        assert!((start.rect[0] - 100.0).abs() < 1e-4);
        assert!((start.rect[1] - 215.0).abs() < 1e-4);
        assert!((start.alpha - 0.0).abs() < 1e-4);

        let end = evaluate_widget_frame(base, 1.0, &profile, 1.0);
        assert!((end.rect[0] - base[0]).abs() < 1e-4);
        assert!((end.rect[1] - base[1]).abs() < 1e-4);
        assert!((end.rect[2] - base[2]).abs() < 1e-4);
        assert!((end.rect[3] - base[3]).abs() < 1e-4);
        assert!((end.alpha - 1.0).abs() < 1e-4);
    }

    #[test]
    fn pivot_scaling_keeps_center_fixed() {
        let mut profile = AnimationProfile::default_button_profile();
        profile.initial_offset = [0.0, 0.0];
        profile.initial_scale = [0.5, 0.5];
        profile.pivot = PivotPoint::Center;
        profile.easing = EasingType::Linear;

        let base = [100.0, 200.0, 80.0, 40.0];
        let start = evaluate_widget_frame(base, 1.0, &profile, 0.0);
        assert!((start.rect[0] - 120.0).abs() < 1e-4);
        assert!((start.rect[1] - 210.0).abs() < 1e-4);
        assert!((start.rect[2] - 40.0).abs() < 1e-4);
        assert!((start.rect[3] - 20.0).abs() < 1e-4);
    }

    #[test]
    fn cascade_distance_scales_with_virtual_baseline() {
        let d = CascadeDirection::TopToBottom.virtual_distance(0.0, 270.0, 960.0, 540.0);
        assert!((d - 270.0).abs() < 1e-4);
        let d_scaled = CascadeDirection::TopToBottom.virtual_distance(0.0, 135.0, 480.0, 270.0);
        assert!((d_scaled - 270.0).abs() < 1e-4);
    }
}
