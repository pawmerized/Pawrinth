//! Pawrinth settings, kept in one JSON column of the existing `settings`
//! row so upstream's per-setting query text stays untouched.

use crate::State;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const UI_SCALE_MIN: f32 = 0.8;
pub const UI_SCALE_MAX: f32 = 1.5;
const GIB: u64 = 1024 * 1024 * 1024;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct PlusSettings {
    pub appearance: AppearanceSettings,
    pub interface: InterfaceSettings,
    pub rollback: RollbackSettings,
    pub diagnostics: DiagnosticsSettings,
    pub onboarding: OnboardingSettings,
    pub discovery: DiscoverySettings,
    pub privacy: PrivacySettings,
    pub skins: SkinSettings,
    pub discord: DiscordSettings,
    pub curseforge: CurseForgeSettings,
    pub automatic_memory: AutomaticMemorySettings,
    pub world_backups: WorldBackupSettings,
    pub horizon: HorizonSettings,
    pub mod_library: super::mod_library::ModLibrarySettings,
    /// Fields from a newer build are preserved rather than dropped.
    #[serde(flatten)]
    pub unknown: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AppearanceSettings {
    pub active_theme_id: Option<String>,
    /// Theme documents are validated by the theme engine before they apply.
    pub themes: Vec<serde_json::Value>,
    /// Validated by the frontend, which is the only thing that renders it.
    pub background: Option<serde_json::Value>,
    /// Kept as text so a logo from a newer build doesn't reset every setting;
    /// the frontend shows the paw for names it doesn't know.
    pub logo: Option<String>,
    /// A picture chosen as the logo, with its size. Validated by the frontend.
    pub custom_logo: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct InterfaceSettings {
    pub ui_scale: f32,
    pub reduce_motion: bool,
    pub density: Density,
    pub remember_last_page: bool,
    /// Shows the page layouts from before Modrinth's December 2026 redesign.
    pub classic_layout: bool,
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            reduce_motion: false,
            density: Density::Comfortable,
            remember_last_page: false,
            classic_layout: false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Comfortable,
    Compact,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct RollbackSettings {
    pub enabled: bool,
    pub max_operations_per_instance: u32,
    pub max_storage_bytes: u64,
    /// `0` keeps operations until the user removes them.
    pub retention_days: u32,
    pub auto_cleanup: bool,
}

impl Default for RollbackSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            max_operations_per_instance: 20,
            max_storage_bytes: 5 * GIB,
            retention_days: 0,
            auto_cleanup: false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DiagnosticsSettings {
    /// Upstream posts console output to mclo.gs automatically; here it's opt-in.
    pub send_logs_to_mclogs: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct OnboardingSettings {
    pub wizard_completed: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DiscoverySettings {
    pub remember_search_history: bool,
    pub search_history: Vec<String>,
    pub recently_viewed: Vec<serde_json::Value>,
}

/// What this PC shows. None of this changes an account, a real username, or anything
/// the game or a server sees.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PrivacySettings {
    pub streamer_mode: bool,
    pub blur_usernames: bool,
    pub display_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SkinSettings {
    /// Validated by the frontend, which is the only thing that reads them.
    pub favorites: Vec<serde_json::Value>,
}

/// What Discord shows while Pawrinth runs. Whether it shows anything at all is upstream's
/// `discord_rpc` setting.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct DiscordSettings {
    pub use_custom: bool,
    pub application_id: Option<String>,
    pub show_instance: bool,
    pub show_version: bool,
    pub show_elapsed: bool,
    pub show_loader_badge: bool,
    pub idle_text: Option<String>,
    pub idle_state_text: Option<String>,
    pub playing_text: Option<String>,
    pub playing_state_text: Option<String>,
    pub logo_image: Option<String>,
    pub logo_text: Option<String>,
    pub button_label: Option<String>,
    pub button_url: Option<String>,
    pub second_button_label: Option<String>,
    pub second_button_url: Option<String>,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        Self {
            use_custom: false,
            application_id: None,
            show_instance: true,
            show_version: true,
            show_elapsed: true,
            show_loader_badge: false,
            idle_text: None,
            idle_state_text: None,
            playing_text: None,
            playing_state_text: None,
            logo_image: None,
            logo_text: None,
            button_label: None,
            button_url: None,
            second_button_label: None,
            second_button_url: None,
        }
    }
}

/// How Pawrinth reaches CurseForge.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CurseForgeSettings {
    /// Sends CurseForge requests through curse.tools, a community proxy that needs no
    /// key, instead of the official API with the user's own key. Off unless chosen.
    pub use_community_proxy: bool,
}

/// Memory that a modpack recommended, by instance id.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AutomaticMemorySettings {
    pub instances: BTreeMap<String, InstanceMemoryPlan>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemorySource {
    Technic,
    FtbApp,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct InstanceMemoryPlan {
    pub recommended_mb: Option<u32>,
    pub source: Option<MemorySource>,
    /// Whether Pawrinth chose the instance's memory from the recommendation. It turns
    /// off as soon as someone sets the memory themselves.
    pub automatic: bool,
    /// What Pawrinth last set, so a change made elsewhere can be told apart.
    pub applied_mb: Option<u32>,
}

/// Automatic world backups, by instance id.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct WorldBackupSettings {
    pub instances: BTreeMap<String, WorldBackupSchedule>,
    /// A folder someone chose for backups instead of Pawrinth's data folder. Only
    /// `world_backups::move_to` changes it, because the backups move with it.
    pub folder: Option<std::path::PathBuf>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct WorldBackupSchedule {
    pub enabled: bool,
    pub interval_hours: u32,
    /// Automatic backups kept for each world. Older ones are removed.
    pub keep: u32,
}

impl Default for WorldBackupSchedule {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_hours: 24,
            keep: 10,
        }
    }
}

impl WorldBackupSchedule {
    pub const MIN_INTERVAL_HOURS: u32 = 1;
    pub const MAX_INTERVAL_HOURS: u32 = 24 * 30;
    pub const MIN_KEEP: u32 = 1;
    pub const MAX_KEEP: u32 = 100;

    pub fn normalized(&self) -> Self {
        Self {
            enabled: self.enabled,
            interval_hours: self
                .interval_hours
                .clamp(Self::MIN_INTERVAL_HOURS, Self::MAX_INTERVAL_HOURS),
            keep: self.keep.clamp(Self::MIN_KEEP, Self::MAX_KEEP),
        }
    }
}

/// Instances that play with Horizon, by instance id.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HorizonSettings {
    pub instances: BTreeMap<String, bool>,
}

