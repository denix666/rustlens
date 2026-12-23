use crate::config::TableSort;
use crate::functions::HelmReleaseItem;
use crate::watchers::{
    ClusterRoleBindingItem, ClusterRoleItem, ConfigMapItem, CronJobItem, DaemonSetItem,
    DeploymentItem, EndpointItem, EventItem, IngressItem, JobItem, LeaseItem, NamespaceItem,
    NetworkPolicyItem, NodeItem, PodDisruptionBudgetItem, PvItem, PvcItem, ReplicaSetItem,
    RoleBindingItem, RoleItem, SecretItem, ServiceAccountItem, ServiceItem, StatefulSetItem,
    StorageClassItem,
};
use egui::{CursorIcon, Label, Sense, Ui};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

mod compare;
pub use compare::node_pressure;

pub(super) fn sort_headers<C: Copy + Eq>(
    ui: &mut Ui,
    headers: &[(C, &str)],
    selected: C,
    ascending: bool,
) -> Option<C> {
    let mut clicked = None;
    for &(column, title) in headers {
        let label = if column == selected {
            let arrow = if ascending { "↑" } else { "↓" };
            Label::new(format!("{title} {arrow}"))
        } else {
            Label::new(title)
        };
        if ui
            .add(label.sense(Sense::click()))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            clicked = Some(column);
        }
    }
    ui.label("Actions");
    ui.end_row();
    clicked
}

pub trait ResourceRow {
    type Column: Copy + Eq + 'static;
    const HEADERS: &'static [(Self::Column, &'static str)];
    fn compare(&self, other: &Self, sort: TableSort<Self::Column>) -> Ordering;
}

macro_rules! compare_column {
    ($a:expr, $b:expr, $cmp:ident($field:ident)) => {
        compare::$cmp(&$a.$field, &$b.$field)
    };
    ($a:expr, $b:expr, $cmp:ident()) => {
        compare::$cmp($a, $b)
    };
    ($a:expr, $b:expr, $($field:ident),+) => {
        ($(&$a.$field,)+).cmp(&($(&$b.$field,)+))
    };
}

// Keep each table's persisted column names, labels and typed sort keys together.
macro_rules! resource_table {
    ($row:ty, $column:ident, $default:ident, [$($tie:ident),+],
        $($variant:ident => ($title:literal, $($key:tt)+)),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $column {
            $($variant,)+
        }

        impl Default for $column {
            fn default() -> Self { Self::$default }
        }

        impl ResourceRow for $row {
            type Column = $column;
            const HEADERS: &'static [($column, &'static str)] = &[
                $(($column::$variant, $title),)+
            ];

            fn compare(&self, other: &Self, sort: TableSort<$column>) -> Ordering {
                let order = match sort.column {
                    $($column::$variant => compare_column!(self, other, $($key)+),)+
                };
                let order = if sort.ascending { order } else { order.reverse() };
                order$(.then_with(|| self.$tie.cmp(&other.$tie)))+
            }
        }
    };
}

macro_rules! workload_table {
    ($row:ty, $column:ident, $($fields:tt)*) => {
        resource_table!($row, $column, Age, [name, namespace],
            Name => ("Name", name),
            Namespace => ("Namespace", namespace),
            $($fields)*
            Age => ("Age", creation_timestamp),
        );
    };
}

workload_table!(DeploymentItem, DeploymentColumn,
    Ready => ("Ready", ready_replicas, replicas),
    Desired => ("Desired", replicas),
    UpToDate => ("Up-to-date", updated_replicas),
    Available => ("Available", available_replicas),
);
workload_table!(StatefulSetItem, StatefulSetColumn,
    Ready => ("Ready", ready_replicas, replicas),
    ServiceName => ("Service name", service_name),
);
workload_table!(DaemonSetItem, DaemonSetColumn,
    Desired => ("Desired", desired),
    Current => ("Current", current),
    Ready => ("Ready", ready),
);
workload_table!(ReplicaSetItem, ReplicaSetColumn,
    Desired => ("Desired", desired),
    Current => ("Current", current),
    Ready => ("Ready", ready),
);
workload_table!(JobItem, JobColumn,
    Completions => ("Completions", completions),
    Conditions => ("Conditions", condition),
);
workload_table!(CronJobItem, CronJobColumn,
    Schedule => ("Schedule", schedule),
    Suspend => ("Suspend", suspend),
    Active => ("Active", active),
    LastSchedule => ("Last schedule", last_schedule),
);

