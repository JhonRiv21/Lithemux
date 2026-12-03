//! PLAN §3E, 2: at start, a session left as running is somebody else's only
//! if the pid its lock keeps is alive and is a `claude` of its conversation.
//! A pid the system gave to another process is hibernated like the rest.
//! With the real reader of command lines and a fake `claude` named so.

use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

use lithemux_core::modules::launch::CLAUDE_PROGRAM;
use lithemux_core::modules::session::{Profile, SessionRepository, SqliteSessionRepository, State};
use rustix::process::{Pid, Signal, kill_process_group};

use crate::hosted_world::{HostedWorld, core_fake};

// One conversation per test: they run at the same time, and each fake
// `claude` must only ever match its own test.
const OF_THE_RECYCLED: &str = "3c4d5e6f-7a8b-4c9d-8e0f-1a2b3c4d5e6f";
const OF_THE_STRANGER: &str = "4d5e6f7a-8b9c-4d0e-9f1a-2b3c4d5e6f7a";
const WHAT_THE_STRANGER_RUNS: &str = "5e6f7a8b-9c0d-4e1f-8a2b-3c4d5e6f7a8b";
const OF_THE_ORPHAN: &str = "6f7a8b9c-0d1e-4f2a-9b3c-4d5e6f7a8b9c";

/// The fake `claude`, in a process group of its own, so that its `sleep`
/// goes with it; ended when dropped, whatever the test did.
struct FakeClaude(Child);

impl FakeClaude {
    fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for FakeClaude {
    fn drop(&mut self) {
        if let Some(group) = i32::try_from(self.0.id()).ok().and_then(Pid::from_raw) {
            let _ = kill_process_group(group, Signal::KILL);
        }
        let _ = self.0.wait();
    }
}

/// The fake `claude`, under the real one's name, running `args` and
/// sleeping; its files go to `dir`, apart from the world's.
fn a_claude_running(dir: &Path, args: &[&str]) -> FakeClaude {
    fs::write(dir.join("fake-claude.sleep"), "30").unwrap();
    let as_claude = dir.join(CLAUDE_PROGRAM);
    std::os::unix::fs::symlink(core_fake("fake-claude"), &as_claude).unwrap();
    let child = Command::new(&as_claude)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LITHEMUX_HOME", dir)
        .args(args)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let claude = FakeClaude(child);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !dir.join("fake-claude.pid").exists() {
        assert!(Instant::now() < deadline, "the fake claude did not start");
        thread::sleep(Duration::from_millis(20));
    }
    // Its subshells show its command line for a moment: let them end.
    thread::sleep(Duration::from_millis(300));
    claude
}

/// A session of `conversation` left idle by an app that died, whose lock's
/// file keeps `pid` with nobody holding the lock.
fn left_idle_with(world: &HostedWorld, slug: &str, conversation: &str, pid: u32) -> String {
    let id = world.add_session(slug, Profile::Claude).id;
    SqliteSessionRepository::new(&world.db())
        .update_claude_session_id(&id, conversation)
        .unwrap();
    world.set_state(&id, State::Idle);
    let lock = world.home.lock_path(&id);
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(lock, pid.to_string()).unwrap();
    id
}

fn state_after_start(world: &HostedWorld, id: &str) -> State {
    let (host, _changes) = world.start();
    let state = world.stored(id).state;
    drop(host);
    state
}

// The case of the simulated restart: the pid went to the Dock. Here, to
// the test itself, alive and no `claude`.
#[test]
fn a_live_pid_of_another_program_is_hibernated() {
    let world = HostedWorld::new();
    let id = left_idle_with(&world, "reciclada", OF_THE_RECYCLED, std::process::id());
    assert_eq!(state_after_start(&world, &id), State::Hibernated);
}

#[test]
fn a_claude_of_another_conversation_is_hibernated() {
    let world = HostedWorld::new();
    let elsewhere = tempfile::tempdir().unwrap();
    let claude = a_claude_running(elsewhere.path(), &["--resume", WHAT_THE_STRANGER_RUNS]);
    let id = left_idle_with(&world, "ajena", OF_THE_STRANGER, claude.pid());
    assert_eq!(state_after_start(&world, &id), State::Hibernated);
}

// An orphan of an app that died, or a terminal: the conversation still
// runs there, and the session is left as it was.
#[test]
fn the_claude_of_its_conversation_is_left_alone() {
    let world = HostedWorld::new();
    let elsewhere = tempfile::tempdir().unwrap();
    let claude = a_claude_running(elsewhere.path(), &["--resume", OF_THE_ORPHAN]);
    let id = left_idle_with(&world, "huerfana", OF_THE_ORPHAN, claude.pid());
    assert_eq!(state_after_start(&world, &id), State::Idle);
}