impl HorizonSettings {
    pub fn is_enabled(&self, instance_id: &str) -> bool {
        self.instances.get(instance_id).copied().unwrap_or(false)
    }

    pub fn enabled_instances(&self) -> impl Iterator<Item = &str> {
        self.instances
            .iter()
            .filter(|(_, enabled)| **enabled)
            .map(|(id, _)| id.as_str())
    }
}

impl Default for PlusSettings {
    fn default() -> Self {
        Self {
            appearance: AppearanceSettings::default(),
            interface: InterfaceSettings::default(),
            rollback: RollbackSettings::default(),
            diagnostics: DiagnosticsSettings::default(),
            onboarding: OnboardingSettings::default(),
            discovery: DiscoverySettings::default(),
            privacy: PrivacySettings::default(),
            skins: SkinSettings::default(),
            discord: DiscordSettings::default(),
            curseforge: CurseForgeSettings::default(),
            automatic_memory: AutomaticMemorySettings::default(),
            world_backups: WorldBackupSettings::default(),
            horizon: HorizonSettings::default(),
            mod_library: super::mod_library::ModLibrarySettings::default(),
            unknown: serde_json::Map::new(),
        }
    }
}

impl PlusSettings {
    fn normalized(mut self) -> Self {
        let scale = self.interface.ui_scale;
        self.interface.ui_scale = if scale.is_finite() {
            scale.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
        } else {
            1.0
        };
        self.rollback.max_operations_per_instance =
            self.rollback.max_operations_per_instance.max(1);
        for schedule in self.world_backups.instances.values_mut() {
            *schedule = schedule.normalized();
        }
        self
    }

