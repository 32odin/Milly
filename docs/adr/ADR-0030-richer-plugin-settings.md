# ADR-0030: Richer declarative plugin settings

**Status:** Accepted
**Date:** 2026-12-14

## Context

ADR-0029 added persistent plugin settings, but a `SettingSpec` had only a key,
title and default value. Text, number and switch controls are not enough for
real packs: settings need explanations, grouping, ordering, a choice control,
range validation and conditional visibility. Lua packs also need an ergonomic
way to declare those fields while old `milly.setting(key, title, default)` calls
keep working.

Extending the public `SettingSpec` struct is an additive Rust API change, but it
is still a contract change: existing Rust struct literals must be updated. Per
the API rule it needs an ADR and an `API_VERSION` bump.

## Decision

- `API_VERSION` becomes **2**. `Manifest::check` accepts older manifests
  (`api_version <= expected`, so 0, 1 and 2 load) and still rejects a manifest
  from a newer API. Lua packs and TOML manifests stay declarative.
- `SettingSpec` gains optional metadata with defaults:
  - `description: Option<String>`
  - `group: Option<String>`
  - `order: Option<i32>`
  - `choices: Vec<SettingChoice>` (non-empty for a select)
  - `show_if: Option<SettingCondition>`
  - `min: Option<f64>`, `max: Option<f64>` (number bounds)
- `SettingChoice { value, label }` is a text value with a display label.
  `Select` is represented by non-empty `choices`; values remain typed as
  `SettingValue::Text`, so no new `SettingValue` variant is needed. The UI
  renders it with the existing dropdown control and labels.
- `SettingCondition { key, equals }` is the `show_if` shape: a field is visible
  only when the setting `key` currently equals the typed `equals` value. Hidden
  fields keep their stored value and are skipped in the detail page and the
  all-settings list.
- `SettingSpec::validate(&self, value)` validates the declared type, choice
  membership and inclusive number range. `SettingsRegistry` runs validation on
  both plugin and UI writes, rejects an invalid write, and records a field
  error in `PluginSetting.error` until the next valid write. Invalid saved
  values fall back to the spec default on activation.
- Lua `milly.setting` accepts an optional fourth options table:
  ```lua
  milly.setting("demo.theme", "Theme", "light", {
    description = "Color scheme",
    group = "Appearance",
    order = 10,
    choices = {
      { value = "light", label = "Light" },
      { value = "dark", label = "Dark" },
    },
    show_if = { key = "demo.enabled", equals = true },
    min = 1,
    max = 10,
  })
  ```
  Choices may also be plain strings (label equals value). The 3-argument form
  stays valid with defaults for every new field.
- Settings → Plugins renders settings grouped by `group` in `order`, shows the
  setting description and validation error under the field, and lets the flat
  **All plugin settings** search match title, key, group, plugin name/description,
  setting description and choice labels. Groups are shown as a row tag in the
  flat list and as block headings on the detail page.

## Consequences

- Packs can declare described, grouped, ordered enum settings with range
  validation and conditional visibility in the existing design system.
- Old manifests (`api_version = 0/1`), old scripts with three-argument
  `milly.setting`, and Rust plugins updated for `SettingSpec` defaults keep
  working.
- Validation errors are host-side strings; the UI shows the message under the
  field without adding a new panel or color.
- Rust plugins compiled against the old `SettingSpec` shape must be rebuilt for
  API v2, as with any ABI change.

## Related

- [ADR-0027](ADR-0027-api-v1-typed-ids.md) - API v1 typed ids.
- [ADR-0029](ADR-0029-plugin-settings.md) - persistent plugin settings.
- [LUA-PLUGINS.md](../LUA-PLUGINS.md) - `milly.setting` usage.
