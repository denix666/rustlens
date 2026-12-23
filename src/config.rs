use egui::Context;
use serde::{Deserialize, Serialize};
use std::{fs::{self, OpenOptions}, path::PathBuf};
use std::io::Write;
use crate::ui::AiProvider;
use crate::ui::workloads::{
    ClusterRoleBindingColumn, ClusterRoleColumn, ConfigMapColumn, CronJobColumn, DaemonSetColumn,
    DeploymentColumn, EndpointColumn, EventColumn, HelmReleaseColumn, IngressColumn, JobColumn,
    LeaseColumn, NamespaceColumn, NetworkPolicyColumn, NodeColumn, PdbColumn, PvColumn, PvcColumn,
    ReplicaSetColumn, RoleBindingColumn, RoleColumn, SecretColumn, ServiceAccountColumn,
    ServiceColumn, StatefulSetColumn, StorageClassColumn,
};

#[derive(Deserialize, Serialize, Clone)]
pub struct AppOptions {
    pub last_window_pos_x: f32,
    pub last_window_pos_y: f32,
    pub last_width: f32,
    pub last_height: f32,
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize, Serialize, Clone, Copy)]
pub enum PodSortBy {
    Name,
    Namespace,
    Status,
    Containers,
    #[default]
    Age,
    Restarts,
    ControlledBy,
    QoS,
    Node,
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(default)]
pub struct TableSort<C> {
    pub column: C,
    pub ascending: bool,
}

