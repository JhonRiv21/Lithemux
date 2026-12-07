use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use lithemux_core::modules::launch::{
    CLAUDE_PROGRAM, CommandLineConversations, ConversationProcesses,
};

use crate::sandbox::fake_claude;

/// The fake `claude`, started the way cmux or another terminal would start
/// it, outside lithemux and with its files in `dir`. It stays until killed.
pub fn fake_claude_elsewhere(dir: &Path, args: &[&str]) -> Child {
    fs::write(dir.join("fake-claude.sleep"), "60").unwrap();
    // Under the name of the real one, as cmux starts it: only a command line
    // of `claude` counts as running a conversation.
    let as_claude = dir.join(CLAUDE_PROGRAM);
    std::os::unix::fs::symlink(fake_claude(), &as_claude).unwrap();
    let child = Command::new(&as_claude)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LITHEMUX_HOME", dir)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !dir.join("fake-claude.pid").exists() {
        assert!(Instant::now() < deadline, "the fake claude did not start");
        std::thread::sleep(Duration::from_millis(20));
    }
    // It wrote its pid before reading its files in subshells, which show
    // its command line for a moment. Under load a fixed wait was not
    // enough (audit of 3I): wait until the reader lithemux uses names it,
    // and only it, a few reads in a row.
    if let Some(conversation) = conversation_in(args) {
        wait_until_only_it_holds(&child, conversation, deadline);
    }
    child
}

fn conversation_in<'a>(args: &[&'a str]) -> Option<&'a str> {
    let flag = args
        .iter()
        .position(|arg| *arg == "--resume" || *arg == "--session-id")?;
    args.get(flag + 1).copied()
}

fn wait_until_only_it_holds(child: &Child, conversation: &str, deadline: Instant) {
    let mut in_a_row = 0;
    while in_a_row < 3 {
        assert!(
            Instant::now() < deadline,
            "the fake claude's subshells did not end"
        );
        let holder = CommandLineConversations.holder_of(conversation);
        in_a_row = if holder == Some(child.id()) {
            in_a_row + 1
        } else {
            0
        };
        std::thread::sleep(Duration::from_millis(20));
    }
}
