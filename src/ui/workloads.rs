use crate::config::TableSort;
use crate::watchers::{
    CronJobItem, DaemonSetItem, DeploymentItem, JobItem, ReplicaSetItem, StatefulSetItem,
};
use egui::{CursorIcon, Label, Sense, Ui};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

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

pub trait WorkloadRow {
    type Column: Copy + Eq + 'static;
    const HEADERS: &'static [(Self::Column, &'static str)];
    fn compare(&self, other: &Self, sort: TableSort<Self::Column>) -> Ordering;
}

// Keep each table's persisted column names, labels and typed sort keys together.
macro_rules! workload_table {
    ($row:ty, $column:ident, $($variant:ident => ($title:literal, $($field:ident),+)),+ $(,)?) => {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $column {
            Name,
            Namespace,
            $($variant,)+
            #[default]
            Age,
        }

        impl WorkloadRow for $row {
            type Column = $column;
            const HEADERS: &'static [($column, &'static str)] = &[
                ($column::Name, "Name"),
                ($column::Namespace, "Namespace"),
                $(($column::$variant, $title),)+
                ($column::Age, "Age"),
            ];

            fn compare(&self, other: &Self, sort: TableSort<$column>) -> Ordering {
                let order = match sort.column {
                    $column::Name => self.name.cmp(&other.name),
                    $column::Namespace => self.namespace.cmp(&other.namespace),
                    $($column::$variant => ($(&self.$field,)+).cmp(&($(&other.$field,)+)),)+
                    $column::Age => self.creation_timestamp.cmp(&other.creation_timestamp),
                };
                let order = if sort.ascending { order } else { order.reverse() };
                order
                    .then_with(|| self.name.cmp(&other.name))
                    .then_with(|| self.namespace.cmp(&other.namespace))
            }
        }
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

pub fn show_workload_headers<T: WorkloadRow>(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PodSortBy, SortPreferences};

    #[test]
    fn old_preferences_default_to_newest_first_and_save_each_table_independently() {
        let mut sort: SortPreferences = toml::from_str(
            r#"
            nodes_sort_by = "Name"
            nodes_sort_asc = true
            pods_sort_by = "Restarts"
            pods_sort_asc = true
            pvs_sort_by = "Age"
            pvs_sort_asc = false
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

        sort.deployments.select(DeploymentColumn::UpToDate);
        sort.statefulsets.select(StatefulSetColumn::ServiceName);
        sort.daemonsets.select(DaemonSetColumn::Desired);
        sort.replicasets.select(ReplicaSetColumn::Current);
        sort.jobs.select(JobColumn::Completions);
        sort.jobs.select(JobColumn::Completions);
        sort.cronjobs.select(CronJobColumn::LastSchedule);
        let saved: SortPreferences = toml::from_str(&toml::to_string(&sort).unwrap()).unwrap();
        assert_eq!(saved.deployments, sort.deployments);
        assert_eq!(saved.statefulsets, sort.statefulsets);
        assert_eq!(saved.daemonsets, sort.daemonsets);
        assert_eq!(saved.replicasets, sort.replicasets);
        assert_eq!(saved.jobs, sort.jobs);
        assert_eq!(saved.cronjobs, sort.cronjobs);
        assert!(!saved.jobs.ascending);
        assert!(saved.cronjobs.ascending);
        assert_eq!(saved.pods_sort_by, PodSortBy::Restarts);
        assert!(saved.pods_sort_asc);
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
