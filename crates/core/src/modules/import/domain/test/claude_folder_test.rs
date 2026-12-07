//! PLAN §3I.8 (D-82): the import and Claude Code's own folder.

use super::fixtures::{HOME, category, claude_panel};
use super::proposal_policy_test::propose_against;
use crate::modules::import::domain::proposal::Destination;

// PLAN §3I.8 (D-82): Claude Code's folder is never proposed as a root; a
// session that worked in it goes with those of the home folder, for the
// user to choose.
#[test]
fn a_session_that_worked_in_claude_codes_folder_gets_no_category_of_its_own() {
    let memory = format!("{HOME}/.claude/projects/-Users-someone/memory");
    let proposal = propose_against(&[claude_panel(1, &memory)], &[], &[]);
    assert_eq!(proposal.sessions[0].destination, Destination::Unassigned);
    assert_eq!(proposal.sessions[0].folder, memory);
    assert!(proposal.new_categories.is_empty());
}

// A category already rooted there (the import before D-82 made one) is
// not where new sessions go.
#[test]
fn a_category_rooted_in_claude_codes_folder_takes_no_imported_session() {
    let memory = format!("{HOME}/.claude/projects/-Users-someone/memory");
    let rooted_there = category("memory", &memory);
    let panels = [
        claude_panel(1, &memory),
        claude_panel(2, &format!("{memory}/notes")),
    ];
    let proposal = propose_against(&panels, &[rooted_there], &[]);
    assert!(
        proposal
            .sessions
            .iter()
            .all(|s| s.destination == Destination::Unassigned)
    );
}
