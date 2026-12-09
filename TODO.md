# EaseGUI for Sunrise — TODO & Feature Parity Roadmap

This checklist tracks features from upstream [Weyne1/EaseGUI](https://github.com/Weyne1/EaseGUI) (`LGPL-3.0-or-later`) that are not yet implemented in the Sunrise port (pinned to build `814d486a73389a36d02a4e5b1e04e43edd13a439`, game `26.3`), along with upstream [`sunrise-org/sunrise`](https://github.com/sunrise-org/sunrise) tracking links, testing, and release tasks.

## 1. Blocked by Sunrise `814d486` Public `mod_api` Gaps

These features rely on low-level vanilla rendering hooks not yet exposed in Sunrise's pinned `mod_api`. They are also noted as `TODO` comments in `src/lib.rs`.

- [ ] **Container panel, slot, item, text, and PiP animations**
  - *Upstream reference*: `ContainerAnimator`, `AbstractContainerScreenMixin`, `AbstractRecipeBookScreenMixin`, `RecipeBookComponentMixin`, `GuiItemRenderStateMixin`, `GuiTextRenderStateMixin`, `PictureInPictureRendererMixin`, `PipRenderStateMixin`.
  - *What's needed*: A Sunrise hook or `DrawContext` pose-stack transform (translation, pivot scale, and alpha multiplier) wrapping vanilla container backgrounds, recipe book panels, item slots, GUI text, and Picture-in-Picture entity renderers (such as the player model in the inventory screen).
  - *Sunrise tracking*: Partial / mod-drawn groundwork in [sunrise#7787](https://github.com/sunrise-org/sunrise/issues/7787) (scoped `DrawContext` transforms for mod screens), [sunrise#5532](https://github.com/sunrise-org/sunrise/issues/5532) (animated vanilla entity models in mod screens), [sunrise#6696](https://github.com/sunrise-org/sunrise/pull/6696) (unified `GuiFrame` geometry), and [sunrise#1020](https://github.com/sunrise-org/sunrise/issues/1020) (NeoForge event coverage). No upstream issue or PR wraps vanilla container/item/text/PiP rendering yet.
- [ ] **Title screen logo letter-by-letter animation & splash text animation**
  - *Upstream reference*: `LogoAnimator`, `SplashAnimator`, `LogoRendererMixin`, `SplashRendererMixin`, `TitleScreenMixin`.
  - *What's needed*: Sunrise draw/transform hooks (and optional hide toggles) for the title screen logo and splash text renderer.
  - *Sunrise tracking*: No upstream issue, PR, or branch found yet.
- [ ] **Selection list per-entry cascade animations**
  - *Upstream reference*: `ListItemAnimator`, `AbstractSelectionListMixin`.
  - *What's needed*: Sunrise API exposure for individual rows inside vanilla `AbstractSelectionList` screens (world list, server list, resource packs, language select, keybinds, stats, etc.), which are not currently exposed as `ScreenChild` widgets.
  - *Sunrise tracking*: [sunrise#6898](https://github.com/sunrise-org/sunrise/pull/6898) (merged) added unified `ScreenWidgets` overrides and [sunrise#7248](https://github.com/sunrise-org/sunrise/pull/7248) (merged) added `SelectionList` for mod-built screens, but no upstream issue or PR exposes vanilla list rows as animatable children yet.
- [ ] **Advancements screen window & tab animations**
  - *Upstream reference*: `AdvancementsAnimator`, `AdvancementsScreenMixin`.
  - *What's needed*: Sunrise hooks exposing the advancements window frame, tabs, and tree rendering for pose-stack/alpha animation.
  - *Sunrise tracking*: No upstream mod-API issue, PR, or branch found yet.
- [ ] **Unified screen backgrounds & fractional per-frame background blur radius easing**
  - *Upstream reference*: `BackgroundAnimator`, `OptionsMixin`, `GameRendererMixin`.
  - *What's needed*: Fire `screen_transparent_background` on all screens (including command/structure/jigsaw editors, options, LAN, friends, and server pack screens) and pass `screen_id` into `Hooks::menu_background`.
  - *Sunrise tracking*: Tracked in [sunrise#5657](https://github.com/sunrise-org/sunrise/issues/5657) (open). Note: `Hooks::menu_background(radius: &mut Option<f32>)` already exists in Sunrise without `screen_id`, so per-frame fractional blur radius easing can be wired up using EaseGUI's tracked screen state for screens that invoke `menu_background`.
- [ ] **HUD coordination & `BookSignScreen` edge cases**
  - *Upstream reference*: `GuiMixin`, `BookSignScreenMixin`.
  - *What's needed*: Re-evaluate if Sunrise exposes dedicated HUD transition or book-signing screen hooks.

## 2. Parity & UX Enhancements (Buildable on Current or Future Sunrise API)

- [ ] **Wire `Hooks::menu_background` for fractional per-frame blur radius easing**
  - Use EaseGUI's tracked screen transition state with `Hooks::menu_background(radius: &mut Option<f32>)` to ease blur radius from `0.0` to `menu_blur_radius()` over `background_duration_ms`, then adopt `screen_id` once [sunrise#5657](https://github.com/sunrise-org/sunrise/issues/5657) lands.
- [ ] **Per-screen and per-group custom `AnimationProfile` overrides**
  - *Upstream reference*: `ScreenSpecificConfigScreen`, `EaseGUIConfig.screenProfiles`.
  - Currently `src/config.rs` provides one shared widget `AnimationProfile` plus per-group enable/disable toggles (`Basic`, `Worlds`, `Editors`, `Containers`, `Other`). Add independent profiles per screen group or specific `ScreenView::id`.
- [ ] **Separate `WidgetCategory` profiles**
  - *Upstream reference*: `WidgetCategory` (`BUTTON_LIKE`, `TEXT_FIELD`, `CONTAINER`, `LIST_ITEM`, `LOGO`, `SPLASH`, `ADVANCEMENTS_WINDOW`, `ADVANCEMENTS_TAB`).
  - Split button-like widgets from text fields/edit boxes where distinguishable via `ScreenChild`, and wire the remaining categories once Sunrise exposes the corresponding hooks.
- [ ] **Interactive live-preview configuration screen**
  - *Upstream reference*: `MainConfigScreen`, `ProfileEditorScreen`, `PreviewContentRenderer`, `AbstractElementPreview`, `AbstractContainerPreview`.
  - Supplement `Options > Mods` with a custom Sunrise screen using the widgets from [sunrise#7248](https://github.com/sunrise-org/sunrise/pull/7248) (note [sunrise#7790](https://github.com/sunrise-org/sunrise/issues/7790) tracks adding tick/teardown callbacks to `ScreenWidget`).
- [ ] **Debug logging toggle**
  - *Upstream reference*: `EaseGUIDebug`.
  - Add an optional setting to log opened `ScreenView::id` values, captured widget counts, and animation timings to aid in classifying new vanilla or third-party mod screens.
- [ ] **Third-party mod compatibility**
  - *Upstream reference*: `EmiCompatMixin`, `WatutCompatMixin`.
  - Add compatibility handling for Sunrise-native recipe viewers or UI overlay mods as they become available.

## 3. In-Game Verification & Release Preparation

- [ ] **In-game testing with prepared Minecraft resources**
  - Run `cargo sunrise-mod run --resources <path-to-prepared-resources>` and verify:
    - Widget entrance animations (offset, pivot scale, alpha fade, cascade direction) across `Basic`, `Worlds`, `Editors`, and `Containers` screens.
    - No 1-frame flash on `screen_init_post` and exact rest-bounds restoration on animation completion.
    - `window_resize` grace handling (no unwanted animation replay on window resize).
    - Transparent background dimming fade and menu blur toggle.
    - Live updates when changing any of the 21 settings in **Options > Mods**.
- [ ] **Add `icon.png` beside `sunrise-mod.toml`**
  - Required before publishing to the Sunrise mod registry (flagged by `cargo sunrise-mod check`).
- [ ] **Add `page.toml` beside `sunrise-mod.toml`**
  - Required before publishing to the Sunrise mod registry (flagged by `cargo sunrise-mod check`).
