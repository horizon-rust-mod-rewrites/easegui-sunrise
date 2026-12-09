//! Maps Sunrise `ScreenView::id` values to EaseGUI screen groups.

/// Screen groups ported from `net.weyne1.easegui.api.EaseGUIScreenGroup`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScreenGroup {
    Basic,
    Editors,
    Worlds,
    Containers,
    Other,
}

/// Classifies a Sunrise `ScreenView::id` into an EaseGUI [`ScreenGroup`].
pub fn classify_screen(screen_id: &str) -> ScreenGroup {
    match screen_id {
        // Basic / general screens
        "title"
        | "paused"
        | "pause"
        | "options"
        | "video_settings"
        | "sound_options"
        | "controls"
        | "key_binds"
        | "mouse_settings"
        | "chat_options"
        | "accessibility_options"
        | "language_select"
        | "font_options"
        | "resource_packs"
        | "skin_customization"
        | "online_options"
        | "credits_and_attribution"
        | "hdr_calibration"
        | "stats"
        | "advancements"
        | "death"
        | "warning"
        | "confirm_link"
        | "social_interactions"
        | "win" => ScreenGroup::Basic,

        // Editors
        "sign_edit"
        | "book_edit"
        | "book_sign"
        | "book_view"
        | "command_block"
        | "command_block_edit"
        | "structure_block"
        | "structure_block_edit"
        | "jigsaw_block"
        | "jigsaw_block_edit" => ScreenGroup::Editors,

        // Worlds & multiplayer
        "world_select"
        | "world_create"
        | "world_create_flat"
        | "world_edit"
        | "world_options"
        | "multiplayer"
        | "add_server"
        | "edit_server"
        | "direct_connect"
        | "connecting"
        | "disconnected"
        | "server_reconfig"
        | "realms"
        | "realms_main"
        | "experiments"
        | "game_rules" => ScreenGroup::Worlds,

        // Containers & inventories
        "inventory" | "creative" => ScreenGroup::Containers,

        // Everything else (including `"mod"` screens)
        _ => ScreenGroup::Other,
    }
}

/// Whether transparent background dimming and blur effects are allowed on `screen_id`.
pub fn is_background_effect_allowed(screen_id: &str) -> bool {
    !matches!(screen_id, "" | "playing" | "title" | "win" | "connecting")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_core_sunrise_screens() {
        assert_eq!(classify_screen("title"), ScreenGroup::Basic);
        assert_eq!(classify_screen("paused"), ScreenGroup::Basic);
        assert_eq!(classify_screen("video_settings"), ScreenGroup::Basic);
        assert_eq!(classify_screen("world_select"), ScreenGroup::Worlds);
        assert_eq!(classify_screen("multiplayer"), ScreenGroup::Worlds);
        assert_eq!(classify_screen("sign_edit"), ScreenGroup::Editors);
        assert_eq!(classify_screen("inventory"), ScreenGroup::Containers);
        assert_eq!(classify_screen("creative"), ScreenGroup::Containers);
        assert_eq!(classify_screen("mod"), ScreenGroup::Other);
    }

    #[test]
    fn background_effect_filter_skips_non_transparent_screens() {
        assert!(!is_background_effect_allowed("playing"));
        assert!(!is_background_effect_allowed("title"));
        assert!(is_background_effect_allowed("paused"));
        assert!(is_background_effect_allowed("inventory"));
        assert!(is_background_effect_allowed("options"));
    }
}
