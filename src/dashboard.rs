use serde_json::Value;

pub const WIDGETS: [(&str, &str, u64); 19] = [
    ("daily_reset", "Daily reset", 2),
    ("weekly_reset", "Weekly reset", 2),
    ("daily_summary", "Daily completion", 1),
    ("weekly_summary", "Weekly completion", 1),
    ("goal_summary", "Long-term goals", 1),
    ("pinned_daily", "Pinned Dailies", 2),
    ("pinned_companion", "Pinned Companion Dailies", 2),
    ("pinned_weekly", "Pinned Weeklies", 2),
    ("pinned_goals", "Pinned goals", 2),
    ("checklist", "Daily checklist", 3),
    ("roster", "Roster", 2),
    ("character", "Character overview", 2),
    ("companion_daily","Companion Dailies",2),
    ("personal", "Personal checklist", 2),
    ("economy", "Economy", 2),
    ("gold_goal", "Gold goal", 2),
    ("research", "Active research", 2),
    ("session","Today’s Session",2),
    ("adventure","Latest adventure",2),
];

pub fn valid(key: &str) -> bool {
    WIDGETS.iter().any(|w| w.0 == key)
}

// Tauri grouped the two timers and pinned lists. Native choices take priority.
fn prototype_key(key: &str) -> Option<&'static str> {
    Some(match key {
        "daily_reset" | "weekly_reset" => "nextReset",
        "pinned_daily" | "pinned_weekly" => "pinnedTasks",
        "gold_goal" => "goldGoal",
        "character" => "characterOverview",
        "economy" => "economy",
        "research" => "activeResearch",
        _ => return None,
    })
}
pub fn section_hidden(settings:&Value,key:&str)->bool {
    let section=match key {
        "companion_daily"|"pinned_companion"=>"companionDaily",
        "daily_reset"|"daily_summary"|"pinned_daily"|"checklist"=>"daily",
        "weekly_reset"|"weekly_summary"|"pinned_weekly"=>"weekly",
        "goal_summary"|"pinned_goals"=>"goals",
        "research"=>"crafting",
        "adventure"=>"adventures",
        "personal"=>"personal",
        "economy"|"gold_goal"=>"economy",
        _=>return false,
    };
    crate::appearance::hidden(settings, section)
}
pub fn visible(settings: &Value, key: &str) -> bool {
    if section_hidden(settings,key) {return false;}
    if let Some(value) = settings["nativeWidgets"][key].as_bool() {
        return value;
    }

    if key=="companion_daily" || key=="session" || key=="adventure" {return false;}
    let legacy = match key {
        "daily_summary" | "weekly_summary" | "goal_summary" => "summary",
        "daily_reset" | "weekly_reset" => "resets",
        "pinned_daily" | "pinned_weekly" => "pinned",
        "checklist" => {
            return settings["nativeHideChecklist"] != true;
        }
        _ => key,
    };

    if let Some(saved) = settings["nativeWidgets"][legacy].as_bool() {
        return saved;
    }
    if settings["nativeLayoutReset"] != true {
        if let (Some(key), Some(enabled)) = (
            prototype_key(key),
            settings["dashboardEnabledWidgets"].as_array(),
        ) {
            return enabled.iter().any(|k| k == key);
        }
    }
    true
}

pub fn size(settings: &Value, key: &str) -> u64 {
    let default = WIDGETS
        .iter()
        .find(|w| w.0 == key)
        .map(|w| w.2)
        .unwrap_or(2);

    settings["nativeWidgetSizes"][key]
        .as_u64()
        .unwrap_or(default)
        .clamp(1, 4)
}

pub fn order(settings: &Value) -> Vec<String> {
    let mut result = Vec::new();

    if let Some(saved) = settings["nativeWidgetOrder"].as_array() {
        for item in saved {
            if let Some(key) = item.as_str() {
                if valid(key) && !result.iter().any(|v| v == key) {
                    result.push(key.to_owned());
                }
            }
        }
    }

    if settings["nativeWidgetOrder"].is_null() {
        if let Some(order) = settings["dashboardWidgetOrder"].as_array() {
            for item in order.iter().filter_map(Value::as_str) {
                for (key, _, _) in WIDGETS {
                    if prototype_key(key) == Some(item) && !result.iter().any(|k| k == key) {
                        result.push(key.into())
                    }
                }
            }
        }
    }
    for (key, _, _) in WIDGETS {
        if !result.iter().any(|v| v == key) {
            result.push(key.to_owned());
        }
    }

    result
}

