use super::*;

pub(crate) fn capacity(v: &Value, size: usize, previous: Option<(&Value, usize)>) -> Result<()> {
    let count = |d: &Value| d["items"].as_array().map_or(0, Vec::len);
    if count(v) > 5000 && !previous.is_some_and(|(old, _)| count(v) < count(old)) {
        return Err("Backup limit reached. Reduce tasks below 5,001 before adding more.".into());
    }
    if size > limit(WORK) && !previous.is_some_and(|(_, old)| size < old) {
        return Err("Workspace exceeds the 50 MiB backup limit. Reduce stored data first.".into());
    }
    Ok(())
}
pub(crate) fn validate(v: &Value) -> Result<()> {
    let b = encode(v)?;
    capacity(v, b.len(), None)?;
    checked(&b)?;
    for k in [
        "settings",
        "startingBalances",
        "goldBalance",
        "expandedSubtasks",
    ] {
        if !v[k].is_null() && !v[k].is_object() {
            return Err(format!("Invalid {k}"));
        }
    }

    crate::cycles::schedule(&v["settings"])?;
    crate::routines::board(v)?;
    crate::notes::validate_backup(v)
}
