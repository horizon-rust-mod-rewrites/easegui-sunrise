# EaseGUI for Sunrise

Port of [EaseGUI](https://modrinth.com/mod/easegui) by Weyne1 (`LGPL-3.0-or-later`, [source](https://github.com/Weyne1/EaseGUI)) to [Sunrise](https://playsunrise.net/), started with [Hopper](https://usehopper.dev). Not affiliated with EaseGUI.

## License

`LGPL-3.0-or-later`, matching the original EaseGUI project. See [`LICENSE`](LICENSE).

## Sunrise build

Pinned to Sunrise build `814d486a73389a36d02a4e5b1e04e43edd13a439` (Dec 2, game `26.3`) in `sunrise-mod.toml`.

## What is ported

- **Easing & animation math (`src/easing.rs`)**: All 13 `EasingType` curves (`Linear`, `EaseInQuad`, `EaseOutQuad`, `EaseInOutQuad`, `EaseInCubic`, `EaseOutCubic`, `EaseInOutCubic`, `EaseOutQuint`, `EaseOutExpo`, `EaseInBack`, `EaseOutBack`, `EaseOutElastic`, `EaseOutBounce`), `PivotPoint` (9 anchors), `CascadeDirection` (4 directions with `960x540` virtual-baseline scaling), and `AnimationProfile` evaluation (spatial easing + `EaseOutCubic` alpha fade).
- **Widget animations (`src/state.rs`, `src/lib.rs`)**: Captures initialized screen widgets on `screen_init_post`, applies starting pose immediately to avoid a one-frame flash, advances offset/pivot-scale/opacity per frame in `render_frame_pre` via `ClientHost::screen_widgets()`, restores exact rest bounds when finished, and handles `window_resize` grace frames without replaying animations.
- **Transparent background fade & blur (`src/lib.rs`)**: Uses `screen_transparent_background` to smoothly animate background dimming intensity (`0.0..=1.0`, default `0.20`) over the configured duration/easing and optionally requests vanilla menu blur via `ClientHost::apply_screen_blur()`.
- **Screen group classification (`src/screens.rs`)**: Maps Sunrise `ScreenView::id` values into EaseGUI's `Basic`, `Worlds`, `Editors`, `Containers`, and `Other` groups.
- **Native Sunrise configuration (`src/config.rs`)**: Registers all global, widget-profile, and screen-group settings in **Options > Mods** via `Registrar::register_setting`, `categorize_setting`, and live `setting_changed` updates, with English (`en_us.json`) and Russian (`ru_ru.json`) translations.

## Not yet ported (Sunrise `814d486` API gaps)

The following EaseGUI features depend on low-level rendering hooks not yet exposed in Sunrise's pinned public `mod_api` (`814d486`), and are left documented as `TODO`s in `src/lib.rs`:

- **Container panel, slot, item, text, and PiP pose-stack animations** (`AbstractContainerScreen`, `GuiItemRenderState`, `GuiTextRenderState`, `PictureInPictureRenderer`): `DrawContext` does not wrap the game's own container panel or item rendering in a mod-controlled pose stack.
- **Title screen logo and splash text animations** (`LogoRenderer`, `SplashRenderer`): Sunrise does not expose logo/splash draw hooks or hide toggles.
- **Selection list entry & Advancements window/tab animations** (`AbstractSelectionList$Entry`, `AdvancementsScreen`, `AdvancementTab`): Individual list rows and advancement tabs are not exposed as `ScreenChild` widgets.
- **Fractional per-frame blur radius easing** (`Options#getMenuBackgroundBlurriness`): `ClientHost::apply_screen_blur()` applies the player's configured `menu_blur_radius()` without a per-frame radius override.

## Building and testing

```sh
cargo sunrise-mod check
cargo sunrise-mod build
cargo test
```

To test in game (requires your own prepared Minecraft resources):

```sh
cargo sunrise-mod run --resources <path-to-prepared-resources>
```
