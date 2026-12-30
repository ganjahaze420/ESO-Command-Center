//! Read-only projections of companion reports. Preserve original report indices.
use super::{analysis::seconds, arr, find, key, val, value, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Filters {
    pub encounter: usize,
    pub metric: usize,
    pub left: usize,
    pub right: Option<usize>,
}

pub struct Metric(pub &'static str, pub &'static str, pub &'static str, pub bool);
// Last field indicates whether smaller values are preferred.
pub const METRICS: &[Metric] = &[
    Metric("damageDuration","Kill time","s",true),
    Metric("lowestHealth","Lowest health","%",false),
    Metric("emergencyHeals","Emergency heals","count",true),
    Metric("lostAggro","Aggro losses","count",true),
    Metric("deaths","Deaths","count",true),
    Metric("fluidity","Fluidity","1–10",false),
    Metric("reliability","Reliability","1–10",false),
    Metric("defensiveUptime","Defensive uptime","%",false),
    Metric("survivalDuration","Survival time","s",false),
    Metric("dps","Damage per second","damage/s",false),
    Metric("hps","Healing per second","healing/s",false),
    Metric("damage","Damage dealt","damage",false),
    Metric("damageTaken","Damage taken","damage",true),
    Metric("healing","Healing done","healing",false),
    Metric("overhealing","Overhealing","%",true),
    Metric("healingReceived","Healing required","healing",true),
    Metric("resourcesRestored","Resources restored","resource",false),
];

impl Metric {
    fn read(&self, report: &Value) -> Option<f64> {
        let m = &report["measurements"];
        let field = if self.0 == "damageDuration" && m.get(self.0).is_none() {
            &m["duration"]
        } else { &m[self.0] };
        let unit = field["unit"].as_str().unwrap_or("").trim();
        if !unit.is_empty() && unit != self.2 { return None }
        let raw = value(field);
        if self.2 == "s" { return seconds(&raw) }
        let n = raw.trim().parse::<f64>().ok()?;
        if !n.is_finite() || n < 0. { return None }
        match self.2 {
            "%" if n > 100. => None,
            "count" if n.fract() != 0. => None,
            "1–10" if !(1.0..=10.0).contains(&n) || n.fract() != 0. => None,
            _ => Some(n),
        }
    }
    pub fn display(&self, n: f64) -> String {
        if self.2 == "s" && n >= 60. {
            let tenths = (n * 10.).round() as u64;
            return format!("{}m {}s",tenths / 600,(tenths % 600) as f64 / 10.);
        }
        let number = format!("{n:.2}");
        let number = number.trim_end_matches('0').trim_end_matches('.');
        match self.2 {
            "count" => number.into(),
            "1–10" => format!("{number}/10"),
            "%" => format!("{number}%"),
            u => format!("{number} {u}"),
        }
    }
}

pub struct Group<'a> {
    pub companion: Option<&'a Value>,
    pub name: String,
    pub build: String,
    pub revision: bool,
    pub reports: Vec<usize>,
}
impl Group<'_> {
    pub fn label(&self) -> String { format!("{}  ·  {}", self.name, self.build) }
    pub fn points(&self, tests: &[Value], metric: &Metric) -> Vec<(usize,f64)> {
        self.reports.iter().filter_map(|&i| Some((i,metric.read(&tests[i])?))).collect()
    }
}
pub fn average(points: &[(usize,f64)]) -> Option<f64> {
    (!points.is_empty()).then(|| points.iter().map(|p|p.1).sum::<f64>() / points.len() as f64)
}
pub fn best(points: &[(usize,f64)], metric: &Metric) -> Option<(usize,f64)> {
    points.iter().copied().reduce(|a,b| if (metric.3 && b.1 < a.1) || (!metric.3 && b.1 > a.1) { b } else { a })
}

pub struct Review<'a> {
    pub tests: &'a [Value],
    pub encounters: Vec<String>,
    pub groups: Vec<Group<'a>>,
}

