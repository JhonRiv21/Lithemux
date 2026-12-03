use crate::modules::launch::domain::conversation_in_use::conversation_in;

const ID: &str = "0b9f4f8e-9d1c-4c4f-9a59-3f1c2d7e8a10";

fn args(line: &[&str]) -> Vec<String> {
    line.iter().map(|arg| arg.to_string()).collect()
}

// PLAN §3.4: a `claude` that runs the conversation, however it was named
#[test]
fn the_conversation_is_read_from_each_way_of_naming_it() {
    for line in [
        vec!["claude", "--resume", ID],
        vec![
            "node",
            "/opt/homebrew/bin/claude",
            "-r",
            ID,
            "--model",
            "opus",
        ],
        vec![
            "claude",
            "--dangerously-skip-permissions",
            "--session-id",
            ID,
        ],
        vec!["claude", &format!("--resume={ID}")],
        vec!["claude", &format!("--session-id={ID}")],
    ] {
        assert_eq!(conversation_in(&args(&line)), Some(ID), "{line:?}");
    }
}

// PLAN §3.4: only a conversation named by its flag counts
#[test]
fn a_command_line_without_a_conversation_names_none() {
    for line in [
        vec!["claude"],
        vec!["claude", "--continue"],
        vec!["claude", "--resume"],
        vec!["grep", ID],
        vec!["claude", "--resumed", ID],
        vec!["zsh", "-c", &format!("claude --resume {ID}")],
    ] {
        assert_eq!(conversation_in(&args(&line)), None, "{line:?}");
    }
}

// ronda 3B punto 7: `-r` is any program's option; only `claude` counts,
// called by its name or run by an interpreter
#[test]
fn only_a_command_line_of_claude_names_a_conversation() {
    for line in [
        vec!["grep", "-r", ID, "."],
        vec!["rsync", "--session-id", ID],
        vec!["/opt/tools/fake-claude", "--resume", ID],
        vec!["node", "/opt/cli.js", "--resume", ID],
        vec!["python3", "claude", "--resume", ID],
    ] {
        assert_eq!(conversation_in(&args(&line)), None, "{line:?}");
    }
    for line in [
        vec!["/Users/x/.local/bin/claude", "-r", ID],
        vec![
            "/opt/homebrew/bin/node",
            "/opt/homebrew/bin/claude",
            "--resume",
            ID,
        ],
        vec!["/opt/homebrew/bin/bun", "/tmp/x/claude", "--session-id", ID],
    ] {
        assert_eq!(conversation_in(&args(&line)), Some(ID), "{line:?}");
    }
}

// ronda 3B punto 7: a flag without its value does not take the next flag
#[test]
fn a_flag_followed_by_another_flag_names_no_conversation() {
    assert_eq!(
        conversation_in(&args(&["claude", "--resume", "--fork-session", ID])),
        None
    );
    assert_eq!(
        conversation_in(&args(&["claude", "--session-id", "-r"])),
        None
    );
}

mod runs_conversation {
    //! PLAN §3E, 2: «Antes de dar una sesión por ajena, comprobar que el
    //! proceso de ese pid sea de verdad un `claude` de esa conversación».

    use super::args;
    use crate::modules::launch::domain::conversation_in_use::runs_conversation;

    const OURS: &str = "6f1d2c3b-4a59-4e8f-9b7a-0c1d2e3f4a5b";
    const OTHER: &str = "7a2e3d4c-5b6a-4f9e-8c7b-1d2e3f4a5b6c";

    fn sweep() -> Vec<(u32, Vec<String>)> {
        vec![
            (100, args(&["/usr/local/bin/claude", "--resume", OURS])),
            (
                200,
                args(&["node", "/opt/npm/bin/claude", "--session-id", OTHER]),
            ),
            (300, args(&["/usr/bin/ssh", "-r", OURS])),
        ]
    }

    fn runs(pid: u32, conversation: Option<&str>) -> bool {
        let sweep = sweep();
        let processes = sweep.iter().map(|(pid, args)| (*pid, args.as_slice()));
        runs_conversation(pid, conversation, processes)
    }

    // The pid the system gave to another program: the Dock, a shell, or
    // one that has some flag like it but is not `claude`.
    #[test]
    fn a_live_pid_of_another_program_does_not_run_it() {
        assert!(!runs(999, Some(OURS)));
        assert!(!runs(300, Some(OURS)));
    }

    #[test]
    fn a_claude_of_another_conversation_does_not_run_it() {
        assert!(!runs(200, Some(OURS)));
    }

    #[test]
    fn the_claude_of_the_conversation_runs_it() {
        assert!(runs(100, Some(OURS)));
    }

    // Without a conversation of its own, no process can be told to run it.
    #[test]
    fn a_session_without_a_conversation_has_no_claude() {
        assert!(!runs(100, None));
    }
}