workload_table!(PvcItem, PvcColumn,
    StorageClass => ("StorageClass", storage_class),
    Volume => ("Volume", volume_name),
    Size => ("Size", size_key),
    Status => ("Status", status),
);
resource_table!(PvItem, PvColumn, Age, [name],
    Name => ("Name", name),
    StorageClass => ("Storage class", storage_class),
    Capacity => ("Capacity", capacity_key),
    Claim => ("Claim", claim),
    ReclaimPolicy => ("Reclaim policy", reclaim_policy),
    Status => ("Status", status),
    Age => ("Age", creation_timestamp),
);
resource_table!(StorageClassItem, StorageClassColumn, Age, [name],
    Name => ("Name", name),
    Provisioner => ("Provisioner", provisioner),
    ReclaimPolicy => ("Reclaim policy", reclaim_policy),
    VolumeBindingMode => ("Volume binding mode", volume_binding_mode),
    DefaultClass => ("Default class", is_default),
    Age => ("Age", creation_timestamp),
);
resource_table!(EventItem, EventColumn, Time, [name, namespace],
    Time => ("Time", timestamp),
    Type => ("Type", event_type),
    Age => ("Age", creation_timestamp),
    Namespace => ("Namespace", namespace),
    Reason => ("Reason", reason),
    Count => ("Count", count),
    Object => ("Object", involved_object),
    Message => ("Message", message),
);
resource_table!(NamespaceItem, NamespaceColumn, Name, [name],
    Name => ("Name", name),
    Phase => ("Phase", phase),
    Labels => ("Labels", labels),
    Age => ("Age", creation_timestamp),
);

resource_table!(NodeItem, NodeColumn, Name, [name],
    Name => ("Name", name),
    Cpu => ("CPU", usage(cpu_percent)),
    Memory => ("Memory", usage(mem_percent)),
    Storage => ("Storage", usage(storage_percent)),
    Taints => ("Taints", taint_count(taints)),
    Labels => ("Labels", label_count(labels)),
    Version => ("Version", numeric_text(version)),
    Role => ("Role", roles),
    Age => ("Age", creation_timestamp),
    Status => ("Status", node_status()),
);
workload_table!(ServiceAccountItem, ServiceAccountColumn,);
workload_table!(RoleItem, RoleColumn,);
workload_table!(RoleBindingItem, RoleBindingColumn,);
resource_table!(ClusterRoleItem, ClusterRoleColumn, Age, [name],
    Name => ("Name", name),
    Age => ("Age", creation_timestamp),
);
resource_table!(ClusterRoleBindingItem, ClusterRoleBindingColumn, Age, [name],
    Name => ("Name", name),
    Age => ("Age", creation_timestamp),
);
resource_table!(HelmReleaseItem, HelmReleaseColumn, Age, [release_name, namespace, revision],
    Name => ("Name", release_name),
    Chart => ("Chart", chart_name),
    Version => ("Version", numeric_text(chart_version)),
    Revision => ("Revision", revision),
    Namespace => ("Namespace", namespace),
    Age => ("Age", creation_timestamp),
);
resource_table!(ConfigMapItem, ConfigMapColumn, Age, [name, namespace],
    Name => ("Name", name),
    Namespace => ("Namespace", namespace),
    Type => ("Type", type_),
    Age => ("Age", creation_timestamp),
    Keys => ("Keys", keys),
);
workload_table!(SecretItem, SecretColumn,
    Type => ("Type", secret_type),
);
workload_table!(PodDisruptionBudgetItem, PdbColumn,
    MinAvailable => ("Min available", numeric_text(min_available)),
    MaxUnavailable => ("Max unavailable", numeric_text(max_unavailable)),
    Healthy => ("Current/Desired healthy", current_healthy, desired_healthy),
    AllowedDisruptions => ("Allowed disruptions", allowed_disruptions),
);
workload_table!(LeaseItem, LeaseColumn,
    Holder => ("Holder", holder),
);
resource_table!(ServiceItem, ServiceColumn, Age, [name, namespace],
    Name => ("Name", name),
    Namespace => ("Namespace", namespace),
    Type => ("Type", svc_type),
    ClusterIp => ("Cluster IP", addresses(cluster_ip)),
    ExternalIp => ("External IP", addresses(external_ip)),
    Status => ("Status", status),
    Age => ("Age", creation_timestamp),
    Ports => ("Ports", ports(ports)),
);
workload_table!(EndpointItem, EndpointColumn,
    Addresses => ("Addresses", addresses(addresses)),
    Ports => ("Ports", ports(ports)),
);
workload_table!(IngressItem, IngressColumn,
    Host => ("Host", host),
    Paths => ("Paths", paths),
    Service => ("Service", service),
    Tls => ("Tls", tls),
);
workload_table!(NetworkPolicyItem, NetworkPolicyColumn,
    PodSelector => ("Pod selector", pod_selector),
    Types => ("Types", policy_types),
);