fn first(fields: &[&Value], fallback: &str) -> String {
    fields.iter().filter_map(|v| v.as_str()).map(str::trim)
        .find(|s| !s.is_empty()).unwrap_or(fallback).to_owned()
}
fn encounter(t: &Value) -> String {
    first(&[&t["target"],&t["title"]], "Unspecified encounter")
}
pub fn review(data: &Value, selected: usize) -> Review<'_> {
    let tests = arr(data,key(true));
    let mut order: Vec<_> = (0..tests.len()).filter(|&i| tests[i].is_object()).collect();
    order.sort_by_key(|&i| (val(&tests[i]["date"]),val(&tests[i]["createdAt"])));
    let mut names = BTreeMap::new();
    for &i in &order {
        let name = encounter(&tests[i]);
        names.entry(name.to_lowercase()).or_insert(name);
    }
    let encounters: Vec<_> = names.into_values().collect();
    let target = encounters.get(selected).map(|x| x.to_lowercase());
    let mut builds = BTreeMap::<(String,String),Vec<usize>>::new();
    for i in order {
        let t = &tests[i];
        if Some(encounter(t).to_lowercase()) != target {continue}
        let snap = &t["companionBuildSnapshot"];
        let who = first(&[&t["companionId"],&t["companionName"]],&format!("unknown-{i}"));
        let id = first(&[&t["buildId"],&snap["id"],&snap["name"]],"");
        builds.entry((who,id)).or_default().push(i);
    }
    let mut groups = vec![];
    for ((_,id),reports) in builds {
        let t = &tests[reports[reports.len()-1]];
        let companion = find(arr(data,"companions"),&t["companionId"]);
        let c = companion.unwrap_or(&Value::Null);
        let name = first(&[&c["name"],&t["companionName"],&t["companionId"]],"Unknown companion");
        let live = find(arr(c,"builds"),&Value::String(id.clone())).unwrap_or(&Value::Null);
        let build = first(&[&t["companionBuildSnapshot"]["name"],&live["name"],&t["buildId"]],"Custom setup");
        let mut versions: Vec<(Value,Vec<usize>)> = vec![];
        for &i in &reports {
            let r = &tests[i];
            let mut snapshot = r["companionBuildSnapshot"].clone();
            if !snapshot.is_object() { snapshot = r["customCompanionConfig"].clone() }
            if let Some(obj) = snapshot.as_object_mut() {
                for k in ["updatedAt","createdAt","lastUsedAt"] { obj.remove(k); }
            }
            if let Some(v) = versions.iter_mut().find(|v|v.0 == snapshot) {
                v.1.push(i);
            } else { versions.push((snapshot,vec![i])); }
        }
        groups.push(Group{companion,name:name.clone(),build:build.clone(),revision:false,reports});
        if versions.len() > 1 {
            for (n,(snapshot,reports)) in versions.into_iter().enumerate() {
                let label = first(&[&snapshot["name"]],&build);
                let version = if snapshot.is_object() {format!("v{}",n+1)} else {"No snapshot".into()};
                groups.push(Group{companion,name:name.clone(),build:format!("{label} · {version}"),revision:true,reports});
            }
        }
    }
    Review{tests,encounters,groups}
}

pub fn rankings<'a,'b>(review: &'a Review<'b>, metric: &Metric) -> Vec<(&'a Group<'b>,f64,usize,usize)> {
    let mut ranks = vec![];
    for group in review.groups.iter().filter(|g| !g.revision) {
        let points = group.points(review.tests,metric);
        if let (Some(avg),Some((i,_))) = (average(&points),best(&points,metric)) {
            ranks.push((group,avg,points.len(),i));
        }
    }
    ranks.sort_by(|a,b| if metric.3 {a.1.total_cmp(&b.1)} else {b.1.total_cmp(&a.1)});
    ranks
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn encounter_ranks_and_snapshot_comparisons_keep_report_indices() {
        let data = json!({
            "playerTests":[{"target":"Sharpfang","measurements":{"damageDuration":1}}],
            "companionTests":[
                {"target":"Sharpfang","companionId":"sharp","buildId":"b","date":"2026-12-29","companionBuildSnapshot":{"skills":["Petal"]},"measurements":{"damageDuration":"9:30","lowestHealth":60,"deaths":0}},
                {"target":" Sharpfang ","companionId":"sharp","buildId":"b","date":"2026-12-28","companionBuildSnapshot":{"skills":["Flies"]},"measurements":{"damageDuration":{"value":"7:30","unit":"s"},"lowestHealth":36}},
                {"target":"sharpfang","companionId":"tanlorin","buildId":"b","measurements":{"damageDuration":420,"lowestHealth":67}},
                {"target":"Trial","companionId":"sharp","measurements":{"damageDuration":2}},
                {"target":"Sharpfang","companionId":"sharp","buildId":"b","date":"2026-12-30","companionBuildSnapshot":{"skills":["Petal"],"updatedAt":"later"},"measurements":{"damageDuration":"","deaths":2}}
            ]
        });
        let r = review(&data,0);
        assert_eq!(r.encounters.len(),2);
        assert_eq!(r.groups.len(),4);
        assert_eq!(r.groups[1].reports,vec![1]);
        assert_eq!(r.groups[2].reports,vec![0,4]);
        let times = rankings(&r,&METRICS[0]);
        assert_eq!(times.len(),2);
        assert_eq!(times[0].3,2);
        assert_eq!(times[1].1,510.);
        assert_eq!(times[1].2,2);
        assert_eq!(times[1].3,1);
        assert_eq!(rankings(&r,&METRICS[1])[0].1,67.);
        let deaths = rankings(&r,&METRICS[4]);
        assert_eq!(deaths.len(),1);
        assert_eq!(deaths[0].1,1.);
        assert_eq!(deaths[0].3,0);
        assert_eq!(review(&data,1).groups[0].reports,vec![3]);
    }
    #[test]
    fn exclude_invalid_or_incompatible_units() {
        let t = json!({"measurements":{"damageDuration":{"value":500,"unit":"ms"},"lowestHealth":101,"deaths":-1,"fluidity":"NaN"}});
        assert!(METRICS.iter().all(|m|m.read(&t).is_none()));
        assert_eq!(METRICS[0].display(450.),"7m 30s");
        assert!(average(&[]).is_none());
    }
}
