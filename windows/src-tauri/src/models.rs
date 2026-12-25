use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|d| d.as_millis() as i64)
    .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaDetail {
  pub plan_label: String,
  pub plan_value: String,
  pub plan_subtext: Option<String>,
  pub plan_used_percent: Option<i32>,
  pub extra_label: Option<String>,
  pub extra_value: Option<String>,
  pub extra_subtext: Option<String>,
  pub extra_used_percent: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseAccountRecord {
  pub id: String,
  pub alias: String,
  pub email: Option<String>,
  pub display_name: Option<String>,
  #[serde(default)]
  pub note: String,
  #[serde(default = "now_ms")]
  pub created_at_ms: i64,
  #[serde(default)]
  pub auto_alias: bool,
  pub proxy_url: Option<String>,
  pub timezone: Option<String>,
  pub avatar_url: Option<String>,
  pub quota_text: Option<String>,
  pub quota_percent: Option<i32>,
  pub quota_detail: Option<QuotaDetail>,
  #[serde(default = "default_unknown")]
  pub auth_state: String,
  pub cookie_expires_at_ms: Option<i64>,
  #[serde(default)]
  pub cookie_session_only: bool,
  pub last_synced_at_ms: Option<i64>,
  #[serde(default)]
  pub pinned: bool,
  #[serde(default)]
  pub tags: Vec<String>,
  #[serde(default)]
  pub email_locked: bool,
}

fn default_unknown() -> String {
  "unknown".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberKey {
  pub kind: String,
  pub id: String,
}

impl MemberKey {
  pub fn key_id(&self) -> String {
    format!("{}:{}", self.kind, self.id)
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupSharedSkill {
  pub id: String,
  pub name: String,
  #[serde(default)]
  pub description: String,
  #[serde(default)]
  pub content: String,
  #[serde(default = "default_true")]
  pub enabled: bool,
  pub global_skill_id: Option<String>,
}

fn default_true() -> bool {
  true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMemberRole {
  pub member: MemberKey,
  pub role: String,
}

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
  T: Default + Deserialize<'de>,
  D: serde::Deserializer<'de>,
{
  let opt = Option::deserialize(deserializer)?;
  Ok(opt.unwrap_or_default())
}

fn deserialize_thread_bindings<'de, D>(deserializer: D) -> Result<HashMap<String, String>, D::Error>
where
  D: serde::Deserializer<'de>,
{
  let val = Option::<serde_json::Value>::deserialize(deserializer)?;
  let mut map = HashMap::new();
  match val {
    Some(serde_json::Value::Object(obj)) => {
      for (k, v) in obj {
        if let Some(url) = v.as_str() {
          map.insert(k, url.to_string());
        } else if let Some(url) = v.get("threadUrl").and_then(|u| u.as_str()) {
          map.insert(k, url.to_string());
        }
      }
    }
    Some(serde_json::Value::Array(arr)) => {
      for item in arr {
        let Some(url) = item.get("threadUrl").and_then(|v| v.as_str()) else {
          continue;
        };
        if let Some(member) = item.get("member") {
          let kind = member.get("kind").and_then(|v| v.as_str()).unwrap_or("muse");
          if let Some(id) = member.get("id").and_then(|v| v.as_str()) {
            map.insert(format!("{kind}:{id}"), url.to_string());
          }
        }
      }
    }
    _ => {}
  }
  Ok(map)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupChatAttachment {
  #[serde(default)]
  pub id: String,
  #[serde(default)]
  pub name: String,
  #[serde(default)]
  pub mime_type: String,
  #[serde(default)]
  pub data_url: String,
  #[serde(default)]
  pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupQuoteRef {
  #[serde(default)]
  pub message_id: String,
  #[serde(default)]
  pub sender_name: String,
  #[serde(default)]
  pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupChatMessage {
  pub id: String,
  pub role: String,
  pub sender: Option<MemberKey>,
  pub sender_name: String,
  #[serde(default)]
  pub content: String,
  #[serde(default = "now_ms")]
  pub created_at_ms: i64,
  #[serde(default = "default_done")]
  pub status: String,
  #[serde(default)]
  pub targets: Vec<MemberKey>,
  pub error: Option<String>,
  pub stage_label: Option<String>,
  #[serde(default, deserialize_with = "deserialize_null_default")]
  pub hop_depth: i32,
  pub auto_routed_channel: Option<String>,
  #[serde(default, deserialize_with = "deserialize_null_default", skip_serializing_if = "Vec::is_empty")]
  pub attachments: Vec<GroupChatAttachment>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub quote: Option<GroupQuoteRef>,
}

fn default_done() -> String {
  "done".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupChatRecord {
  pub id: String,
  pub name: String,
  #[serde(default)]
  pub members: Vec<MemberKey>,
  #[serde(default = "now_ms")]
  pub created_at_ms: i64,
  #[serde(default)]
  pub messages: Vec<GroupChatMessage>,
  #[serde(default)]
  pub shared_context: String,
  #[serde(default)]
  pub shared_skills: Vec<GroupSharedSkill>,
  #[serde(default)]
  pub member_roles: Vec<GroupMemberRole>,
  #[serde(default = "default_parallel")]
  pub workflow_mode: String,
  #[serde(default = "default_hops")]
  pub max_relay_hops: i32,
  #[serde(default, deserialize_with = "deserialize_thread_bindings")]
  pub thread_bindings: HashMap<String, String>,
}

fn default_parallel() -> String {
  "parallel".to_string()
}
fn default_hops() -> i32 {
  2
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAgentRecord {
  pub id: String,
  pub kind: String,
  pub name: String,
  #[serde(default = "now_ms")]
  pub created_at_ms: i64,
  pub base_url: Option<String>,
  pub api_key: Option<String>,
  pub model: Option<String>,
  pub command: Option<String>,
  #[serde(default)]
  pub args: Vec<String>,
  pub workdir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillRecord {
  pub id: String,
  pub name: String,
  pub slug: String,
  #[serde(default)]
  pub description: String,
  #[serde(default)]
  pub category: String,
  #[serde(default)]
  pub content: String,
  #[serde(default = "default_true")]
  pub enabled: bool,
  #[serde(default = "default_global")]
  pub scope: String,
  pub source_path: Option<String>,
  pub plugin_id: Option<String>,
  #[serde(default = "now_ms")]
  pub updated_at_ms: i64,
}

fn default_global() -> String {
  "global".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSlashCommand {
  pub command: String,
  pub title: String,
  #[serde(default)]
  pub description: String,
  pub template: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginWebhookAction {
  pub id: String,
  pub name: String,
  #[serde(default)]
  pub description: String,
  pub url: String,
  pub method: String,
  pub headers: Option<HashMap<String, String>>,
  pub body_template: Option<String>,
  pub insert_mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginBundledSkill {
  pub name: String,
  pub slug: Option<String>,
  #[serde(default)]
  pub description: String,
  pub category: Option<String>,
  pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginRecord {
  pub id: String,
  pub name: String,
  pub version: String,
  #[serde(default)]
  pub description: String,
  #[serde(default)]
  pub author: String,
  #[serde(default)]
  pub builtin: bool,
  #[serde(default = "default_true")]
  pub enabled: bool,
  #[serde(default)]
  pub category: String,
  #[serde(default)]
  pub config: HashMap<String, serde_json::Value>,
  pub custom_css: Option<String>,
  pub slash_commands: Option<Vec<PluginSlashCommand>>,
  pub webhooks: Option<Vec<PluginWebhookAction>>,
  pub bundled_skills: Option<Vec<PluginBundledSkill>>,
  #[serde(default = "now_ms")]
  pub updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickPromptRecord {
  pub id: String,
  pub label: String,
  pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteAdapterConfig {
  pub id: String,
  pub name: String,
  #[serde(default)]
  pub host_patterns: Vec<String>,
  #[serde(default)]
  pub composer_selectors: Vec<String>,
  #[serde(default)]
  pub send_button_selectors: Vec<String>,
  #[serde(default)]
  pub stop_button_selectors: Vec<String>,
  #[serde(default)]
  pub message_list_selectors: Vec<String>,
  #[serde(default)]
  pub assistant_message_selectors: Vec<String>,
  #[serde(default)]
  pub new_chat_selectors: Vec<String>,
  pub new_chat_url: Option<String>,
  #[serde(default)]
  pub thread_url_patterns: Vec<String>,
  #[serde(default)]
  pub transient_status_words: Vec<String>,
  #[serde(default)]
  pub chat_api_patterns: Vec<String>,
  #[serde(default)]
  pub prefer_enter_submit: bool,
  #[serde(default)]
  pub async_agent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteAdaptersSnapshot {
  pub adapters: Vec<SiteAdapterConfig>,
  pub has_overrides: bool,
  pub override_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavConfig {
  #[serde(default)]
  pub url: String,
  #[serde(default)]
  pub username: String,
  #[serde(default)]
  pub password: String,
  #[serde(default = "default_dav_file")]
  pub filename: String,
}

fn default_dav_file() -> String {
  "muse-switcher-sync.musebackup".to_string()
}

impl Default for WebDavConfig {
  fn default() -> Self {
    Self {
      url: String::new(),
      username: String::new(),
      password: String::new(),
      filename: default_dav_file(),
    }
  }
}

pub fn generate_random_hex(byte_count: usize) -> String {
  use rand::RngCore;
  let mut buf = vec![0u8; byte_count];
  rand::rngs::OsRng.fill_bytes(&mut buf);
  buf.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn generate_relay_e2ee_key() -> String {
  use base64::Engine;
  use rand::RngCore;
  let mut buf = [0u8; 32];
  rand::rngs::OsRng.fill_bytes(&mut buf);
  base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf)
}

fn default_relay_port() -> u16 {
  17420
}
fn default_relay_token() -> String {
  generate_random_hex(16)
}
fn default_relay_room() -> String {
  generate_random_hex(12)
}
fn default_relay_key() -> String {
  generate_relay_e2ee_key()
}
fn default_mobile_base_url() -> String {
  "https://museswitcher.org/mobile/".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayConfig {
  #[serde(default)]
  pub enabled: bool,
  #[serde(default = "default_relay_port")]
  pub port: u16,
  #[serde(default = "default_relay_token")]
  pub token: String,
  #[serde(default)]
  pub relay_url: String,
  #[serde(default = "default_relay_room")]
  pub room_id: String,
  #[serde(default = "default_relay_key")]
  pub e2ee_key: String,
  #[serde(default = "default_mobile_base_url")]
  pub mobile_base_url: String,
}

impl Default for RelayConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      port: default_relay_port(),
      token: default_relay_token(),
      relay_url: String::new(),
      room_id: default_relay_room(),
      e2ee_key: default_relay_key(),
      mobile_base_url: default_mobile_base_url(),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayState {
  pub running: bool,
  pub port: u16,
  pub lan_urls: Vec<String>,
  pub pair_url: Option<String>,
  pub remote_connected: bool,
  pub remote_pair_url: Option<String>,
  pub last_client_at_ms: Option<i64>,
  pub connected_peers: usize,
  pub error: Option<String>,
}

impl RelayState {
  pub fn idle(port: u16) -> Self {
    Self {
      running: false,
      port,
      lan_urls: Vec::new(),
      pair_url: None,
      remote_connected: false,
      remote_pair_url: None,
      last_client_at_ms: None,
      connected_peers: 0,
      error: None,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayVaultPeerRule {
  #[serde(default)]
  pub id: String,
  #[serde(default)]
  pub reader_account_id: String,
  #[serde(default)]
  pub source_account_id: String,
  #[serde(default = "default_true")]
  pub include_soul: bool,
  #[serde(default = "default_true")]
  pub include_skills: bool,
  #[serde(default = "default_true")]
  pub include_agents: bool,
  #[serde(default = "default_true")]
  pub include_tasks: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayVaultAccountProfile {
  #[serde(default)]
  pub account_id: String,
  #[serde(default)]
  pub soul_md: String,
  #[serde(default)]
  pub last_backup_at_ms: Option<i64>,
}

fn default_vault_storage_mode() -> String {
  "local_folder".to_string()
}
fn default_vault_subdir() -> String {
  "Muse-Relay-Vault".to_string()
}
fn default_daily_backup_hour() -> i32 {
  23
}
fn default_relay_threshold_pct() -> i32 {
  5
}
fn default_emergency_scan_mins() -> i32 {
  60
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayVaultConfig {
  #[serde(default)]
  pub enabled: bool,
  #[serde(default = "default_vault_storage_mode")]
  pub storage_mode: String,
  #[serde(default)]
  pub local_folder_path: String,
  #[serde(default = "default_vault_subdir")]
  pub webdav_subdir: String,
  #[serde(default = "default_vault_subdir")]
  pub google_drive_folder_name: String,
  #[serde(default)]
  pub google_drive_access_token: String,
  #[serde(default)]
  pub google_drive_folder_id: String,
  #[serde(default = "default_true")]
  pub daily_backup_enabled: bool,
  #[serde(default = "default_daily_backup_hour")]
  pub daily_backup_hour: i32,
  #[serde(default)]
  pub last_daily_backup_date: String,
  #[serde(default)]
  pub auto_relay_enabled: bool,
  #[serde(default)]
  pub relay_chain_account_ids: Vec<String>,
  #[serde(default = "default_relay_threshold_pct")]
  pub relay_threshold_remaining_pct: i32,
  #[serde(default = "default_emergency_scan_mins")]
  pub emergency_scan_interval_mins: i32,
  #[serde(default)]
  pub peer_rules: Vec<RelayVaultPeerRule>,
  #[serde(default)]
  pub account_profiles: Vec<RelayVaultAccountProfile>,
}

impl Default for RelayVaultConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      storage_mode: default_vault_storage_mode(),
      local_folder_path: String::new(),
      webdav_subdir: default_vault_subdir(),
      google_drive_folder_name: default_vault_subdir(),
      google_drive_access_token: String::new(),
      google_drive_folder_id: String::new(),
      daily_backup_enabled: true,
      daily_backup_hour: default_daily_backup_hour(),
      last_daily_backup_date: String::new(),
      auto_relay_enabled: false,
      relay_chain_account_ids: Vec::new(),
      relay_threshold_remaining_pct: default_relay_threshold_pct(),
      emergency_scan_interval_mins: default_emergency_scan_mins(),
      peer_rules: Vec::new(),
      account_profiles: Vec::new(),
    }
  }
}

impl RelayVaultConfig {
  pub fn normalize(&mut self) {
    if !matches!(self.storage_mode.as_str(), "local_folder" | "webdav" | "google_drive") {
      self.storage_mode = "local_folder".into();
    }
    self.local_folder_path = self.local_folder_path.trim().to_string();
    self.webdav_subdir = self.webdav_subdir.trim().to_string();
    if self.webdav_subdir.is_empty() {
      self.webdav_subdir = default_vault_subdir();
    }
    self.google_drive_folder_name = self.google_drive_folder_name.trim().to_string();
    if self.google_drive_folder_name.is_empty() {
      self.google_drive_folder_name = default_vault_subdir();
    }
    self.google_drive_access_token = self.google_drive_access_token.trim().to_string();
    self.google_drive_folder_id = self.google_drive_folder_id.trim().to_string();
    self.daily_backup_hour = self.daily_backup_hour.clamp(0, 23);
    self.relay_threshold_remaining_pct = self.relay_threshold_remaining_pct.clamp(0, 50);
    self.emergency_scan_interval_mins = self.emergency_scan_interval_mins.clamp(5, 240);
    for rule in &mut self.peer_rules {
      if rule.id.trim().is_empty() {
        rule.id = uuid::Uuid::new_v4().to_string();
      }
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayVaultEmergencyTask {
  pub id: String,
  pub file_name: String,
  pub source_account_id: String,
  pub source_account_alias: String,
  pub target_account_id: Option<String>,
  pub title: String,
  pub created_at_ms: i64,
  pub status: String,
  pub preview: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RelayVaultStatus {
  pub last_backup_at_ms: Option<i64>,
  pub last_scan_at_ms: Option<i64>,
  pub last_relay_at_ms: Option<i64>,
  pub last_message: Option<String>,
  #[serde(default)]
  pub pending_emergency_count: usize,
  #[serde(default)]
  pub pending_tasks: Vec<RelayVaultEmergencyTask>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalBridgeConfig {
  #[serde(default)]
  pub enabled: bool,
  #[serde(default)]
  pub allowed_dirs: Vec<String>,
  #[serde(default)]
  pub auto_approve_reads: bool,
  #[serde(default)]
  pub allow_shell: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBounds {
  pub x: i32,
  pub y: i32,
  pub width: u32,
  pub height: u32,
  #[serde(default)]
  pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
  #[serde(default = "default_system")]
  pub theme: String,
  #[serde(default = "default_language")]
  pub language: String,
  #[serde(default = "default_true")]
  pub minimize_to_tray: bool,
  #[serde(default = "default_shortcut")]
  pub global_shortcut: String,
  #[serde(default = "default_quick_send_hotkey")]
  pub quick_send_hotkey: String,
  #[serde(default)]
  pub auto_approve: bool,
  #[serde(default)]
  pub isolate_same_proxy_keep_alive: bool,
  #[serde(default = "default_warm_limit")]
  pub same_proxy_warm_limit: i32,
  #[serde(default = "default_true")]
  pub pause_background_connections: bool,
  #[serde(default = "default_true")]
  pub desktop_notifications: bool,
  #[serde(default = "default_sync_mins")]
  pub silent_sync_interval_mins: i32,
  #[serde(default)]
  pub skills_watch_dir: String,
  #[serde(default)]
  pub download_dir: String,
  #[serde(default)]
  pub webdav: WebDavConfig,
  // Fork chen-rey: update checks are opt-in (default off); when enabled
  // they only query the fork's own GitHub releases, never upstream.
  #[serde(default)]
  pub auto_check_updates: bool,
  #[serde(default)]
  pub auto_warmup_on_start: bool,
  #[serde(default)]
  pub relay: RelayConfig,
  #[serde(default)]
  pub relay_vault: RelayVaultConfig,
  #[serde(default)]
  pub local_bridge: LocalBridgeConfig,
  #[serde(default)]
  pub window_bounds: Option<WindowBounds>,
}

fn default_system() -> String {
  "system".to_string()
}
fn default_language() -> String {
  // Fork chen-rey: Bahasa Indonesia is the default UI language.
  "id-ID".to_string()
}
fn default_shortcut() -> String {
  "CommandOrControl+Shift+M".to_string()
}
fn default_quick_send_hotkey() -> String {
  "Alt+Shift+M".to_string()
}
fn default_warm_limit() -> i32 {
  2
}
fn default_sync_mins() -> i32 {
  15
}

impl Default for AppSettings {
  fn default() -> Self {
    Self {
      theme: default_system(),
      language: default_language(),
      minimize_to_tray: true,
      global_shortcut: default_shortcut(),
      quick_send_hotkey: default_quick_send_hotkey(),
      auto_approve: false,
      isolate_same_proxy_keep_alive: false,
      same_proxy_warm_limit: 2,
      pause_background_connections: true,
      desktop_notifications: true,
      silent_sync_interval_mins: 15,
      skills_watch_dir: String::new(),
      download_dir: String::new(),
      webdav: WebDavConfig::default(),
      auto_check_updates: false,
      auto_warmup_on_start: false,
      relay: RelayConfig::default(),
      relay_vault: RelayVaultConfig::default(),
      local_bridge: LocalBridgeConfig::default(),
      window_bounds: None,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
  pub status: String,
  pub current_version: String,
  pub latest_version: Option<String>,
  pub has_update: bool,
  pub release_title: Option<String>,
  pub release_notes: Option<String>,
  pub release_url: Option<String>,
  pub download_url: Option<String>,
  pub asset_name: Option<String>,
  pub asset_size: Option<i64>,
  #[serde(default)]
  pub asset_sha256: Option<String>,
  pub published_at: Option<String>,
  pub checked_at_ms: Option<i64>,
  pub progress: f64,
  pub message: Option<String>,
}

impl UpdateState {
  pub fn initial(ver: &str) -> Self {
    Self {
      status: "idle".to_string(),
      current_version: ver.to_string(),
      latest_version: None,
      has_update: false,
      release_title: None,
      release_notes: None,
      release_url: None,
      download_url: None,
      asset_name: None,
      asset_size: None,
      asset_sha256: None,
      published_at: None,
      checked_at_ms: None,
      progress: 0.0,
      message: None,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CookieSpec {
  pub name: String,
  pub value: String,
  pub domain: String,
  pub path: String,
  pub secure: bool,
  pub http_only: bool,
  pub same_site: Option<String>,
  pub expiration_date: Option<f64>,
  pub host_only: Option<bool>,
  pub session: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountPageError {
  pub account_id: String,
  pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountBotState {
  pub account_id: String,
  pub status: String,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub auto_approve_count: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItemRecord {
  pub id: String,
  pub filename: String,
  pub path: String,
  pub received_bytes: i64,
  pub total_bytes: i64,
  pub status: String,
  pub error: Option<String>,
  pub updated_at_ms: i64,
}

fn default_custom_preset() -> String {
  "custom".to_string()
}

fn default_bearer_auth() -> String {
  "bearer".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseCodeProviderRecord {
  pub id: String,
  #[serde(default)]
  pub name: String,
  #[serde(default = "default_custom_preset")]
  pub preset: String,
  #[serde(default)]
  pub base_url: String,
  #[serde(default)]
  pub api_key: String,
  #[serde(default)]
  pub model: String,
  #[serde(default = "default_bearer_auth")]
  pub auth_mode: String,
  #[serde(default)]
  pub last_latency_ms: Option<i64>,
  #[serde(default)]
  pub available_models: Vec<String>,
  #[serde(default = "now_ms")]
  pub updated_at_ms: i64,
}

fn default_true_bool() -> bool {
  true
}

fn default_muse_code_proxy_port() -> u16 {
  18421
}

fn default_mcp_gateway_port() -> u16 {
  18422
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseCodeProxyStatus {
  pub enabled: bool,
  pub running: bool,
  pub port: u16,
  pub base_url: String,
  pub active_provider_id: Option<String>,
  pub active_provider_name: Option<String>,
  pub active_model: Option<String>,
  pub requests_handled: u64,
  pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseCodeStatus {
  pub cli_installed: bool,
  pub cli_path: Option<String>,
  pub settings_path: String,
  pub settings_exists: bool,
  pub has_backup: bool,
  pub backup_path: String,
  pub active_provider_id: Option<String>,
  pub current_base_url: Option<String>,
  pub current_auth: Option<String>,
  pub current_model: Option<String>,
  #[serde(default)]
  pub using_proxy: bool,
  #[serde(default)]
  pub proxy: Option<MuseCodeProxyStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseAccountDayUsage {
  pub account_id: String,
  #[serde(default)]
  pub alias: String,
  #[serde(default)]
  pub turns: u64,
  #[serde(default)]
  pub estimated_input_tokens: u64,
  #[serde(default)]
  pub estimated_output_tokens: u64,
  #[serde(default)]
  pub quota_delta_percent: i64,
  #[serde(default)]
  pub last_seen_used_percent: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ByokModelDayUsage {
  pub source: String,
  pub provider_id: String,
  #[serde(default)]
  pub provider_name: String,
  #[serde(default)]
  pub model: String,
  #[serde(default)]
  pub requests: u64,
  #[serde(default)]
  pub input_tokens: u64,
  #[serde(default)]
  pub output_tokens: u64,
  #[serde(default)]
  pub total_tokens: u64,
  #[serde(default)]
  pub exact_requests: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageDayBucket {
  pub date: String,
  #[serde(default)]
  pub muse_accounts: HashMap<String, MuseAccountDayUsage>,
  #[serde(default)]
  pub byok_models: HashMap<String, ByokModelDayUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageHourBucket {
  pub hour_start_ms: i64,
  #[serde(default)]
  pub muse_accounts: HashMap<String, MuseAccountDayUsage>,
  #[serde(default)]
  pub byok_models: HashMap<String, ByokModelDayUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageLedger {
  #[serde(default = "default_backup_version")]
  pub version: i32,
  #[serde(default = "now_ms")]
  pub updated_at_ms: i64,
  #[serde(default)]
  pub days: Vec<UsageDayBucket>,
  #[serde(default)]
  pub hours: Vec<UsageHourBucket>,
}

impl Default for UsageLedger {
  fn default() -> Self {
    Self {
      version: 1,
      updated_at_ms: now_ms(),
      days: Vec::new(),
      hours: Vec::new(),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseCodeTestResult {
  pub ok: bool,
  pub latency_ms: i64,
  pub status_code: Option<i32>,
  pub models: Vec<String>,
  pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuseStoreFile {
  #[serde(default = "default_store_ver")]
  pub version: i32,
  #[serde(default)]
  pub accounts: Vec<MuseAccountRecord>,
  pub last_active_account_id: Option<String>,
  #[serde(default)]
  pub group_chats: Vec<GroupChatRecord>,
  #[serde(default)]
  pub external_agents: Vec<ExternalAgentRecord>,
  #[serde(default)]
  pub muse_code_providers: Vec<MuseCodeProviderRecord>,
  #[serde(default)]
  pub active_muse_code_provider_id: Option<String>,
  #[serde(default)]
  pub muse_code_proxy_enabled: bool,
  #[serde(default = "default_muse_code_proxy_port")]
  pub muse_code_proxy_port: u16,
  #[serde(default)]
  pub mcp_gateway_enabled: bool,
  #[serde(default = "default_mcp_gateway_port")]
  pub mcp_gateway_port: u16,
  #[serde(default)]
  pub mcp_gateway_token: String,
  #[serde(default)]
  pub skills: Vec<SkillRecord>,
  #[serde(default)]
  pub plugins: Vec<PluginRecord>,
  #[serde(default = "default_quick_prompts")]
  pub quick_prompts: Vec<QuickPromptRecord>,
  #[serde(default)]
  pub site_adapter_overrides: Vec<SiteAdapterConfig>,
  #[serde(default)]
  pub settings: AppSettings,
}

fn default_store_ver() -> i32 {
  3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagerSnapshot {
  pub platform: String,
  pub app_version: String,
  pub active_section: String,
  pub accounts: Vec<MuseAccountRecord>,
  pub active_account_id: Option<String>,
  pub warm_account_ids: Vec<String>,
  pub account_errors: Vec<AccountPageError>,
  pub account_bot_states: Vec<AccountBotState>,
  pub syncing_account_ids: Vec<String>,
  pub group_chats: Vec<GroupChatRecord>,
  pub active_group_id: Option<String>,
  pub external_agents: Vec<ExternalAgentRecord>,
  pub muse_code_providers: Vec<MuseCodeProviderRecord>,
  pub muse_code_status: Option<MuseCodeStatus>,
  pub usage_ledger: Option<UsageLedger>,
  pub skills: Vec<SkillRecord>,
  pub plugins: Vec<PluginRecord>,
  pub quick_prompts: Vec<QuickPromptRecord>,
  pub site_adapters: SiteAdaptersSnapshot,
  pub settings: AppSettings,
  pub global_shortcut_active: bool,
  pub global_shortcut_error: Option<String>,
  pub notice: Option<String>,
  pub user_data_dir: String,
  pub skills_dir: String,
  pub update_state: UpdateState,
  pub downloads: Vec<DownloadItemRecord>,
  pub relay_state: RelayState,
  pub relay_vault_status: Option<RelayVaultStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyTestResult {
  pub ok: bool,
  pub status_code: Option<i32>,
  pub latency_ms: i64,
  pub message: String,
  /// Exit IP seen through the tested proxy chain. None when no proxy was
  /// configured (the lookup does not run then) or when it failed; the
  /// failure lands in `exit_ip_error` and is never masked by a direct
  /// lookup, which would report the machine's real IP instead.
  #[serde(default)]
  pub exit_ip: Option<String>,
  /// Two-letter country code for the exit IP, when the endpoint gives one.
  #[serde(default)]
  pub exit_country: Option<String>,
  /// Why the exit IP lookup failed, with proxy credentials redacted.
  /// `ok` keeps describing muse.ai connectivity only.
  #[serde(default)]
  pub exit_ip_error: Option<String>,
}

fn default_backup_version() -> i32 {
  1
}
fn default_backup_kdf() -> String {
  "pbkdf2-sha256".to_string()
}
fn default_backup_iterations() -> u32 {
  120_000
}
fn default_backup_cipher() -> String {
  "AES-256-GCM".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPayload {
  #[serde(default = "default_backup_version")]
  pub version: i32,
  #[serde(default = "now_ms")]
  pub exported_at_ms: i64,
  #[serde(default)]
  pub accounts: Vec<MuseAccountRecord>,
  #[serde(default)]
  pub account_cookies: HashMap<String, Vec<CookieSpec>>,
  #[serde(default)]
  pub group_chats: Vec<GroupChatRecord>,
  #[serde(default)]
  pub external_agents: Vec<ExternalAgentRecord>,
  #[serde(default)]
  pub muse_code_providers: Vec<MuseCodeProviderRecord>,
  #[serde(default)]
  pub quick_prompts: Vec<QuickPromptRecord>,
  #[serde(default)]
  pub skills: Vec<SkillRecord>,
  #[serde(default)]
  pub plugins: Vec<PluginRecord>,
  #[serde(default)]
  pub site_adapter_overrides: Vec<SiteAdapterConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
  #[serde(default)]
  pub account_count: usize,
  #[serde(default)]
  pub cookie_account_count: usize,
  #[serde(default)]
  pub group_count: usize,
  #[serde(default)]
  pub skill_count: usize,
  #[serde(default)]
  pub plugin_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEnvelope {
  pub format: String,
  #[serde(default = "default_backup_version")]
  pub version: i32,
  #[serde(default = "default_backup_kdf")]
  pub kdf: String,
  #[serde(default = "default_backup_iterations")]
  pub iterations: u32,
  #[serde(default = "default_backup_cipher")]
  pub cipher: String,
  pub salt: String,
  pub iv: String,
  pub tag: String,
  pub ciphertext: String,
  #[serde(default = "now_ms", alias = "createdAtMs")]
  pub exported_at_ms: i64,
  #[serde(default)]
  pub summary: BackupSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncImportSummary {
  pub added_accounts: usize,
  pub updated_accounts: usize,
  pub imported_cookie_accounts: usize,
  pub merged_groups: usize,
  pub merged_external_agents: usize,
  pub merged_skills: usize,
  pub merged_plugins: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavTestResult {
  pub ok: bool,
  pub status_code: Option<i32>,
  pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavPushResult {
  pub ok: bool,
  pub remote_url: String,
  pub account_count: usize,
  pub size_bytes: usize,
}

pub fn default_quick_prompts() -> Vec<QuickPromptRecord> {
  vec![
    QuickPromptRecord {
      id: "qp-summary".into(),
      label: "Ringkasan Poin".into(),
      content: "Ringkas isi di atas jadi 3–5 kesimpulan inti, lalu daftar langkah berikutnya:".into(),
    },
    QuickPromptRecord {
      id: "qp-verify".into(),
      label: "Cek Sumber".into(),
      content: "Cek satu-satu fakta kunci dan sumber data kesimpulan di atas, tandai yang belum pasti:".into(),
    },
    QuickPromptRecord {
      id: "qp-table".into(),
      label: "Jadi Tabel".into(),
      content: "Susun info di atas jadi tabel perbandingan Markdown terstruktur, tonjolkan perbedaan dan kesimpulan:".into(),
    },
    QuickPromptRecord {
      id: "qp-continue".into(),
      label: "Lanjut Mendalam".into(),
      content: "Lanjutkan alur pikir ini lebih detail, tambah rencana yang bisa dikerjakan dan risiko potensial:".into(),
    },
  ]
}

/// Migrasi prompt cepat bawaan lama (Mandarin, dari instalasi upstream)
/// ke versi Indonesia fork ini. Hanya record yang id + label + isi-nya
/// persis sama dengan bawaan lama yang diganti; prompt kustom dan bawaan
/// yang sudah diedit pengguna tidak disentuh.
pub fn migrate_legacy_quick_prompts(prompts: &mut [QuickPromptRecord]) {
  // (id, label lama, isi lama, label Indonesia, isi Indonesia)
  const LEGACY: &[(&str, &str, &str, &str, &str)] = &[
    (
      "qp-summary",
      "总结要点",
      "请将上述内容提炼为 3~5 条核心结论，并列出下一步行动项：",
      "Ringkasan Poin",
      "Ringkas isi di atas jadi 3–5 kesimpulan inti, lalu daftar langkah berikutnya:",
    ),
    (
      "qp-summary",
      "总结要点",
      "请将以上内容提炼为 3~5 条核心结论，并列出下一步行动建议。",
      "Ringkasan Poin",
      "Ringkas isi di atas jadi 3–5 kesimpulan inti, lalu daftar langkah berikutnya:",
    ),
    (
      "qp-verify",
      "核查来源",
      "请逐条核查上述结论中的关键事实与数据来源，标出不确定项：",
      "Cek Sumber",
      "Cek satu-satu fakta kunci dan sumber data kesimpulan di atas, tandai yang belum pasti:",
    ),
    (
      "qp-verify",
      "核查来源",
      "请核查上述结论的关键事实、数据与原始来源，标注存疑之处。",
      "Cek Sumber",
      "Cek satu-satu fakta kunci dan sumber data kesimpulan di atas, tandai yang belum pasti:",
    ),
    (
      "qp-table",
      "转成表格",
      "请把上述信息整理为结构化 Markdown 对比表格，突出差异与结论：",
      "Jadi Tabel",
      "Susun info di atas jadi tabel perbandingan Markdown terstruktur, tonjolkan perbedaan dan kesimpulan:",
    ),
    (
      "qp-table",
      "转成表格",
      "请将以上信息整理成结构清晰的 Markdown 对比表格，突出核心差异。",
      "Jadi Tabel",
      "Susun info di atas jadi tabel perbandingan Markdown terstruktur, tonjolkan perbedaan dan kesimpulan:",
    ),
    (
      "qp-continue",
      "继续深入",
      "请顺着当前思路继续展开细节，补充可执行方案与潜在风险：",
      "Lanjut Mendalam",
      "Lanjutkan alur pikir ini lebih detail, tambah rencana yang bisa dikerjakan dan risiko potensial:",
    ),
    (
      "qp-deep",
      "继续深入",
      "请基于刚才的结论继续深入分析底层原因、潜在风险与可执行方案。",
      "Lanjut Mendalam",
      "Lanjutkan alur pikir ini lebih detail, tambah rencana yang bisa dikerjakan dan risiko potensial:",
    ),
  ];
  for prompt in prompts.iter_mut() {
    if let Some((_, _, _, label_id, content_id)) = LEGACY.iter().find(|(id, label, content, _, _)| {
      prompt.id == *id && prompt.label == *label && prompt.content == *content
    }) {
      prompt.label = (*label_id).into();
      prompt.content = (*content_id).into();
    }
  }
}

pub fn default_skills(ts: i64) -> Vec<SkillRecord> {
  vec![
    SkillRecord {
      id: "skill-research-brief".into(),
      name: "Brief Riset Mendalam".into(),
      slug: "research-brief".into(),
      description: "Kesimpulan dulu, lalu fakta, sumber data, perbandingan kompetitor, risiko, dan saran.".into(),
      category: "Riset & Analisis".into(),
      content: "# Aturan Brief Riset Mendalam\n- Awali dengan kesimpulan inti maksimal 3 kalimat.\n- Bedakan [fakta terverifikasi] dan [inferensi wajar]; kesimpulan kunci cantumkan sumber/dasarnya.\n- Sebutkan minimal 2 pandangan berlawanan atau risiko potensial.\n- Tutup dengan daftar langkah berikutnya yang bisa dikerjakan.".into(),
      enabled: true,
      scope: "global".into(),
      source_path: None,
      plugin_id: None,
      updated_at_ms: ts,
    },
    SkillRecord {
      id: "skill-code-reviewer".into(),
      name: "Review Kode Ketat".into(),
      slug: "code-reviewer".into(),
      description: "Temukan celah keamanan, race condition, dan cacat kasus tepi per prioritas P0/P1/P2, beri patch perbaikan minimal.".into(),
      category: "Teknik".into(),
      content: "# Checklist Review Kode Ketat\n- Klasifikasi P0 (penghambat/keamanan), P1 (cacat logika/performa), P2 (keterawatan).\n- Fokus cek batas nilai kosong, kunci konkurensi, eskalasi izin, error yang ditelan, dan kebocoran resource.\n- Tiap masalah beri lokasi kode persis dan perbaikan minimal yang layak.".into(),
      enabled: true,
      scope: "global".into(),
      source_path: None,
      plugin_id: None,
      updated_at_ms: ts,
    },
    SkillRecord {
      id: "skill-concise-id".into(),
      name: "Bahasa Indonesia Ringkas".into(),
      slug: "concise-id".into(),
      description: "Buang kata kosong dan basa-basi, langsung poin, kalimat pendek dan daftar terstruktur.".into(),
      category: "Menulis".into(),
      content: "# Aturan Bahasa Ringkas\n- Tanpa salam pembuka dan pengulangan pertanyaan.\n- Info kompleks pakai daftar bernomor dan tabel Markdown.\n- Jika premis kunci kurang, beri jawaban default terbaik dulu, lalu 1–2 pertanyaan klarifikasi.".into(),
      enabled: true,
      scope: "global".into(),
      source_path: None,
      plugin_id: None,
      updated_at_ms: ts,
    },
  ]
}

/// Migrasi skill bawaan upstream lama (Mandarin) yang tersimpan di store
/// pengguna lama ke versi Indonesia fork. Hanya record yang id + slug +
/// nama + deskripsi + kategori + isi-nya persis bawaan lama yang diganti;
/// skill kustom (termasuk 16 skill Kit) dan bawaan yang sudah diedit
/// pengguna tidak disentuh. Status enabled/scope dipertahankan.
pub fn migrate_legacy_builtin_skills(skills: &mut [SkillRecord]) {
  // (id, slug lama, nama lama, deskripsi lama, kategori lama, isi lama)
  const LEGACY: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
      "skill-research-brief",
      "research-brief",
      "深度调研简报",
      "先给结论，再按事实、数据来源、竞品对比、风险与建议分节输出。",
      "调研分析",
      "# 深度调研简报规范\n- 开篇先给出 3 句以内的核心结论。\n- 区分【已核实事实】与【合理推断】，关键结论标注来源或依据。\n- 至少列出 2 条反面观点或潜在风险。\n- 结尾附带可执行的下一步行动清单。",
    ),
    (
      "skill-code-reviewer",
      "code-reviewer",
      "严格代码评审",
      "按 P0/P1/P2 优先级定位安全漏洞、并发竞态与边界缺陷并给出最小修复补丁。",
      "研发工程",
      "# 严格代码评审清单\n- 按 P0（阻断/安全）、P1（逻辑缺陷/性能）、P2（可维护性）分级。\n- 重点核查空值边界、并发锁、鉴权越权、错误吞没与资源泄漏。\n- 每条问题给出具体代码位置与最小可行修复方案。",
    ),
    (
      "skill-concise-cn",
      "concise-cn",
      "精炼中文表达",
      "去除空话与客套，直击要点，优先使用短句与结构化列表。",
      "写作排版",
      "# 精炼表达约束\n- 禁止开场寒暄和复述问题。\n- 优先用编号列表与 Markdown 表格表达复杂信息。\n- 若问题存在关键前提缺失，先给最优默认答案，再补充 1~2 个澄清问题。",
    ),
  ];
  let defaults = default_skills(0);
  for skill in skills.iter_mut() {
    let is_legacy = LEGACY.iter().any(|(id, slug, name, desc, cat, content)| {
      skill.id == *id
        && skill.slug == *slug
        && skill.name == *name
        && skill.description == *desc
        && skill.category == *cat
        && skill.content == *content
    });
    if !is_legacy {
      continue;
    }
    // Padanan Indonesia: id sama, kecuali concise-cn -> concise-id.
    let target_id = if skill.id == "skill-concise-cn" { "skill-concise-id" } else { skill.id.as_str() };
    if let Some(def) = defaults.iter().find(|d| d.id == target_id) {
      skill.id = def.id.clone();
      skill.name = def.name.clone();
      skill.slug = def.slug.clone();
      skill.description = def.description.clone();
      skill.category = def.category.clone();
      skill.content = def.content.clone();
    }
  }
}

/// Migrasi tahap dua: skill bawaan yang sudah termigrasi nama/deskripsinya
/// ke Indonesia tetapi isi instruksinya masih Mandarin (default fork versi
/// sebelumnya), plus preset riset lama. Hanya isi yang persis sama dengan
/// versi lama yang diganti; editan pengguna tidak disentuh.
pub fn migrate_half_translated_builtin_skills(skills: &mut [SkillRecord]) {
  const LEGACY_CONTENT: &[(&str, &str)] = &[
    (
      "skill-research-brief",
      "# Brief Riset Mendalam规范\n- 开篇先给出 3 句以内的核心结论。\n- 区分【已核实事实】与【合理推断】，关键结论标注来源或依据。\n- 至少列出 2 条反面观点或潜在风险。\n- 结尾附带可执行的下一步行动清单。",
    ),
    (
      "skill-code-reviewer",
      "# Review Kode Ketat清单\n- 按 P0（阻断/安全）、P1（逻辑缺陷/性能）、P2（可维护性）分级。\n- 重点核查空值边界、并发锁、鉴权越权、错误吞没与资源泄漏。\n- 每条问题给出具体代码位置与最小可行修复方案。",
    ),
    (
      "preset-deep-research",
      "请以结构化Riset报告格式回答：1) 核心结论摘要（3条以内）；2) 关键维度对比表；3) 风险与盲区；4) 推荐下一步行动。",
    ),
  ];
  let defaults = default_skills(0);
  for skill in skills.iter_mut() {
    let Some((_, legacy)) = LEGACY_CONTENT
      .iter()
      .find(|(id, content)| skill.id == *id && skill.content == *content)
    else {
      continue;
    };
    let _ = legacy;
    if skill.id == "preset-deep-research" {
      skill.content = "Jawab dengan format laporan riset terstruktur: 1) ringkasan kesimpulan inti (maksimal 3); 2) tabel perbandingan dimensi kunci; 3) risiko dan titik buta; 4) rekomendasi langkah berikutnya.".into();
    } else if let Some(def) = defaults.iter().find(|d| d.id == skill.id) {
      skill.content = def.content.clone();
    }
  }
}

/// Migrasi grup lama yang dibuat dari template skenario Mandarin upstream
/// (atau dari pemanggil template yang dulu tidak meneruskan bahasa):
/// nama grup, peran anggota, dan konteks bersama yang persis sama dengan
/// template lama diganti versi Indonesia. Grup/peran/konteks kustom dan
/// yang sudah diedit pengguna tidak disentuh. Label tahap pesan lama yang
/// persis bawaan juga diterjemahkan; isi pesan tidak diubah.
pub fn migrate_legacy_group_templates(groups: &mut [GroupChatRecord]) {
  // (nama lama, nama Indonesia, konteks lama, konteks Indonesia,
  //  [(peran lama, peran Indonesia); 3])
  const TEMPLATES: &[(&str, &str, &str, &str, [(&str, &str); 3])] = &[
    (
      "代码评审团",
      "Tim Review Kode",
      "评审原则：只输出基于代码证据的实锤问题，按 P1/P2/P3 分级，每条包含具体位置、复现场景与最小修复方案，不写空泛建议。",
      "Prinsip review: hanya masalah terbukti dari kode, klasifikasi P1/P2/P3, tiap masalah lokasi persis, skenario reproduksi, dan perbaikan minimal; tanpa saran kosong.",
      [
        ("总架构师（指挥官：拆解评审维度并汇总最终修复清单）", "Arsitek utama (commander: bagi dimensi review dan rangkum daftar perbaikan akhir)"),
        ("安全审计专家（专注鉴权、注入、SSRF、并发竞态与边界漏洞）", "Ahli audit keamanan (fokus autentikasi, injeksi, SSRF, race condition, celah kasus tepi)"),
        ("性能与可靠性专家（专注内存泄漏、复杂度、错误处理与兼容性）", "Ahli performa & keandalan (fokus kebocoran memori, kompleksitas, penanganan error, kompatibilitas)"),
      ],
    ),
    (
      "产品需求辩论",
      "Debat Kebutuhan Produk",
      "讨论原则：直指核心假设，给出可量化指标或反例；优先做 20% 投入带来 80% 价值的高杠杆方案。",
      "Prinsip diskusi: langsung asumsi inti, beri metrik terukur atau contoh tandingan; utamakan 20% usaha hasil 80% nilai.",
      [
        ("产品负责人（指挥官：框定目标、裁决取舍并输出 MVP 路线图）", "Product manager (commander: bingkai tujuan, putuskan trade-off, keluarkan roadmap MVP)"),
        ("技术负责人（评估工程复杂度、维护成本与风险边界）", "Tech lead (nilai kompleksitas teknik, biaya perawatan, batas risiko)"),
        ("增长与体验专家（聚焦留存、转化路径、上手门槛与传播点）", "Ahli growth & pengalaman (fokus retensi, jalur konversi, hambatan mulai, titik sebar)"),
      ],
    ),
    (
      "科研与论文精读",
      "Bedah Paper Riset",
      "精读输出要求：区分论文声称的结论与实验真正证明的结论，关键公式与流程图尽量用结构化要点或 Mermaid 表达。",
      "Output bedah: bedakan klaim paper dan yang benar-benar dibuktikan eksperimen; rumus dan alur kunci pakai poin terstruktur atau Mermaid.",
      [
        ("学术主笔（指挥官：梳理核心创新点并汇总精读报告）", "Penulis akademik utama (commander: urai inovasi inti dan rangkum laporan bedah)"),
        ("严格审稿人（质疑实验基线、消融完整性、统计显著性与边界假设）", "Reviewer ketat (pertanyakan baseline eksperimen, kelengkapan ablasi, signifikansi statistik, asumsi batas)"),
        ("算法工程专家（评估算力成本、复现路径与实际业务迁移价值）", "Ahli teknik algoritma (nilai biaya komputasi, jalur reproduksi, nilai migrasi bisnis nyata)"),
      ],
    ),
    (
      "出海内容创作部",
      "Studio Konten Global",
      "写作原则：去 AI 模板味，少用空洞形容词，多用具体数字、真实痛点与截图/代码示例；保持口语自然克制。",
      "Prinsip menulis: buang rasa template AI, kurangi kata sifat kosong, pakai angka konkret, pain point nyata, contoh screenshot/kode; bahasa natural dan terkendali.",
      [
        ("内容主编（指挥官：定调受众与钩子，汇总终稿）", "Editor konten (commander: tentukan audiens dan hook, rangkum draft akhir)"),
        ("技术深度文案（提炼硬核差异化卖点、实测数据与对比案例）", "Penulis teknis mendalam (gali pembeda keras, data uji nyata, contoh perbandingan)"),
        ("X / Twitter 爆款改写（打磨首句 Hook、短句节奏与中英双语传播感）", "Penulis ulang viral X/Twitter (poles hook kalimat pertama, ritme kalimat pendek, rasa sebar dwibahasa)"),
      ],
    ),
  ];
  // Peran cepat lama (chip peran di modal grup versi sebelumnya).
  const QUICK_ROLES: &[(&str, &str)] = &[
    ("负责信息检索、资料整理与事实核查，给出结构化要点", "Bertanggung jawab atas pencarian info, penyusunan bahan, dan cek fakta; beri poin terstruktur"),
    ("负责方案策划、结构拆解与自然流畅的成稿输出", "Bertanggung jawab atas perencanaan, pembagian struktur, dan hasil akhir yang natural dan lancar"),
    ("负责技术方案设计、边界校验与可直接运行的代码实现", "Bertanggung jawab atas desain teknis, cek kasus tepi, dan implementasi kode yang langsung bisa jalan"),
    ("负责从反方与边界角度挑刺，找出漏洞、风险与可优化点", "Bertanggung jawab mengkritisi dari sisi lawan dan kasus tepi; temukan celah, risiko, dan titik optimasi"),
  ];
  for group in groups.iter_mut() {
    for (name_zh, name_id, ctx_zh, ctx_id, roles) in TEMPLATES {
      if group.name == *name_zh {
        group.name = (*name_id).into();
      }
      if group.shared_context == *ctx_zh {
        group.shared_context = (*ctx_id).into();
      }
      for member_role in group.member_roles.iter_mut() {
        if let Some((_, role_id)) = roles.iter().find(|(role_zh, _)| member_role.role == *role_zh) {
          member_role.role = (*role_id).into();
        }
      }
    }
    for member_role in group.member_roles.iter_mut() {
      if let Some((_, role_id)) = QUICK_ROLES.iter().find(|(role_zh, _)| member_role.role == *role_zh) {
        member_role.role = (*role_id).into();
      }
    }
    for msg in group.messages.iter_mut() {
      if msg.role == "user" && msg.sender_name == "我" {
        msg.sender_name = "Saya".into();
      }
      if let Some(label) = msg.stage_label.take() {
        msg.stage_label = Some(migrate_legacy_stage_label(&label));
      }
    }
  }
}

fn migrate_legacy_stage_label(label: &str) -> String {
  match label {
    "指挥官拍板" => "Keputusan commander".into(),
    "指挥官派活" => "Pembagian tugas commander".into(),
    "专家执行" => "Eksekusi ahli".into(),
    "方案初稿" => "Draft awal".into(),
    "交叉评审" => "Review silang".into(),
    "综合定稿" => "Finalisasi".into(),
    _ => {
      if let Some(rest) = label.strip_prefix("托管讨论 ") {
        if let Some(rounds) = rest.strip_suffix(" 轮") {
          return format!("Diskusi terkelola {rounds} ronde");
        }
        return format!("Diskusi terkelola {rest}");
      }
      if let Some(rest) = label.strip_prefix("A2A 接力 #") {
        return format!("Relay A2A #{rest}");
      }
      label.to_string()
    }
  }
}

pub fn default_builtin_plugins(ts: i64) -> Vec<PluginRecord> {
  let mut p1_cfg = HashMap::new();
  p1_cfg.insert("preferSingleAllow".into(), serde_json::json!(true));
  p1_cfg.insert("cooldownMs".into(), serde_json::json!(4000));
  p1_cfg.insert("extraDangerKeywords".into(), serde_json::json!(""));

  let mut p2_cfg = HashMap::new();
  p2_cfg.insert("triggerPrefix".into(), serde_json::json!("/"));

  let mut p3_cfg = HashMap::new();
  p3_cfg.insert("includeTimestamp".into(), serde_json::json!(true));

  let mut p4_cfg = HashMap::new();
  p4_cfg.insert("wideChat".into(), serde_json::json!(true));

  let mut p5_cfg = HashMap::new();
  p5_cfg.insert("intervalMins".into(), serde_json::json!(15));
  p5_cfg.insert("isolateSameProxy".into(), serde_json::json!(false));

  vec![
    PluginRecord {
      id: "builtin-auto-approve".into(),
      name: "Penjaga Auto-Approve Muse".into(),
      version: "1.0.0".into(),
      description: "Memantau popup izin tool/web Muse dan mengklik Izinkan Sekali; aksi berbahaya seperti hapus, pembayaran, logout dilewati.".into(),
      author: "Muse Switcher".into(),
      builtin: true,
      enabled: false,
      category: "automation".into(),
      config: p1_cfg,
      custom_css: None,
      slash_commands: None,
      webhooks: None,
      bundled_skills: None,
      updated_at_ms: ts,
    },
    PluginRecord {
      id: "builtin-quick-skill-palette".into(),
      name: "Perintah Cepat Skill di Halaman (/slash)".into(),
      version: "1.0.0".into(),
      description: "Ketik / di kotak chat Muse untuk autocomplete Skill global dan perintah plugin, kembangkan template skill sekali klik, plus injeksi cepat dari topbar.".into(),
      author: "Muse Switcher".into(),
      builtin: true,
      enabled: true,
      category: "prompt".into(),
      config: p2_cfg,
      custom_css: None,
      slash_commands: Some(vec![
        PluginSlashCommand {
          command: "summary".into(),
          title: "Ringkasan Poin".into(),
          description: "Ringkas isi saat ini jadi 3–5 kesimpulan inti".into(),
          template: "Ringkas isi berikut jadi 3–5 kesimpulan inti dan daftar tugas:\n\n{{input}}".into(),
        },
        PluginSlashCommand {
          command: "translate".into(),
          title: "Terjemahan Natural".into(),
          description: "Deteksi bahasa otomatis, beri terjemahan natural dan lancar".into(),
          template: "Terjemahkan isi berikut secara natural (ke Bahasa Indonesia, kecuali teks Indonesia diterjemahkan ke Inggris), jaga ketepatan istilah:\n\n{{input}}".into(),
        },
      ]),
      webhooks: None,
      bundled_skills: None,
      updated_at_ms: ts,
    },
    PluginRecord {
      id: "builtin-conversation-exporter".into(),
      name: "Ekspor Chat Muse ke Markdown".into(),
      version: "1.0.0".into(),
      description: "Ambil seluruh riwayat pesan sesi Muse saat ini sekali klik, ekspor jadi file Markdown terstruktur.".into(),
      author: "Muse Switcher".into(),
      builtin: true,
      enabled: true,
      category: "automation".into(),
      config: p3_cfg,
      custom_css: None,
      slash_commands: None,
      webhooks: None,
      bundled_skills: None,
      updated_at_ms: ts,
    },
    PluginRecord {
      id: "builtin-custom-theme-css".into(),
      name: "Peningkatan Layout & Gaya Halaman Muse".into(),
      version: "1.0.0".into(),
      description: "Injeksi CSS kustom aman ke halaman Muse (chat lebar, tipografi ringkas, sembunyikan banner berlebih).".into(),
      author: "Muse Switcher".into(),
      builtin: true,
      enabled: false,
      category: "ui".into(),
      config: p4_cfg,
      custom_css: Some("/* Baca lebar Muse */\nmain [class*='max-w-'] { max-width: 1080px !important; }".into()),
      slash_commands: None,
      webhooks: None,
      bundled_skills: None,
      updated_at_ms: ts,
    },
    PluginRecord {
      id: "builtin-quota-keepalive".into(),
      name: "Keep-Alive Latar & Cek Kuota Otomatis".into(),
      version: "1.0.0".into(),
      description: "Cek berkala validitas sesi dan kuota langganan/ekstra akun Muse yang login; dukung warm latar untuk pindah instan dan isolasi proxy yang sama opsional.".into(),
      author: "Muse Switcher".into(),
      builtin: true,
      enabled: true,
      category: "automation".into(),
      config: p5_cfg,
      custom_css: None,
      slash_commands: None,
      webhooks: None,
      bundled_skills: None,
      updated_at_ms: ts,
    },
  ]
}

/// Migrasi plugin bawaan upstream lama (Mandarin) di store pengguna lama ke
/// versi Indonesia fork. Hanya nama + deskripsi yang persis bawaan lama
/// yang diganti; slash command dan custom_css bawaan lama persis juga
/// diganti padanannya. Status enabled dan config pengguna (mis. CSS layout
/// nyala, auto-approve mati) tidak pernah diubah.
fn migrate_legacy_builtin_plugin(prev: &mut PluginRecord, def: &PluginRecord) {
  // (id, nama lama, deskripsi lama)
  const LEGACY: &[(&str, &str, &str)] = &[
    (
      "builtin-auto-approve",
      "Muse 自动授权确认守护",
      "监听 Muse 工具/网页操作授权弹窗，自动点击「单次允许」；遇到删除、支付、登出等高危操作自动跳过。",
    ),
    (
      "builtin-quick-skill-palette",
      "页内 Skill 快捷指令 (/slash)",
      "在 Muse 对话框中输入 / 触发全局 Skill 与插件快捷指令补全，一键展开技能模板，并支持顶栏快捷注入。",
    ),
    (
      "builtin-conversation-exporter",
      "Muse 对话导出 Markdown",
      "一键提取当前 Muse 会话的完整消息记录，导出为结构化 Markdown 文件。",
    ),
    (
      "builtin-custom-theme-css",
      "Muse 页面布局与样式增强",
      "向 Muse 页面安全注入自定义 CSS（如宽屏对话、紧凑排版、隐藏冗余横幅等）。",
    ),
    (
      "builtin-quota-keepalive",
      "后台保活与额度自动巡检",
      "定时检测已登录 Muse 账号的会话有效性与订阅/额外额度，支持后台预热秒切与可选同代理隔离。",
    ),
  ];
  let is_legacy = LEGACY
    .iter()
    .any(|(id, name, desc)| prev.id == *id && prev.name == *name && prev.description == *desc);
  if is_legacy {
    prev.name = def.name.clone();
    prev.description = def.description.clone();
  }
  // Slash command bawaan lama persis -> padanan Indonesia fork.
  if prev.id == "builtin-quick-skill-palette" {
    if let Some(cmds) = prev.slash_commands.as_mut() {
      for cmd in cmds.iter_mut() {
        let legacy = match (cmd.command.as_str(), cmd.title.as_str(), cmd.description.as_str(), cmd.template.as_str()) {
          (
            "summary",
            "总结要点",
            "将当前内容提炼为 3-5 条核心结论",
            "请将以下内容提炼为 3~5 条核心结论，并列出待办事项：\n\n{{input}}",
          ) => Some(("Ringkasan Poin", "Ringkas isi saat ini jadi 3–5 kesimpulan inti", "Ringkas isi berikut jadi 3–5 kesimpulan inti dan daftar tugas:\n\n{{input}}")),
          (
            "translate",
            "中英互译（信达雅）",
            "自动识别语言并给出自然流畅的译文",
            "请将以下内容自然流畅地翻译（中文翻英文，其他语言翻简体中文），保留术语准确性：\n\n{{input}}",
          ) => Some(("Terjemahan Natural", "Deteksi bahasa otomatis, beri terjemahan natural dan lancar", "Terjemahkan isi berikut secara natural (ke Bahasa Indonesia, kecuali teks Indonesia diterjemahkan ke Inggris), jaga ketepatan istilah:\n\n{{input}}")),
          _ => None,
        };
        if let Some((title, desc, template)) = legacy {
          cmd.title = title.into();
          cmd.description = desc.into();
          cmd.template = template.into();
        }
      }
    }
  }
  // Komentar custom_css bawaan lama persis -> padanan Indonesia fork.
  if prev.id == "builtin-custom-theme-css"
    && prev.custom_css.as_deref()
      == Some("/* Muse 宽屏阅读增强 */\nmain [class*='max-w-'] { max-width: 1080px !important; }")
  {
    prev.custom_css = def.custom_css.clone();
  }
}

pub fn ensure_builtin_plugins(existing: Vec<PluginRecord>) -> Vec<PluginRecord> {
  let defaults = default_builtin_plugins(now_ms());
  let mut by_id: HashMap<String, PluginRecord> = HashMap::new();
  for p in &existing {
    by_id.insert(p.id.clone(), p.clone());
  }
  let mut out = Vec::new();
  for def in defaults {
    if let Some(mut prev) = by_id.remove(&def.id) {
      prev.builtin = true;
      migrate_legacy_builtin_plugin(&mut prev, &def);
      for (k, v) in def.config {
        prev.config.entry(k).or_insert(v);
      }
      out.push(prev);
    } else {
      out.push(def);
    }
  }
  for custom in existing {
    if !custom.builtin {
      out.push(custom);
    }
  }
  out
}

pub fn builtin_site_adapters() -> Vec<SiteAdapterConfig> {
  let sv = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
  vec![
    SiteAdapterConfig {
      id: "muse".into(),
      name: "Muse · Meta".into(),
      host_patterns: sv(&["muse.ai", "*.muse.ai"]),
      composer_selectors: sv(&["textarea[placeholder*=\"消息\"]", "textarea[placeholder*=\"訊息\"]", "textarea[placeholder*=\"Message\" i]", "textarea"]),
      send_button_selectors: sv(&["button[aria-label*=\"发送\"]", "button[title*=\"发送\"]", "button[aria-label*=\"傳送\"]", "button[title*=\"傳送\"]", "button[aria-label*=\"送出\"]", "button[title*=\"送出\"]", "button[aria-label*=\"發送\"]", "button[title*=\"發送\"]", "button[aria-label*=\"Send\" i]", "button[title*=\"Send\" i]", "button[type=\"submit\"]"]),
      stop_button_selectors: sv(&["button[aria-label*=\"停止\"]", "button[aria-label*=\"Stop\" i]", "button[data-testid*=\"stop\" i]"]),
      message_list_selectors: sv(&["[data-testid=\"message-list\"]"]),
      assistant_message_selectors: sv(&["[data-message-author-role=\"assistant\"]", "[data-testid*=\"assistant\" i]"]),
      new_chat_selectors: sv(&["button[aria-label*=\"新对话\"]", "button[aria-label*=\"新對話\"]", "button[aria-label*=\"开始旁聊\"]", "button[aria-label*=\"開始旁聊\"]", "button[aria-label*=\"发起旁聊\"]", "button[aria-label*=\"發起旁聊\"]", "button[aria-label*=\"新建旁聊\"]", "button[aria-label*=\"建立旁聊\"]", "button[aria-label*=\"新增旁聊\"]", "button[aria-label*=\"開啟旁聊\"]", "button[aria-label*=\"New side chat\" i]", "button[aria-label*=\"New chat\" i]", "a[aria-label*=\"新對話\"]", "a[aria-label*=\"New chat\" i]", "button[aria-label*=\"新副聊天室\"]", "button[aria-label*=\"新增副聊天室\"]", "button[aria-label*=\"建立副聊天室\"]", "button[aria-label*=\"開始副聊天室\"]", "button[aria-label*=\"開啟副聊天室\"]", "button[title*=\"新副聊天室\"]", "button[title*=\"建立副聊天室\"]", "a[aria-label*=\"新副聊天室\"]", "a[aria-label*=\"建立副聊天室\"]"]),
      new_chat_url: Some("https://muse.ai/".into()),
      thread_url_patterns: sv(&["/c/", "/chat/", "/thread/", "/s/"]),
      transient_status_words: sv(&[
        "正在预热", "预热中", "空闲中", "已连接", "连接中", "正在连接", "仍在发送中", "发送中", "仍在傳送中", "傳送中", "送出中", "正在傳送", "正在送出", "正在發送", "仍在發送中",
        "努力工作中", "工作中", "努力思考中", "检索中", "正在检索", "正在回复", "回复中",
        "正在分析", "分析中", "正在查询", "查询中", "正在处理", "处理中", "正在生成", "生成中",
        "正在准备", "准备中", "搜索中", "正在搜索", "正在搜索网页", "正在联网搜索",
        "Researching channels", "Researching", "Searching", "加载中", "待命中",
      ]),
      chat_api_patterns: sv(&["/api/", "/events", "/chat", "/view"]),
      prefer_enter_submit: false,
      async_agent: true,
    },
    SiteAdapterConfig {
      id: "generic".into(),
      name: "通用适配兜底".into(),
      host_patterns: sv(&["*"]),
      composer_selectors: sv(&["textarea", "[contenteditable=\"true\"]", "[role=\"textbox\"]"]),
      send_button_selectors: sv(&["button[data-testid*=\"send\" i]", "button[aria-label*=\"Send\" i]", "button[aria-label*=\"发送\"]", "button[aria-label*=\"傳送\"]", "button[aria-label*=\"送出\"]", "button[aria-label*=\"發送\"]", "button[type=\"submit\"]"]),
      stop_button_selectors: sv(&["button[aria-label*=\"Stop\" i]", "button[aria-label*=\"停止\"]", "button[data-testid*=\"stop\" i]", "[aria-busy=\"true\"]"]),
      message_list_selectors: sv(&["[data-testid=\"message-list\"]", "[data-testid*=\"chat-messages\" i]"]),
      assistant_message_selectors: sv(&["[data-message-author-role=\"assistant\"]", "[data-role=\"assistant\"]"]),
      new_chat_selectors: sv(&["button[aria-label*=\"New chat\" i]", "button[aria-label*=\"新对话\"]", "button[aria-label*=\"新對話\"]", "button[aria-label*=\"New side chat\" i]", "button[aria-label*=\"新副聊天室\"]", "button[aria-label*=\"建立副聊天室\"]", "a[aria-label*=\"新副聊天室\"]"]),
      new_chat_url: None,
      thread_url_patterns: sv(&["/c/", "/chat/", "/app/", "/s/", "cid="]),
      transient_status_words: vec![],
      chat_api_patterns: sv(&["/api/", "/chat", "/conversation", "/completion", "/stream"]),
      prefer_enter_submit: false,
      async_agent: false,
    },
  ]
}

pub fn merge_site_adapters(overrides: &[SiteAdapterConfig]) -> Vec<SiteAdapterConfig> {
  let mut result = builtin_site_adapters();
  for ov in overrides {
    if let Some(idx) = result.iter().position(|a| a.id == ov.id) {
      result[idx] = ov.clone();
    } else if let Some(g_idx) = result.iter().position(|a| a.id == "generic") {
      result.insert(g_idx, ov.clone());
    } else {
      result.push(ov.clone());
    }
  }
  result
}

pub fn resolve_adapter_for_host(overrides: &[SiteAdapterConfig], host: &str) -> SiteAdapterConfig {
  let h = host.trim().to_lowercase();
  let adapters = merge_site_adapters(overrides);
  for a in &adapters {
    if a.id == "generic" {
      continue;
    }
    for pat in &a.host_patterns {
      let p = pat.trim().to_lowercase();
      if p == "*" {
        return a.clone();
      }
      if let Some(suf) = p.strip_prefix("*.") {
        if h == suf || h.ends_with(&format!(".{suf}")) {
          return a.clone();
        }
      } else if h == p {
        return a.clone();
      }
    }
  }
  adapters
    .into_iter()
    .find(|a| a.id == "generic")
    .unwrap_or_else(|| builtin_site_adapters().remove(1))
}

pub fn create_default_store() -> MuseStoreFile {
  let ts = now_ms();
  MuseStoreFile {
    version: 3,
    accounts: vec![],
    last_active_account_id: None,
    group_chats: vec![],
    external_agents: vec![],
    muse_code_providers: vec![],
    active_muse_code_provider_id: None,
    muse_code_proxy_enabled: false,
    muse_code_proxy_port: 18421,
    mcp_gateway_enabled: false,
    mcp_gateway_port: 18422,
    mcp_gateway_token: String::new(),
    skills: default_skills(ts),
    plugins: default_builtin_plugins(ts),
    quick_prompts: default_quick_prompts(),
    site_adapter_overrides: vec![],
    settings: AppSettings::default(),
  }
}

pub fn load_store(path: &Path) -> MuseStoreFile {
  let Ok(raw) = fs::read_to_string(path) else {
    return create_default_store();
  };
  let Ok(mut parsed) = serde_json::from_str::<MuseStoreFile>(&raw) else {
    return create_default_store();
  };
  parsed.plugins = ensure_builtin_plugins(parsed.plugins);
  if parsed.skills.is_empty() {
    parsed.skills = default_skills(now_ms());
  } else {
    migrate_legacy_builtin_skills(&mut parsed.skills);
    migrate_half_translated_builtin_skills(&mut parsed.skills);
  }
  migrate_legacy_group_templates(&mut parsed.group_chats);
  if parsed.quick_prompts.is_empty() {
    parsed.quick_prompts = default_quick_prompts();
  } else {
    migrate_legacy_quick_prompts(&mut parsed.quick_prompts);
  }
  if let Some(pl) = parsed.plugins.iter_mut().find(|p| p.id == "builtin-auto-approve") {
    pl.enabled = parsed.settings.auto_approve;
  }
  parsed.settings.relay_vault.normalize();
  parsed
}

pub fn save_store_atomic(store: &MuseStoreFile, path: &Path) {
  if let Some(dir) = path.parent() {
    let _ = fs::create_dir_all(dir);
  }
  let Ok(json) = serde_json::to_string_pretty(store) else {
    return;
  };
  let tmp = path.with_extension(format!("tmp.{}", uuid::Uuid::new_v4()));
  if fs::write(&tmp, json).is_ok() {
    if fs::rename(&tmp, path).is_err() {
      let _ = fs::copy(&tmp, path);
      let _ = fs::remove_file(&tmp);
    }
  }
}

#[cfg(test)]
mod quick_prompt_migration_tests {
  use super::*;

  fn qp(id: &str, label: &str, content: &str) -> QuickPromptRecord {
    QuickPromptRecord {
      id: id.into(),
      label: label.into(),
      content: content.into(),
    }
  }

  #[test]
  fn legacy_defaults_become_indonesian() {
    let mut prompts = vec![
      qp("qp-summary", "总结要点", "请将上述内容提炼为 3~5 条核心结论，并列出下一步行动项："),
      qp("qp-verify", "核查来源", "请逐条核查上述结论中的关键事实与数据来源，标出不确定项："),
      qp("qp-table", "转成表格", "请把上述信息整理为结构化 Markdown 对比表格，突出差异与结论："),
      qp("qp-continue", "继续深入", "请顺着当前思路继续展开细节，补充可执行方案与潜在风险："),
    ];
    migrate_legacy_quick_prompts(&mut prompts);
    let labels: Vec<&str> = prompts.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Ringkasan Poin", "Cek Sumber", "Jadi Tabel", "Lanjut Mendalam"]);
    assert!(prompts.iter().all(|p| !p.content.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))));
  }

  #[test]
  fn custom_and_edited_prompts_untouched() {
    let mut prompts = vec![
      qp("qp-custom-1", "Prompt Saya", "Isi kustom Chen"),
      // Bawaan lama yang sudah diedit pengguna: label sama, isi beda.
      qp("qp-summary", "总结要点", "Isi hasil editan sendiri"),
    ];
    migrate_legacy_quick_prompts(&mut prompts);
    assert_eq!(prompts[0].label, "Prompt Saya");
    assert_eq!(prompts[0].content, "Isi kustom Chen");
    assert_eq!(prompts[1].label, "总结要点");
    assert_eq!(prompts[1].content, "Isi hasil editan sendiri");
  }
}

#[cfg(test)]
mod builtin_migration_tests {
  use super::*;

  fn legacy_skill(id: &str, slug: &str, name: &str, desc: &str, cat: &str, content: &str) -> SkillRecord {
    SkillRecord {
      id: id.into(),
      name: name.into(),
      slug: slug.into(),
      description: desc.into(),
      category: cat.into(),
      content: content.into(),
      enabled: false,
      scope: "global".into(),
      source_path: None,
      plugin_id: None,
      updated_at_ms: 1,
    }
  }

  #[test]
  fn legacy_builtin_skills_become_indonesian_status_kept() {
    let mut skills = vec![
      legacy_skill("skill-research-brief", "research-brief", "深度调研简报", "先给结论，再按事实、数据来源、竞品对比、风险与建议分节输出。", "调研分析", "# 深度调研简报规范\n- 开篇先给出 3 句以内的核心结论。\n- 区分【已核实事实】与【合理推断】，关键结论标注来源或依据。\n- 至少列出 2 条反面观点或潜在风险。\n- 结尾附带可执行的下一步行动清单。"),
      legacy_skill("skill-concise-cn", "concise-cn", "精炼中文表达", "去除空话与客套，直击要点，优先使用短句与结构化列表。", "写作排版", "# 精炼表达约束\n- 禁止开场寒暄和复述问题。\n- 优先用编号列表与 Markdown 表格表达复杂信息。\n- 若问题存在关键前提缺失，先给最优默认答案，再补充 1~2 个澄清问题。"),
      // Skill kustom Kit: tidak boleh disentuh.
      legacy_skill("skill-kit", "kit", "Kit — Chen", "Preset cara kerja Kit", "Kit", "Isi kustom"),
      // Bawaan lama yang sudah diedit: tidak boleh disentuh.
      legacy_skill("skill-code-reviewer", "code-reviewer", "严格代码评审", "按 P0/P1/P2 优先级定位安全漏洞、并发竞态与边界缺陷并给出最小修复补丁。", "研发工程", "Isi editan sendiri"),
    ];
    migrate_legacy_builtin_skills(&mut skills);
    assert_eq!(skills[0].name, "Brief Riset Mendalam");
    assert!(!skills[0].enabled, "status enabled pengguna dipertahankan");
    assert_eq!(skills[1].id, "skill-concise-id");
    assert_eq!(skills[1].slug, "concise-id");
    assert_eq!(skills[1].name, "Bahasa Indonesia Ringkas");
    assert_eq!(skills[2].name, "Kit — Chen");
    assert_eq!(skills[2].content, "Isi kustom");
    assert_eq!(skills[3].name, "严格代码评审");
    assert_eq!(skills[3].content, "Isi editan sendiri");
  }

  #[test]
  fn legacy_builtin_plugins_become_indonesian_status_kept() {
    let mut existing = default_builtin_plugins(1);
    // Simulasikan store lama Mandarin + status pilihan pengguna.
    for pl in existing.iter_mut() {
      match pl.id.as_str() {
        "builtin-auto-approve" => {
          pl.name = "Muse 自动授权确认守护".into();
          pl.description = "监听 Muse 工具/网页操作授权弹窗，自动点击「单次允许」；遇到删除、支付、登出等高危操作自动跳过。".into();
          pl.enabled = false;
        }
        "builtin-custom-theme-css" => {
          pl.name = "Muse 页面布局与样式增强".into();
          pl.description = "向 Muse 页面安全注入自定义 CSS（如宽屏对话、紧凑排版、隐藏冗余横幅等）。".into();
          pl.custom_css = Some("/* Muse 宽屏阅读增强 */\nmain [class*='max-w-'] { max-width: 1080px !important; }".into());
          pl.enabled = true; // CSS layout dinyalakan pengguna
        }
        "builtin-quick-skill-palette" => {
          pl.name = "页内 Skill 快捷指令 (/slash)".into();
          pl.description = "在 Muse 对话框中输入 / 触发全局 Skill 与插件快捷指令补全，一键展开技能模板，并支持顶栏快捷注入。".into();
          pl.slash_commands = Some(vec![PluginSlashCommand {
            command: "summary".into(),
            title: "总结要点".into(),
            description: "将当前内容提炼为 3-5 条核心结论".into(),
            template: "请将以下内容提炼为 3~5 条核心结论，并列出待办事项：\n\n{{input}}".into(),
          }]);
        }
        _ => {}
      }
    }
    let out = ensure_builtin_plugins(existing);
    let by_id = |id: &str| out.iter().find(|p| p.id == id).unwrap();
    assert_eq!(by_id("builtin-auto-approve").name, "Penjaga Auto-Approve Muse");
    assert!(!by_id("builtin-auto-approve").enabled);
    assert_eq!(by_id("builtin-custom-theme-css").name, "Peningkatan Layout & Gaya Halaman Muse");
    assert!(by_id("builtin-custom-theme-css").enabled, "CSS layout tetap nyala");
    assert!(by_id("builtin-custom-theme-css").custom_css.as_deref().unwrap().contains("Baca lebar"));
    let cmds = by_id("builtin-quick-skill-palette").slash_commands.as_ref().unwrap();
    assert_eq!(cmds[0].title, "Ringkasan Poin");
  }
}

#[cfg(test)]
mod group_template_migration_tests {
  use super::*;

  fn group(name: &str, ctx: &str, role: &str) -> GroupChatRecord {
    GroupChatRecord {
      id: "g1".into(),
      name: name.into(),
      members: vec![],
      created_at_ms: 1,
      messages: vec![GroupChatMessage {
        id: "m1".into(),
        role: "user".into(),
        sender: None,
        sender_name: "我".into(),
        content: "Isi pesan pengguna".into(),
        created_at_ms: 1,
        status: "done".into(),
        targets: vec![],
        error: None,
        stage_label: Some("托管讨论 2/3 轮".into()),
        hop_depth: 0,
        auto_routed_channel: None,
        attachments: vec![],
        quote: None,
      }],
      shared_context: ctx.into(),
      shared_skills: vec![],
      member_roles: vec![GroupMemberRole {
        member: MemberKey { kind: "account".into(), id: "a1".into() },
        role: role.into(),
      }],
      workflow_mode: "review".into(),
      max_relay_hops: 2,
      thread_bindings: HashMap::new(),
    }
  }

  #[test]
  fn legacy_group_template_becomes_indonesian() {
    let mut groups = vec![group(
      "代码评审团",
      "评审原则：只输出基于代码证据的实锤问题，按 P1/P2/P3 分级，每条包含具体位置、复现场景与最小修复方案，不写空泛建议。",
      "安全审计专家（专注鉴权、注入、SSRF、并发竞态与边界漏洞）",
    )];
    migrate_legacy_group_templates(&mut groups);
    assert_eq!(groups[0].name, "Tim Review Kode");
    assert!(groups[0].shared_context.starts_with("Prinsip review:"));
    assert!(groups[0].member_roles[0].role.starts_with("Ahli audit keamanan"));
    assert_eq!(groups[0].messages[0].sender_name, "Saya");
    assert_eq!(groups[0].messages[0].stage_label.as_deref(), Some("Diskusi terkelola 2/3 ronde"));
    assert_eq!(groups[0].messages[0].content, "Isi pesan pengguna");
  }

  #[test]
  fn custom_group_untouched() {
    let mut groups = vec![group("Grup Saya", "Konteks kustom", "Peran kustom")];
    migrate_legacy_group_templates(&mut groups);
    assert_eq!(groups[0].name, "Grup Saya");
    assert_eq!(groups[0].shared_context, "Konteks kustom");
    assert_eq!(groups[0].member_roles[0].role, "Peran kustom");
  }

  #[test]
  fn legacy_stage_labels() {
    assert_eq!(migrate_legacy_stage_label("指挥官派活"), "Pembagian tugas commander");
    assert_eq!(migrate_legacy_stage_label("A2A 接力 #2"), "Relay A2A #2");
    assert_eq!(migrate_legacy_stage_label("Label kustom"), "Label kustom");
  }
}