pub fn show_resource_headers<T: ResourceRow>(
    ui: &mut Ui,
    sort: &mut TableSort<T::Column>,
    rows: &mut [T],
) -> bool {
    let clicked = sort_headers(ui, T::HEADERS, sort.column, sort.ascending);
    if let Some(column) = clicked {
        sort.select(column);
    }
    rows.sort_by(|a, b| a.compare(b, *sort));
    clicked.is_some()
}

// Older tables persist the column and direction as separate TOML keys.
pub fn show_flat_sort_headers<T: ResourceRow>(
    ui: &mut Ui,
    column: &mut T::Column,
    ascending: &mut bool,
    rows: &mut [T],
) -> bool {
    let mut sort = TableSort {
        column: *column,
        ascending: *ascending,
    };
    let changed = show_resource_headers(ui, &mut sort, rows);
    *column = sort.column;
    *ascending = sort.ascending;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PodSortBy, SortPreferences};

    #[test]
    fn nodes_keep_existing_order_and_new_tables_have_independent_preferences() {
        let mut sort: SortPreferences = toml::from_str(
            "nodes_sort_by = 'Age'\nnodes_sort_asc = true\n[events]\ncolumn = 'Reason'\nascending = false",
        )
        .unwrap();
        assert_eq!(sort.nodes_sort_by, NodeColumn::Age);
        assert!(sort.nodes_sort_asc);
        let defaults = toml::Value::try_from(&sort).unwrap();
        for key in [
            "service_accounts",
            "helm_releases",
            "roles",
            "cluster_roles",
            "role_bindings",
            "cluster_role_bindings",
            "configmaps",
            "secrets",
            "pod_disruption_budgets",
            "leases",
            "services",
            "endpoints",
            "ingresses",
            "network_policies",
        ] {
            assert_eq!(defaults[key]["column"].as_str(), Some("Age"), "{key}");
            assert_eq!(defaults[key]["ascending"].as_bool(), Some(false), "{key}");
        }
        sort.nodes_sort_by = NodeColumn::Memory;
        sort.network_policies
            .select(NetworkPolicyColumn::PodSelector);
        sort.pod_disruption_budgets.select(PdbColumn::Healthy);
        sort.pod_disruption_budgets.select(PdbColumn::Healthy);
        sort.services.select(ServiceColumn::Ports);
        let saved: SortPreferences = toml::from_str(&toml::to_string(&sort).unwrap()).unwrap();
        assert_eq!(saved.nodes_sort_by, NodeColumn::Memory);
        assert!(saved.nodes_sort_asc);
        assert_eq!(saved.events.column, EventColumn::Reason);
        assert_eq!(saved.network_policies, sort.network_policies);
        assert!(saved.network_policies.ascending);
        assert_eq!(saved.pod_disruption_budgets, sort.pod_disruption_budgets);
        assert!(!saved.pod_disruption_budgets.ascending);
        assert_eq!(saved.services, sort.services);
        assert_eq!(saved.endpoints.column, EndpointColumn::Age);
    }

    #[test]
    fn nodes_use_percentages_and_displayed_counts() {
        let mut rows = [
            NodeItem {
                name: "a".into(),
                cpu_used: Some(1.0),
                cpu_percent: Some(75.5),
                labels: vec!["a".into(), "b".into()],
                ..Default::default()
            },
            NodeItem {
                name: "b".into(),
                cpu_used: Some(4.0),
                cpu_percent: Some(10.0),
                labels: vec!["z".into()],
                ..Default::default()
            },
            NodeItem {
                name: "c".into(),
                ..Default::default()
            },
        ];
        let mut sort = TableSort::default();
        sort.select(NodeColumn::Cpu);
        sort.select(NodeColumn::Cpu);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows.each_ref().map(|r| r.name.as_str()), ["a", "b", "c"]);
        sort.select(NodeColumn::Labels);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows.each_ref().map(|r| r.name.as_str()), ["c", "b", "a"]);
    }

    #[test]
    fn compare_network_values_and_numeric_text_by_value() {
        assert!(compare::addresses("10.0.0.2", "10.0.0.10").is_lt());
        assert!(compare::addresses("::1, 2001:db8::f", "::1, 2001:db8::10").is_lt());
        assert!(compare::ports("80/TCP➡8080", "443/TCP➡https").is_lt());
        assert!(compare::ports("web:80", "admin:443").is_lt());
        assert!(compare::numeric_text(&Some("v1.9.0".into()), &Some("v1.10.0".into())).is_lt());
        assert!(compare::numeric_text(&Some("5%".into()), &Some("25%".into())).is_lt());
    }

    #[test]
    fn old_preferences_default_to_newest_first_and_save_each_table_independently() {
        let mut sort: SortPreferences = toml::from_str(
            r#"
            nodes_sort_by = "Name"
            nodes_sort_asc = true
            pods_sort_by = "Restarts"
            pods_sort_asc = true
            pvs_sort_by = "Name"
            pvs_sort_asc = true
            pvcs_sort_by = "Age"
            pvcs_sort_asc = false
            namespace_sort_by = "Name"
            namespace_sort_asc = false
            "#,
        )
        .unwrap();
        assert_eq!(sort.deployments.column, DeploymentColumn::Age);
        assert!(!sort.deployments.ascending);
        assert_eq!(sort.statefulsets.column, StatefulSetColumn::Age);
        assert_eq!(sort.daemonsets.column, DaemonSetColumn::Age);
        assert_eq!(sort.replicasets.column, ReplicaSetColumn::Age);
        assert_eq!(sort.jobs.column, JobColumn::Age);
        assert_eq!(sort.cronjobs.column, CronJobColumn::Age);
        assert_eq!(sort.pvs_sort_by, PvColumn::Name);
        assert!(sort.pvs_sort_asc);
        assert_eq!(sort.pvcs_sort_by, PvcColumn::Age);
        assert_eq!(sort.namespace_sort_by, NamespaceColumn::Name);
        assert_eq!(sort.storage_classes.column, StorageClassColumn::Age);
        assert!(!sort.storage_classes.ascending);
        assert_eq!(sort.events.column, EventColumn::Time);
        assert!(!sort.events.ascending);

        sort.deployments.select(DeploymentColumn::UpToDate);
        sort.statefulsets.select(StatefulSetColumn::ServiceName);
        sort.daemonsets.select(DaemonSetColumn::Desired);
        sort.replicasets.select(ReplicaSetColumn::Current);
        sort.jobs.select(JobColumn::Completions);
        sort.jobs.select(JobColumn::Completions);
        sort.cronjobs.select(CronJobColumn::LastSchedule);
        sort.pvs_sort_by = PvColumn::Capacity;
        sort.pvcs_sort_by = PvcColumn::Size;
        sort.namespace_sort_by = NamespaceColumn::Labels;
        sort.storage_classes
            .select(StorageClassColumn::VolumeBindingMode);
        sort.events.select(EventColumn::Count);
        sort.events.select(EventColumn::Count);
        let saved: SortPreferences = toml::from_str(&toml::to_string(&sort).unwrap()).unwrap();
        assert_eq!(saved.deployments, sort.deployments);
        assert_eq!(saved.statefulsets, sort.statefulsets);
        assert_eq!(saved.daemonsets, sort.daemonsets);
        assert_eq!(saved.replicasets, sort.replicasets);
        assert_eq!(saved.jobs, sort.jobs);
        assert_eq!(saved.cronjobs, sort.cronjobs);
        assert_eq!(saved.pvs_sort_by, PvColumn::Capacity);
        assert!(saved.pvs_sort_asc);
        assert_eq!(saved.pvcs_sort_by, PvcColumn::Size);
        assert!(!saved.pvcs_sort_asc);
        assert_eq!(saved.namespace_sort_by, NamespaceColumn::Labels);
        assert!(!saved.namespace_sort_asc);
        assert_eq!(saved.events, sort.events);
        assert_eq!(saved.storage_classes, sort.storage_classes);
        assert!(!saved.jobs.ascending);
        assert!(saved.cronjobs.ascending);
        assert_eq!(saved.pods_sort_by, PodSortBy::Restarts);
        assert!(saved.pods_sort_asc);
    }

    #[test]
    fn event_time_uses_last_timestamp_as_fallback_and_differs_from_age() {
        use crate::watchers::convert_event;
        use k8s_openapi::api::core::v1::Event;
        use k8s_openapi::apimachinery::pkg::apis::meta::v1::{MicroTime, Time};

        let early = "2025-01-01T00:00:00Z".parse().unwrap();
        let late = "2025-01-01T00:00:00.500Z".parse().unwrap();
        let mut first = Event::default();
        first.metadata.name = Some("a".into());
        first.metadata.creation_timestamp = Some(Time(early));
        first.event_time = Some(MicroTime(late));
        first.last_timestamp = Some(Time(early));
        first.count = Some(10);
        let mut second = Event::default();
        second.metadata.name = Some("b".into());
        second.metadata.creation_timestamp = Some(Time(late));
        second.last_timestamp = Some(Time(early));
        second.count = Some(2);
        let mut rows = [second, Event::default(), first].map(|ev| convert_event(ev).unwrap());
        let mut sort = TableSort::default();
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows.each_ref().map(|r| r.count), [10, 2, 0]);
        sort.select(EventColumn::Age);
        sort.select(EventColumn::Age);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows.each_ref().map(|r| r.count), [2, 10, 0]);
        sort.select(EventColumn::Count);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows.each_ref().map(|r| r.count), [0, 2, 10]);
    }

    #[test]
    fn ready_uses_both_numeric_counts_then_name() {
        let mut rows = [("b", 2, 10), ("a", 2, 10), ("c", 2, 3), ("d", 10, 10)].map(
            |(name, ready_replicas, replicas)| StatefulSetItem {
                name: name.into(),
                ready_replicas,
                replicas,
                service_name: String::new(),
                creation_timestamp: None,
                namespace: None,
            },
        );
        let mut sort = TableSort::default();
        sort.select(StatefulSetColumn::Ready);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(
            rows.each_ref().map(|r| r.name.as_str()),
            ["c", "a", "b", "d"]
        );
        sort.select(StatefulSetColumn::Ready);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(
            rows.each_ref().map(|r| r.name.as_str()),
            ["d", "a", "b", "c"]
        );
    }

    #[test]
    fn cronjob_creation_and_last_schedule_are_independent() {
        let date = |day| {
            serde_json::from_value(serde_json::json!(format!("2025-01-{day:02}T00:00:00Z")))
                .unwrap()
        };
        let mut rows = [
            CronJobItem {
                name: "a".into(),
                namespace: None,
                schedule: "0 0 * * *".into(),
                suspend: false,
                active: 2,
                last_schedule: Some(date(20)),
                creation_timestamp: Some(date(1)),
            },
            CronJobItem {
                name: "b".into(),
                namespace: None,
                schedule: "0 1 * * *".into(),
                suspend: true,
                active: 0,
                last_schedule: None,
                creation_timestamp: Some(date(15)),
            },
        ];
        let mut sort = TableSort::default();
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows[0].name, "b");
        sort.select(CronJobColumn::LastSchedule);
        sort.select(CronJobColumn::LastSchedule);
        rows.sort_by(|a, b| a.compare(b, sort));
        assert_eq!(rows[0].name, "a");
    }
}
