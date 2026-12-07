//! `lithemux doctor`: whether each conversation would be resumed from the
//! folder Claude Code keeps it for (PLAN §3I.8, D-82); `--fix` puts back
//! the ones whose folder is found.

use std::collections::HashMap;
use std::path::Path;

use lithemux_core::modules::import::{CmuxSessionFile, CmuxSnapshot};
use lithemux_core::modules::launch::{
    Candidates, FolderPorts, MisplacedSession, misplaced_sessions, put_back_sessions,
};

use crate::output::doctor::{Check, Level};
use crate::wiring::Wiring;

const NAME: &str = "conversation folder";

pub fn checks(wiring: &Wiring, fix: bool) -> Vec<Check> {
    let (categories, sessions) = (wiring.categories(), wiring.sessions());
    let ports = FolderPorts {
        categories: &categories,
        sessions: &sessions,
        transcripts: &wiring.claude_folders(),
    };
    let home = std::env::home_dir().map(|home| home.to_string_lossy().into_owned());
    let cmux = cmux_folders(home.as_deref());
    let candidates = Candidates {
        cmux_folder: &|conversation| cmux.get(conversation).cloned(),
        home: home.as_deref(),
    };
    let misplaced = match misplaced_sessions(&ports, &candidates) {
        Ok(misplaced) => misplaced,
        Err(error) => return vec![Check::new(NAME, Level::Fail, error.to_string())],
    };
    if misplaced.is_empty() {
        let all_there = "every conversation is in its folder".to_string();
        return vec![Check::new(NAME, Level::Ok, all_there)];
    }
    if !fix {
        return misplaced.iter().map(warning).collect();
    }
    let fixed = match put_back_sessions(&ports, &misplaced) {
        Ok(fixed) => fixed,
        Err(error) => return vec![Check::new(NAME, Level::Fail, error.to_string())],
    };
    misplaced
        .iter()
        .map(
            |one| match fixed.iter().find(|f| f.session_id == one.session_id) {
                Some(fixed) => Check::new(
                    NAME,
                    Level::Ok,
                    format!(
                        "{}: now resumed from {}",
                        fixed.address,
                        fixed.found.as_deref().unwrap_or_default()
                    ),
                ),
                None => warning(one),
            },
        )
        .collect()
}

fn warning(one: &MisplacedSession) -> Check {
    let detail = match &one.found {
        Some(found) => format!(
            "{}: its conversation is not kept for {}, but for {found} (`lithemux doctor --fix` sets it)",
            one.address, one.folder
        ),
        None => format!(
            "{}: its conversation was found in no known folder (not in {}); check it with `lithemux set {} --cwd <folder>`",
            one.address, one.folder, one.address
        ),
    };
    Check::new(NAME, Level::Warn, detail)
}

/// The folder cmux has for each conversation, when cmux's file is there.
/// Only read, as the import reads it.
fn cmux_folders(home: Option<&str>) -> HashMap<String, String> {
    let Some(home) = home else {
        return HashMap::new();
    };
    let panels = CmuxSessionFile::of_user(Path::new(home))
        .panels()
        .unwrap_or_default();
    panels
        .into_iter()
        .filter_map(|panel| Some((panel.claude_session_id?, panel.folder?)))
        .collect()
}
