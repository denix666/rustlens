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

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, Clone, Copy)]
pub enum PodSortBy {
    Name,
    Namespace,
    Status,
    Containers,
    Age,
    Restarts,
    ControlledBy,
    QoS,
    Node,
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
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
    pub nodes_sort_by: NodeColumn,
    pub nodes_sort_asc: bool,
    pub pods_sort_by: PodSortBy,
    pub pods_sort_asc: bool,
    pub pvs_sort_by: PvColumn,
    pub pvs_sort_asc: bool,
    pub pvcs_sort_by: PvcColumn,
    pub pvcs_sort_asc: bool,
    pub namespace_sort_by: NamespaceColumn,
    pub namespace_sort_asc: bool,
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
            nodes_sort_by: NodeColumn::Name,
            nodes_sort_asc: true,
            pods_sort_by: PodSortBy::Age,
            pods_sort_asc: false,
            pvs_sort_by: PvColumn::Age,
            pvs_sort_asc: false,
            pvcs_sort_by: PvcColumn::Age,
            pvcs_sort_asc: false,
            namespace_sort_by: NamespaceColumn::Name,
            namespace_sort_asc: false,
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

impl SortPreferences {
    pub fn select_pod_sort(&mut self, column: PodSortBy) {
        self.pods_sort_asc = self.pods_sort_by != column || !self.pods_sort_asc;
        self.pods_sort_by = column;
    }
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