    pub(crate) async fn read(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<Self> {
        let raw = sqlx::query_scalar!("SELECT plus FROM settings")
            .fetch_one(exec)
            .await?;
        Ok(serde_json::from_str::<Self>(&raw)
            .unwrap_or_default()
            .normalized())
    }

    /// Applies an RFC 7396 merge patch in one statement, so concurrent patches
    /// to different sections can't overwrite each other.
    pub(crate) async fn merge_patch(
        patch: &serde_json::Value,
        pool: &sqlx::SqlitePool,
    ) -> crate::Result<Self> {
        let patch = serde_json::to_string(patch)?;
        sqlx::query!("UPDATE settings SET plus = json_patch(plus, $1)", patch)
            .execute(pool)
            .await?;
        Self::read(pool).await
    }
}

fn with_current_background_path(
    mut settings: PlusSettings,
    state: &State,
) -> PlusSettings {
    if let Some(background) = settings.appearance.background.as_mut()
        && let Some(stored) =
            background.get("path").and_then(serde_json::Value::as_str)
        && let Some(current) = super::backgrounds::current_path(
            stored,
            &state.directories.caches_dir(),
        )
    {
        background["path"] = current.to_string_lossy().into();
    }
    settings
}

pub async fn get() -> crate::Result<PlusSettings> {
    let state = State::get().await?;
    let settings = PlusSettings::read(&state.pool).await?;
    Ok(with_current_background_path(settings, &state))
}

pub async fn patch(patch: serde_json::Value) -> crate::Result<PlusSettings> {
    let state = State::get().await?;
    let settings = PlusSettings::merge_patch(&patch, &state.pool).await?;
    if patch.get("discord").is_some() || patch.get("privacy").is_some() {
        super::discord::refresh_in_background();
    }
    Ok(with_current_background_path(settings, &state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plus::testing::TestDb;
    use serde_json::json;

    #[test]
    fn empty_object_gives_defaults() {
        let settings: PlusSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings, PlusSettings::default());
    }

    #[test]
    fn curseforge_uses_the_official_api_until_someone_chooses_otherwise() {
        assert!(!PlusSettings::default().curseforge.use_community_proxy);
        let older: PlusSettings =
            serde_json::from_str(r#"{ "discord": {} }"#).unwrap();
        assert!(!older.curseforge.use_community_proxy);
    }

    #[test]
    fn backup_schedules_stay_in_range() {
        let mut settings = PlusSettings::default();
        settings.world_backups.instances.insert(
            "local:a".to_string(),
            WorldBackupSchedule {
                enabled: true,
                interval_hours: 0,
                keep: 10_000,
            },
        );
        let schedule =
            &settings.normalized().world_backups.instances["local:a"];
        assert_eq!(schedule.interval_hours, 1);
        assert_eq!(schedule.keep, WorldBackupSchedule::MAX_KEEP);
    }

    #[tokio::test]
    async fn one_instance_can_be_patched_without_touching_another() {
        let db = TestDb::new().await;
        PlusSettings::merge_patch(
            &json!({ "world_backups": { "instances": {
                "local:a": { "enabled": true },
                "local:b": { "enabled": true, "keep": 3 }
            } } }),
            &db.pool,
        )
        .await
        .unwrap();
        let settings = PlusSettings::merge_patch(
            &json!({ "world_backups": { "instances": { "local:a": null } } }),
            &db.pool,
        )
        .await
        .unwrap();
        assert!(!settings.world_backups.instances.contains_key("local:a"));
        assert_eq!(settings.world_backups.instances["local:b"].keep, 3);
        assert_eq!(
            settings.world_backups.instances["local:b"].interval_hours,
            24
        );
    }

    #[tokio::test]
    async fn horizon_is_turned_on_and_off_per_instance() {
        let db = TestDb::new().await;
        assert!(!PlusSettings::default().horizon.is_enabled("local:a"));
        PlusSettings::merge_patch(
            &json!({ "horizon": { "instances": { "local:a": true, "local:b": true } } }),
            &db.pool,
        )
        .await
        .unwrap();
        let settings = PlusSettings::merge_patch(
            &json!({ "horizon": { "instances": { "local:a": null } } }),
            &db.pool,
        )
        .await
        .unwrap();
        assert!(!settings.horizon.is_enabled("local:a"));
        assert!(settings.horizon.is_enabled("local:b"));
        assert_eq!(
            settings.horizon.enabled_instances().collect::<Vec<_>>(),
            ["local:b"]
        );
    }

    #[test]
    fn a_logo_this_build_does_not_know_keeps_the_other_settings() {
        let settings: PlusSettings = serde_json::from_str(
            r#"{ "appearance": { "logo": "from-a-newer-build" }, "interface": { "ui_scale": 1.25 } }"#,
        )
        .unwrap();
        assert_eq!(
            settings.appearance.logo.as_deref(),
            Some("from-a-newer-build")
        );
        assert_eq!(settings.interface.ui_scale, 1.25);
        assert_eq!(PlusSettings::default().appearance.logo, None);
    }

    #[test]
    fn out_of_range_scale_is_clamped() {
        let mut settings = PlusSettings::default();
        settings.interface.ui_scale = 9.0;
        assert_eq!(settings.normalized().interface.ui_scale, UI_SCALE_MAX);
    }

    #[tokio::test]
    async fn patches_persist_and_merge() {
        let db = TestDb::new().await;

        let first = PlusSettings::merge_patch(
            &json!({ "interface": { "reduce_motion": true } }),
            &db.pool,
        )
        .await
        .unwrap();
        assert!(first.interface.reduce_motion);

        let second = PlusSettings::merge_patch(
            &json!({ "rollback": { "retention_days": 30 } }),
            &db.pool,
        )
        .await
        .unwrap();
        assert!(second.interface.reduce_motion);
        assert_eq!(second.rollback.retention_days, 30);

        let reread = PlusSettings::read(&db.pool).await.unwrap();
        assert_eq!(reread, second);
    }

    #[tokio::test]
    async fn unknown_fields_survive_a_round_trip() {
        let db = TestDb::new().await;
        let settings = PlusSettings::merge_patch(
            &json!({ "from_a_newer_build": { "kept": true } }),
            &db.pool,
        )
        .await
        .unwrap();
        assert_eq!(
            settings.unknown.get("from_a_newer_build"),
            Some(&json!({ "kept": true }))
        );
    }
}
