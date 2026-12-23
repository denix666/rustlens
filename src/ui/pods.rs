use crate::config::{PodSortBy, SortPreferences};
use crate::watchers::PodItem;
use egui::{CursorIcon, Label, Sense, Ui};

const HEADERS: [(PodSortBy, &str); 9] = [
    (PodSortBy::Name, "Name"),
    (PodSortBy::Namespace, "Namespace"),
    (PodSortBy::Status, "Status"),
    (PodSortBy::Containers, "Containers"),
    (PodSortBy::Age, "Age"),
    (PodSortBy::Restarts, "Restarts"),
    (PodSortBy::ControlledBy, "Controlled by"),
    (PodSortBy::QoS, "QoS"),
    (PodSortBy::Node, "Node"),
];

pub fn show_pod_headers(ui: &mut Ui, sort: &mut SortPreferences) -> bool {
    let mut clicked = None;
    ui.label(""); // Row highlight
    for (column, title) in HEADERS {
        let label = if column == sort.pods_sort_by {
            let arrow = if sort.pods_sort_asc { "↑" } else { "↓" };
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

    if let Some(column) = clicked {
        sort.select_pod_sort(column);
    }
    clicked.is_some()
}

pub fn pod_status(pod: &PodItem) -> (&'static str, &'static str) {
    if pod.pod_has_crashloop {
        return ("💥", "CrashLoop");
    }
    if pod.terminating {
        return ("🗑", "Terminating");
    }
    match pod.phase.as_deref() {
        Some("Running") => ("✅", "Running"),
        Some("Terminating") => ("🗑", "Terminating"),
        Some("Pending") => ("⏳", "Pending"),
        Some("Succeeded") => ("✅", "Completed"),
        Some("Failed") => ("❌", "Failed"),
        Some("CrashLoopBackOff") => ("💥", "CrashLoop"),
        Some("Cancelled") => ("🚫", "Cancelled"),
        _ => ("❓", "Unknown"),
    }
}

pub fn sort_pods(pods: &mut [PodItem], column: PodSortBy, ascending: bool) {
    pods.sort_by(|a, b| {
        let order = match column {
            PodSortBy::Name => a.name.cmp(&b.name),
            PodSortBy::Namespace => a.namespace.cmp(&b.namespace),
            PodSortBy::Status => pod_status(a).1.cmp(pod_status(b).1),
            PodSortBy::Containers => (a.ready_containers, a.total_containers)
                .cmp(&(b.ready_containers, b.total_containers)),
            PodSortBy::Age => a.creation_timestamp.cmp(&b.creation_timestamp),
            PodSortBy::Restarts => a.restart_count.cmp(&b.restart_count),
            PodSortBy::ControlledBy => a.controller.cmp(&b.controller),
            PodSortBy::QoS => a.qos_class.cmp(&b.qos_class),
            PodSortBy::Node => a.node_name.cmp(&b.node_name),
        };
        let order = if ascending { order } else { order.reverse() };
        order
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.namespace.cmp(&b.namespace))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_counts_numerically_and_break_ties_by_name() {
        let mut pods = [
            ("b", 2, 10, 0),
            ("a", 2, 3, 0),
            ("c", 10, 10, 2),
            ("d", 0, 1, 10),
        ]
        .map(|(name, ready, total, restarts)| PodItem {
            name: name.into(),
            ready_containers: ready,
            total_containers: total,
            restart_count: restarts,
            ..Default::default()
        });
        sort_pods(&mut pods, PodSortBy::Containers, true);
        assert_eq!(
            pods.each_ref().map(|p| p.name.as_str()),
            ["d", "a", "b", "c"]
        );
        sort_pods(&mut pods, PodSortBy::Restarts, false);
        assert_eq!(
            pods.each_ref().map(|p| p.name.as_str()),
            ["d", "c", "a", "b"]
        );
    }

    #[test]
    fn sort_by_displayed_status_including_overrides_and_missing_phase() {
        let mut pods = [
            (None, false, false),
            (Some("Running"), false, true),
            (Some("Running"), true, true),
            (Some("Succeeded"), false, false),
            (Some("Pending"), false, false),
        ]
        .map(|(phase, pod_has_crashloop, terminating)| PodItem {
            phase: phase.map(String::from),
            pod_has_crashloop,
            terminating,
            ..Default::default()
        });
        sort_pods(&mut pods, PodSortBy::Status, true);
        assert_eq!(
            pods.each_ref().map(|p| pod_status(p).1),
            [
                "Completed",
                "CrashLoop",
                "Pending",
                "Terminating",
                "Unknown"
            ]
        );
    }

    #[test]
    fn load_previous_preferences_and_round_trip_each_column_and_direction() {
        let mut sort: SortPreferences = toml::from_str(
            r#"
            nodes_sort_by = "Name"
            nodes_sort_asc = true
            pods_sort_by = "Age"
            pods_sort_asc = false
            pvs_sort_by = "Age"
            pvs_sort_asc = false
            pvcs_sort_by = "Age"
            pvcs_sort_asc = false
            namespace_sort_by = "Name"
            namespace_sort_asc = false
            "#,
        )
        .unwrap();
        assert_eq!(sort.pods_sort_by, PodSortBy::Age);
        assert!(!sort.pods_sort_asc);
        for (column, _) in HEADERS {
            for ascending in [true, false, true] {
                sort.select_pod_sort(column);
                sort = toml::from_str(&toml::to_string(&sort).unwrap()).unwrap();
                assert_eq!(sort.pods_sort_by, column);
                assert_eq!(sort.pods_sort_asc, ascending);
            }
        }
    }
}