impl<C: PartialEq> TableSort<C> {
    pub fn select(&mut self, column: C) {
        self.ascending = self.column != column || !self.ascending;
        self.column = column;
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct SortPreferences {
    pub nodes: TableSort<NodeColumn>,
    pub pods: TableSort<PodSortBy>,
    pub pvs: TableSort<PvColumn>,
    pub pvcs: TableSort<PvcColumn>,
    pub namespaces: TableSort<NamespaceColumn>,
    pub deployments: TableSort<DeploymentColumn>,
    pub statefulsets: TableSort<StatefulSetColumn>,
    pub daemonsets: TableSort<DaemonSetColumn>,
    pub replicasets: TableSort<ReplicaSetColumn>,
    pub jobs: TableSort<JobColumn>,
    pub cronjobs: TableSort<CronJobColumn>,
    pub storage_classes: TableSort<StorageClassColumn>,
    pub events: TableSort<EventColumn>,
    pub service_accounts: TableSort<ServiceAccountColumn>,
    pub helm_releases: TableSort<HelmReleaseColumn>,
    pub roles: TableSort<RoleColumn>,
    pub cluster_roles: TableSort<ClusterRoleColumn>,
    pub role_bindings: TableSort<RoleBindingColumn>,
    pub cluster_role_bindings: TableSort<ClusterRoleBindingColumn>,
    pub configmaps: TableSort<ConfigMapColumn>,
    pub secrets: TableSort<SecretColumn>,
    pub pod_disruption_budgets: TableSort<PdbColumn>,
    pub leases: TableSort<LeaseColumn>,
    pub services: TableSort<ServiceColumn>,
    pub endpoints: TableSort<EndpointColumn>,
    pub ingresses: TableSort<IngressColumn>,
    pub network_policies: TableSort<NetworkPolicyColumn>,
}

impl Default for SortPreferences {
    fn default() -> Self {
        Self {
            nodes: TableSort {
                column: NodeColumn::Name,
                ascending: true,
            },
            pods: TableSort::default(),
            pvs: TableSort::default(),
            pvcs: TableSort::default(),
            namespaces: TableSort::default(),
            deployments: TableSort::default(),
            statefulsets: TableSort::default(),
            daemonsets: TableSort::default(),
            replicasets: TableSort::default(),
            jobs: TableSort::default(),
            cronjobs: TableSort::default(),
            storage_classes: TableSort::default(),
            events: TableSort::default(),
            service_accounts: TableSort::default(),
            helm_releases: TableSort::default(),
            roles: TableSort::default(),
            cluster_roles: TableSort::default(),
            role_bindings: TableSort::default(),
            cluster_role_bindings: TableSort::default(),
            configmaps: TableSort::default(),
            secrets: TableSort::default(),
            pod_disruption_budgets: TableSort::default(),
            leases: TableSort::default(),
            services: TableSort::default(),
            endpoints: TableSort::default(),
            ingresses: TableSort::default(),
            network_policies: TableSort::default(),
        }
    }
}

// Older configs stored five tables as pairs of flat keys alongside the other sections.
fn read_sort_preferences<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<SortPreferences, D::Error> {
    let mut tables = toml::Table::deserialize(deserializer)?;
    for (prefix, section) in [
        ("nodes", "nodes"),
        ("pods", "pods"),
        ("pvs", "pvs"),
        ("pvcs", "pvcs"),
        ("namespace", "namespaces"),
    ] {
        let column = tables.remove(&format!("{prefix}_sort_by"));
        let ascending = tables.remove(&format!("{prefix}_sort_asc"));
        if tables.contains_key(section) || (column.is_none() && ascending.is_none()) {
            continue;
        }
        let mut entry = toml::Table::new();
        if let Some(column) = column {
            entry.insert("column".into(), column);
        }
        entry.insert(
            "ascending".into(),
            ascending.unwrap_or_else(|| (section == "nodes").into()),
        );
        tables.insert(section.into(), toml::Value::Table(entry));
    }
    tables.try_into().map_err(serde::de::Error::custom)
}

#[derive(Deserialize, Serialize, Clone)]
pub struct AiSettings {
    pub selected_ai_provider: AiProvider,
    pub gemini_api_url: String,
    pub gemini_api_key: String,
    pub amazon_bedrock_model_id: String,
    pub amazon_bedrock_region: String,
    pub mcp_server_url: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct AppConfig {
    pub options: AppOptions,
    #[serde(default, deserialize_with = "read_sort_preferences")]
    pub sort_preferences: SortPreferences,
    pub ai_settings: AiSettings,
}

pub fn app_root_path() -> PathBuf {
    let mut app_root_path = match home::home_dir() {
        Some(path) => path,
        None => panic!("Impossible to get your home dir!"),
    };
    app_root_path.push(crate::CONFIG_DIR);
    app_root_path
}

pub fn write_config_to_file(app_config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let mut config_file_path = app_root_path();
    config_file_path.push(crate::MAIN_CONFIG_FILE_NAME);

    if let Some(parent) = config_file_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let toml_string = toml::to_string(app_config)?;

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&config_file_path)?;

    file.write_all(toml_string.as_bytes())?;
    file.flush()?;

    Ok(())
}

pub fn read_app_config_from_file() -> AppConfig {
    let mut config_file_path = app_root_path();
    config_file_path.push(crate::MAIN_CONFIG_FILE_NAME);

    if let Ok(contents) = fs::read_to_string(config_file_path)
        && let Ok(config) = toml::from_str(&contents) {
        return config;
    }

    let new_config = AppConfig {
        options: AppOptions {
            last_window_pos_x: 20.0,
            last_window_pos_y: 10.0,
            last_width: 1600.0,
            last_height: 800.0,
        },
        sort_preferences: SortPreferences::default(),
        ai_settings: AiSettings {
            selected_ai_provider: AiProvider::Gemini,
            gemini_api_url: "".to_string(),
            gemini_api_key: "".to_string(),
            amazon_bedrock_model_id: "".to_string(),
            amazon_bedrock_region: "".to_string(),
            mcp_server_url: "".to_string(),
        },
    };

    write_config_to_file(&new_config).unwrap();
    new_config
}

pub fn window_moved_or_resized(ctx: &Context, app_config: &mut AppConfig) -> bool {
    let mut changed = false;

    let size_x = ctx.viewport_rect().width();
    let size_y = ctx.viewport_rect().height();

    ctx.input(|i| {
        if let Some(rect) = i.viewport().outer_rect {
            let pos_x = rect.min.x;
            let pos_y = rect.min.y;

            if app_config.options.last_window_pos_x != pos_x {
                app_config.options.last_window_pos_x = pos_x;
                changed = true;
            }

            if app_config.options.last_window_pos_y != pos_y {
                app_config.options.last_window_pos_y = pos_y;
                changed = true;
            }

            if app_config.options.last_width != size_x {
                app_config.options.last_width = size_x;
                changed = true;
            }

            if app_config.options.last_height != size_y {
                app_config.options.last_height = size_y;
                changed = true;
            }
        }
    });

    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED_CONFIG: &str = r#"
        [options]
        last_window_pos_x = 15.0
        last_window_pos_y = 30.0
        last_width = 1250.0
        last_height = 740.0

        [sort_preferences]
        nodes_sort_by = "Cpu"
        nodes_sort_asc = false
        pods_sort_by = "Restarts"
        pods_sort_asc = true
        pvs_sort_by = "Capacity"
        pvs_sort_asc = true
        pvcs_sort_by = "Size"
        pvcs_sort_asc = true
        namespace_sort_by = "Labels"
        namespace_sort_asc = true

        [sort_preferences.events]
        column = "Reason"
        ascending = true

        [ai_settings]
        selected_ai_provider = "AmazonBedrock"
        gemini_api_url = ""
        gemini_api_key = ""
        amazon_bedrock_model_id = ""
        amazon_bedrock_region = "eu-west-1"
        mcp_server_url = ""
    "#;

    #[test]
    fn mixed_config_round_trips_as_uniform_sections() {
        let config: AppConfig = toml::from_str(MIXED_CONFIG).unwrap();
        let saved = toml::to_string(&config).unwrap();
        let document: toml::Table = toml::from_str(&saved).unwrap();
        let sections = document["sort_preferences"].as_table().unwrap();
        assert_eq!(sections.len(), 27);
        for (key, value) in sections {
            let table = value.as_table().unwrap();
            assert_eq!(table.len(), 2, "{key}");
            assert!(table["column"].is_str(), "{key}");
            assert!(table["ascending"].is_bool(), "{key}");
        }
        for (key, column, ascending) in [
            ("nodes", "Cpu", false),
            ("pods", "Restarts", true),
            ("pvs", "Capacity", true),
            ("pvcs", "Size", true),
            ("namespaces", "Labels", true),
            ("events", "Reason", true),
        ] {
            assert!(saved.contains(&format!("[sort_preferences.{key}]")));
            assert_eq!(sections[key]["column"].as_str(), Some(column));
            assert_eq!(sections[key]["ascending"].as_bool(), Some(ascending));
        }
        let reloaded: AppConfig = toml::from_str(&saved).unwrap();
        assert_eq!(reloaded.options.last_width, 1250.0);
        assert_eq!(reloaded.ai_settings.amazon_bedrock_region, "eu-west-1");
        assert_eq!(toml::to_string(&reloaded).unwrap(), saved);
    }

    #[test]
    fn explicit_section_takes_precedence_over_flat_keys() {
        let input = format!("{MIXED_CONFIG}\n[sort_preferences.pods]\ncolumn = 'Node'\nascending = false");
        let config: AppConfig = toml::from_str(&input).unwrap();
        assert_eq!(config.sort_preferences.pods.column, PodSortBy::Node);
        assert!(!config.sort_preferences.pods.ascending);
    }
}