pub fn reposition(order: &mut Vec<String>, source: &str, target: &str) -> bool {
    if source == target {
        return false;
    }

    let Some(from) = order.iter().position(|key| key == source) else {
        return false;
    };

    let Some(to) = order.iter().position(|key| key == target) else {
        return false;
    };

    let item = order.remove(from);
    order.insert(to, item);
    true
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn sample() -> Vec<String> {
        ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn drag_forward() {
        let mut order = sample();
        assert!(reposition(&mut order, "a", "c"));
        assert_eq!(order, vec!["b", "c", "a", "d"]);
    }

    #[test]
    fn drag_backward() {
        let mut order = sample();
        assert!(reposition(&mut order, "d", "b"));
        assert_eq!(order, vec!["a", "d", "b", "c"]);
    }

    #[test]
    fn drag_same_widget() {
        let mut order = sample();
        assert!(!reposition(&mut order, "b", "b"));
        assert_eq!(order, sample());
    }

    #[test]
    fn drag_invalid_destination() {
        let mut order = sample();
        assert!(!reposition(&mut order, "b", "missing"));
        assert_eq!(order, sample());
    }
}

#[derive(Debug, Clone)]
pub struct Resize {
    pub key: String,
    pub start_x: f32,
    pub original: u64,
    pub preview: u64,
    pub step: f32,
    pub columns: u64,
}

pub fn grid(window_width: f32) -> (u64, f32) {
    let available = (window_width - 242.0 - 64.0 - 32.0).max(1.0);

    let columns = ((available + 14.0) / 254.0).floor().clamp(1.0, 4.0) as u64;

    let unit = (available - 14.0 * (columns - 1) as f32) / columns as f32;

    (columns, unit)
}

pub fn resize_preview(original: u64, delta: f32, step: f32, columns: u64) -> u64 {
    let columns = columns.clamp(1, 4);
    let original = original.clamp(1, 4);

    if columns == 1 {
        return original;
    }

    let movement = (delta / step.max(1.0)).round() as i64;

    if movement == 0 {
        return original;
    }

    let start = original.min(columns) as i64;
    let span = (start + movement).clamp(1, columns as i64) as u64;

    if span == start as u64 {
        original
    } else if span == columns {
        4
    } else {
        span
    }
}

pub fn size_name(size: u64) -> &'static str {
    match size {
        1 => "Small",
        2 => "Medium",
        3 => "Large",
        _ => "Full width",
    }
}

#[cfg(test)]
mod resize_tests {
    use super::*;

    #[test]
    fn grow_one_step() {
        assert_eq!(resize_preview(1, 260.0, 260.0, 4), 2);
    }

    #[test]
    fn shrink_one_step() {
        assert_eq!(resize_preview(3, -260.0, 260.0, 4), 2);
    }

    #[test]
    fn minimum_width() {
        assert_eq!(resize_preview(1, -900.0, 260.0, 4), 1);
    }

    #[test]
    fn maximum_width() {
        assert_eq!(resize_preview(2, 900.0, 260.0, 4), 4);
    }

    #[test]
    fn movement_below_threshold() {
        assert_eq!(resize_preview(2, 40.0, 260.0, 4), 2);
    }

    #[test]
    fn return_to_original_width() {
        assert_eq!(resize_preview(3, 0.0, 260.0, 4), 3);
    }

    #[test]
    fn narrow_window_full_width() {
        assert_eq!(resize_preview(1, 260.0, 260.0, 2), 4);
    }

    #[test]
    fn single_column_preserves_preference() {
        assert_eq!(resize_preview(3, 900.0, 260.0, 1), 3);
    }
}

#[test]
fn imports_prototype_layout() {
    let mut s = serde_json::json!({"dashboardWidgetOrder":["characterOverview","nextReset","nextReset","bad"],"dashboardEnabledWidgets":["characterOverview","nextReset"]});
    assert_eq!(
        &order(&s)[..3],
        ["character", "daily_reset", "weekly_reset"]
    );
    assert_eq!(order(&s).len(), WIDGETS.len());
    assert!(!visible(&s, "pinned_weekly"));
    assert!(visible(&s, "daily_summary"));
    s["nativeWidgets"] = serde_json::json!({"pinned_weekly":true});
    assert!(visible(&s, "pinned_weekly"));
    assert!(!visible(&s, "pinned_daily"));
    s["nativeLayoutReset"] = serde_json::json!(true);
    s["nativeWidgetOrder"] = serde_json::json!([]);
    assert!(visible(&s, "pinned_daily"));
    assert_eq!(order(&s)[0], "daily_reset");
}
