use crate::store::Result;
use serde_json::{json, Value};
pub const FIELDS: [&str; 5] = ["name", "className", "server", "role", "notes"];
pub struct Form {
    pub id: Option<String>,
    pub values: [String; 5],
}
impl Form {
    pub fn new(data: &Value, id: Option<String>) -> Option<Self> {
        let mut values = FIELDS.map(|_| String::new());
        if let Some(ref key) = id {
            let c = data["characters"]
                .as_array()?
                .iter()
                .find(|c| c["id"] == key.as_str())?;
            values = FIELDS.map(|k| c[k].as_str().unwrap_or("").to_owned());
        } else {
            values[2] = data["settings"]["server"].as_str().unwrap_or("NA").into()
        }
        if values[2].is_empty() {
            values[2] = "NA".into()
        }
        Some(Self { id, values })
    }
    pub fn apply(&self, source: &Value) -> Result<Value> {
        let name = self.values[0].trim();
        if name.is_empty() {
            return Err("Enter a character name.".into());
        }
        let mut data = source.clone();
        let rows = data["characters"].as_array_mut().ok_or("Missing roster.")?;
        let entry = if let Some(id) = &self.id {
            rows.iter_mut()
                .find(|v| v["id"] == id.as_str())
                .ok_or("Character no longer exists.")?
        } else {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            rows.push(json!({"id":format!("char_{stamp}"),"activeBuildId":""}));
            rows.last_mut().unwrap()
        };
        let id = entry["id"].clone();
        for (k, val) in FIELDS.iter().zip(&self.values) {
            entry[*k] = json!(val)
        }
        entry["name"] = json!(name);
        if self.values[1].trim().is_empty() {
            entry["className"] = json!("Unspecified")
        }
        for (list, field) in [
            ("items", "characterName"),
            ("research", "character"),
            ("achievements", "character"),
            ("playerBuilds", "characterName"),
        ] {
            if let Some(records) = data.get_mut(list).and_then(Value::as_array_mut) {
                for row in records
                    .iter_mut()
                    .filter(|v| v["characterId"] == id && v.get(field).is_some())
                {
                    row[field] = json!(name)
                }
            }
        }
        Ok(data)
    }
}

pub struct Removal {
    pub next: Value,
    pub name: String,
    pub summary: String,
}
fn ref_id<'a>(v: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .filter_map(|k| v.pointer(k)?.as_str())
        .find(|s| !s.is_empty())
        .unwrap_or("")
}
pub fn removal(data: &Value, id: &str) -> Result<Removal> {
    use std::collections::HashSet;
    let mut next = data.clone();
    let mut ids = HashSet::new();
    let mut seen = HashSet::new();
    for b in data["playerBuilds"].as_array().into_iter().flatten() {
        let key = b["id"].as_str().unwrap_or("");
        if key.is_empty() || !seen.insert(key) {
            return Err("Check missing or duplicate build IDs before deleting.".into());
        }
        if b["characterId"] == id {
            ids.insert(key);
        }
    }
    let chars = next["characters"].as_array_mut().ok_or("Missing roster")?;
    let name = chars
        .iter()
        .find(|v| v["id"] == id)
        .and_then(|v| v["name"].as_str())
        .ok_or("Unknown character")?
        .to_owned();
    let index=chars.iter().position(|v|v["id"]==id).ok_or("Unknown character")?;
    chars.retain(|v| v["id"] != id);
    for c in chars {
        if ids.contains(ref_id(c, &["/activeBuildId"])) {
            c["activeBuildId"] = json!("")
        }
    }
    if next["settings"]["nativeTaskCharacter"] == id {
        next["settings"]["nativeTaskCharacter"] = json!("");
    }
    let mut counts = [0usize; 4];
    let mut attachments = 0;
    for (i, key) in ["playerBuilds", "playerTests", "items", "research"]
        .iter()
        .enumerate()
    {
        if let Some(rows) = next.get_mut(*key).and_then(Value::as_array_mut) {
            rows.retain(|v| {
                let remove = match i {
                    0 => v["characterId"] == id,
                    1 => ids.contains(ref_id(
                        v,
                        &[
                            "/playerBuildId",
                            "/buildId",
                            "/playerBuildSnapshot/id",
                            "/buildSnapshot/id",
                        ],
                    )),
                    _ => v["characterId"] == id,
                };
                if remove {
                    counts[i] += 1;
                    if i == 1 {
                        attachments += v["attachments"].as_array().map_or(0, Vec::len)
                    }
                }
                !remove
            });
        }
    }
    let mut links = 0;
    if let Some(rows) = next.get_mut("companionTests").and_then(Value::as_array_mut) {
        for v in rows {
            if ids.contains(ref_id(v, &["/playerBuildId", "/playerBuildSnapshot/id"])) {
                v["playerBuildId"] = json!("");
                v["playerBuildSnapshot"] = Value::Null;
                links += 1;
            }
        }
    }
    if ids.contains(ref_id(&next, &["/activePlayerBuildId"])) {
        next["activePlayerBuildId"] = json!("")
    }
    crate::versions::forget_removed(&mut next);
    crate::recovery::group(data,&mut next,"characters","",index)?;
    let [builds, tests, items, research] = counts;
    Ok(Removal{next,name,summary:format!("Player builds  {builds}\nPlayer tests  {tests}\nAttachment references  {attachments}\nAssigned tasks and goals  {items}\nResearch entries  {research}\n\nCompanion tests kept and unlinked  {links}")})
}
