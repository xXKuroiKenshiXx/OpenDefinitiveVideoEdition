//! File ▸ Downgrade Premiere Project: a file utility that leaves the open project alone.

use std::io::Write;

use serde_json::{Value, json};

use crate::commands::{bad, str_p};
use crate::{Result, Session};

const VERSION: &str = "file.premiereProjectVersion";
const DOWNGRADE: &str = "file.downgradePremiereProject";

fn read(cmd: &str, p: &Value) -> Result<Vec<u8>> {
    let path = str_p(p, "path").ok_or_else(|| bad(cmd, "`path` is required"))?;
    std::fs::read(path).map_err(|e| bad(cmd, format!("{path}: {e}")))
}

pub(crate) fn version(_: &mut Session, p: &Value) -> Result<Value> {
    let version = openeditor_interchange::premiere::project_version(&read(VERSION, p)?).map_err(|e| bad(VERSION, e.to_string()))?;
    Ok(json!({ "version": version }))
}

pub(crate) fn downgrade(_: &mut Session, p: &Value) -> Result<Value> {
    let output = str_p(p, "output").ok_or_else(|| bad(DOWNGRADE, "`output` is required"))?;
    let target = match p.get("target") {
        None | Some(Value::Null) => 1,
        Some(v) => v.as_u64().and_then(|v| u32::try_from(v).ok()).ok_or_else(|| bad(DOWNGRADE, "`target` must be a version number"))?,
    };
    let copy = openeditor_interchange::premiere::downgrade_project(&read(DOWNGRADE, p)?, target).map_err(|e| bad(DOWNGRADE, e.to_string()))?;
    // A copy never replaces a file, so the original cannot be lost by picking its own name.
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e| bad(DOWNGRADE, format!("{output}: {e}")))?;
    if let Err(e) = file.write_all(&copy).and_then(|()| file.sync_all()) {
        let _ = std::fs::remove_file(output);
        return Err(bad(DOWNGRADE, format!("{output}: {e}")));
    }
    Ok(json!({ "path": output, "target": target }))
}
