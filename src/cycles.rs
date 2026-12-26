// A cycle is identified by the local calendar date on which it began.
// Local dates avoid treating DST transition days as exactly 24 hours.
use crate::{companions::val, setup, store::Result};
use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};

pub const KEYS: [&str; 2] = ["lastDailyCycle", "lastWeeklyCycle"];
pub const KINDS: [&str; 2] = ["daily", "weekly"];
pub fn schedule(p: &Value) -> Result<(Tz, [u32; 3])> {
    let zone = setup::zone(p)
        .0
        .parse::<Tz>()
        .map_err(|_| "Unknown time zone. Review setup in Settings before resetting.")?;
    let n = |k: &str, d: u64, max| p[k].as_u64().filter(|x| *x <= max).unwrap_or(d) as u32;
    Ok((
        zone,
        [
            n("dailyResetHourUTC", 1, 23),
            n("weeklyResetDayUTC", 2, 6),
            n("weeklyResetHourUTC", 5, 23),
        ],
    ))
}
pub fn keys(p: &Value, now: DateTime<Utc>) -> Result<([String; 2], String)> {
    let (zone, [d, day, w]) = schedule(p)?;
    let local = now.with_timezone(&zone);
    let date = local.date_naive();
    let mut since = (local.weekday().num_days_from_sunday() + 7 - day) % 7;
    if since == 0 && local.hour() < w {
        since = 7
    }
    let daily = date - Duration::days(i64::from(local.hour() < d));
    let weekly = date - Duration::days(since.into());
    Ok((
        [daily.to_string(), weekly.to_string()],
        format!("{zone}/{d}/{day}/{w}/{}", p["autoReset"] != false),
    ))
}
// Find the next cycle boundary using existing reset logic.
pub fn countdowns(p: &Value, now: DateTime<Utc>) -> Result<[i64; 2]> {
    let (current, _) = keys(p, now)?;
    let mut result = [-1; 2];
    let minute = now
        - Duration::seconds(i64::from(now.second()))
        - Duration::nanoseconds(i64::from(now.nanosecond()));
    // Find the first changed local cycle on the UTC timeline. This keeps
    // spring gaps and repeated hours consistent with the auto-reset engine.
    for i in 0..2 {
        let mut lo = 0_i64;
        let mut hi = if i == 0 { 2 * 1440 } else { 8 * 1440 };
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if keys(p, minute + Duration::minutes(mid))?.0[i] == current[i] {
                lo = mid
            } else {
                hi = mid
            }
        }
        result[i] = (minute + Duration::minutes(hi) - now).num_seconds().max(0);
    }
    Ok(result)
}
pub fn clear(item: &mut Value) {
    item["completed"] = json!(false);
    if item["useNumeric"] == true {
        item["current"] = json!(0)
    }
    if let Some(parts) = item["subtasks"].as_array_mut() {
        for sub in parts.iter_mut().filter(|s| s.is_object()) {
            sub["completed"] = json!(false)
        }
    }
}
pub fn reset(v: &mut Value, kind: &str) {
    if !KINDS.contains(&kind) {
        return;
    }
    if kind=="daily" {crate::routines::reset(v);}
    if let Some(items) = v["items"].as_array_mut() {
        for t in items.iter_mut().filter(|t| t["type"] == kind) {
            clear(t)
        }
    }
}
pub fn advance(
    v: &Value,
    now: DateTime<Utc>,
    baseline: bool,
) -> Result<Option<(Value, [bool; 2])>> {
    let p = &v["settings"];
    if !p.is_null() && !p.is_object() {
        return Err("Cannot read reset settings.".into());
    }
    let (dates, signature) = keys(p, now)?;
    let same = p["nativeSchedule"] == signature;
    if same && KEYS.iter().enumerate().all(|(i, k)| p[*k] == dates[i]) {
        return Ok(None);
    }
    let mut next = v.clone();
    if p.is_null() {
        next["settings"] = json!({})
    }
    let mut fired = [false; 2];
    for i in 0..2 {
        let previous = val(p, KEYS[i]);
        if same
            && !baseline
            && p["autoReset"] != false
            && !previous.is_empty()
            && previous < dates[i].as_str()
        {
            reset(&mut next, KINDS[i]);
            fired[i] = true;
        }
        next["settings"][KEYS[i]] = json!(dates[i]);
    }
    next["settings"]["nativeSchedule"] = json!(signature);
    Ok(Some((next, fired)))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(t: &str) -> DateTime<Utc> {
        t.parse().unwrap()
    }
    fn sample() -> Value {
        json!({"settings":{"timeZone":"America/New_York","dailyResetHourUTC":2,"weeklyResetDayUTC":2,"weeklyResetHourUTC":5,"lastDailyCycle":"2025-01-01"},"items":[{"type":"daily","pinned":true,"useNumeric":true,"current":42,"completed":true,"subtasks":[{"completed":true}]},{"type":"weekly","completed":true},{"type":"goal","completed":true}]})
    }
    #[test]
    fn eastern_daily_spring_gap_and_fall_repeat() {
        let original = sample();
        let (d, flags) = advance(&original, at("2026-03-08T06:59:59Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(flags, [false, false]);
        assert_eq!(d["items"], original["items"]);
        let (next, flags) = advance(&d, at("2026-03-08T07:00:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(flags, [true, false]);
        assert_eq!(next["items"][0]["current"], 0);
        assert_eq!(next["items"][0]["subtasks"][0]["completed"], false);
        assert_eq!(next["items"][0]["pinned"], true);
        assert_eq!(next["items"][1]["completed"], true);
        let mut d = sample();
        d["settings"]["dailyResetHourUTC"] = json!(1);
        let (d, _) = advance(&d, at("2026-11-01T04:59:59Z"), false)
            .unwrap()
            .unwrap();
        let (d, f) = advance(&d, at("2026-11-01T05:00:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(f, [true, false]);
        assert!(advance(&d, at("2026-11-01T06:00:00Z"), false)
            .unwrap()
            .is_none());
    }
    #[test]
    fn weekly_and_missed_cycles() {
        let (d, _) = advance(&sample(), at("2026-12-15T09:59:59Z"), false)
            .unwrap()
            .unwrap();
        let (d, f) = advance(&d, at("2026-12-15T10:00:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(f, [false, true]);
        let (mut d, f) = advance(&d, at("2027-01-20T12:30:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(f, [true, true]);
        assert_eq!(d["items"][2]["completed"], true);
        d["settings"]["autoReset"] = json!(false);
        d["items"][0]["completed"] = json!(true);
        let (mut d, f) = advance(&d, at("2027-02-14T12:00:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(f, [false, false]);
        assert_eq!(d["items"][0]["completed"], true);
        d["settings"]["autoReset"] = json!(true);
        let (d, f) = advance(&d, at("2027-03-14T12:00:00Z"), false)
            .unwrap()
            .unwrap();
        assert_eq!(f, [false, false]);
        let (_, f) = advance(&d, at("2027-03-20T12:00:00Z"), true)
            .unwrap()
            .unwrap();
        assert_eq!(f, [false, false]);
    }
}

#[test]
fn countdown_crosses_local_clock_changes() {
    let p = json!({"timeZone":"America/New_York","dailyResetHourUTC":2,"weeklyResetDayUTC":0,"weeklyResetHourUTC":2});
    let at = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    assert_eq!(countdowns(&p, at("2026-03-08T06:59:59Z")).unwrap(), [1, 1]);
    assert_eq!(
        countdowns(&p, at("2026-03-08T07:00:00Z")).unwrap(),
        [23 * 3600, 167 * 3600]
    );
    assert_eq!(
        countdowns(&p, at("2026-11-01T05:59:59Z")).unwrap(),
        [3601, 3601]
    );
    assert_eq!(
        countdowns(&p, at("2026-11-01T07:00:00Z")).unwrap(),
        [86400, 7 * 86400]
    );
}

#[test]
fn historical_local_resets_preserve_absolute_reminders() {
    let mut v = json!({
        "settings":{"timeZone":"America/New_York","dailyResetHourUTC":2},
        "items":[{"type":"daily","completed":true}],
        "research":[{"endsAt":"2006-04-02T07:15:00Z"}]
    });
    let at = |s: &str| s.parse::<DateTime<Utc>>().unwrap();
    let before = at("2006-04-02T06:59:59Z");
    let after = at("2006-04-02T07:00:00Z");
    let original = v["research"].clone();
    v = advance(&v, before, true).unwrap().unwrap().0;
    assert_eq!(countdowns(&v["settings"], before).unwrap()[0], 1);
    let (next, flags) = advance(&v, after, false).unwrap().unwrap();
    assert!(flags[0]);
    assert_eq!(next["research"], original);
    assert!(advance(&next, after, false).unwrap().is_none());
}
