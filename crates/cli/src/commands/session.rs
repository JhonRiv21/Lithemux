use anyhow::bail;
use lithemux_core::modules::category::{FsDirectories, get_category, locate_directory};
use lithemux_core::modules::context::{ContextPorts, build_session_context};
use lithemux_core::modules::launch::{FolderPorts, check_session_folder, ensure_closed};
use lithemux_core::modules::session::{
    Kind, MovePorts, NewSession, Profile, SessionRef, SessionTransaction, create_session,
    get_session, move_session, remove_session, set_cwd, set_keep_alive, set_kind, set_model,
    set_role,
};
use lithemux_core::platform::clock::system_clock::now_unix;

use crate::args::{NewArgs, ProfileArg, SetArgs};
use crate::output;
use crate::prompt;
use crate::wiring::Wiring;

pub fn new(args: NewArgs) -> anyhow::Result<()> {
    let wiring = Wiring::open()?;
    let target = SessionRef::parse(&args.target)?;
    let (category, session) = create_session(
        &wiring.categories(),
        &wiring.sessions(),
        NewSession {
            target: target.clone(),
            role: args.role,
            kind: if args.coordinator {
                Kind::Coordinator
            } else {
                Kind::Member
            },
            profile: match args.profile {
                ProfileArg::Claude => Profile::Claude,
                ProfileArg::Shell => Profile::Shell,
            },
            cwd: args
                .cwd
                .as_deref()
                .map(|cwd| locate_directory(&FsDirectories, cwd))
                .transpose()?,
            model: args.model,
        },
        now_unix(),
    )?;
    output::session::created(&target, &category, &session);
    Ok(())
}

/// Everything asked is checked first and written in one transaction: a
/// refused change leaves the others unwritten (audit of 3I, 3).
pub fn set(args: SetArgs) -> anyhow::Result<()> {
    if args.role.is_none()
        && args.coordinator.is_none()
        && args.keep_alive.is_none()
        && args.model.is_none()
        && !args.default_model
        && args.cwd.is_none()
    {
        bail!(
            "nothing to change: pass --role, --coordinator, --keep-alive, --model, --default-model or --cwd"
        );
    }
    let wiring = Wiring::open()?;
    let (categories, sessions) = (wiring.categories(), wiring.sessions());
    let target = SessionRef::parse(&args.target)?;
    let (category, session) = get_session(&categories, &sessions, &target)?;
    let folder = match args.cwd.as_deref() {
        Some(cwd) => {
            let folder = locate_directory(&FsDirectories, cwd)?;
            let ports = FolderPorts {
                categories: &categories,
                sessions: &sessions,
                transcripts: &wiring.claude_folders(),
            };
            check_session_folder(&ports, &session, &folder)?;
            Some(folder)
        }
        None => None,
    };
    let kind = args.coordinator.map(|coordinator| {
        if coordinator {
            Kind::Coordinator
        } else {
            Kind::Member
        }
    });
    wiring.session_transaction().atomically(&mut || {
        if let Some(role) = args.role.as_deref() {
            set_role(&sessions, &session, role)?;
        }
        if let Some(kind) = kind {
            set_kind(&sessions, &category, &session, kind)?;
        }
        if let Some(keep_alive) = args.keep_alive {
            set_keep_alive(&sessions, &session, keep_alive)?;
        }
        if args.model.is_some() || args.default_model {
            set_model(&sessions, &session, args.model.as_deref())?;
        }
        if let Some(folder) = folder.as_deref() {
            set_cwd(&sessions, &session, Some(folder))?;
        }
        Ok(())
    })?;
    let (category, session) = get_session(&categories, &sessions, &target)?;
    output::session::updated(&target, &category, &session);
    Ok(())
}

/// PLAN §3I: to the end of the other category, keeping its conversation.
pub fn move_to(target: &str, category: &str) -> anyhow::Result<()> {
    let wiring = Wiring::open()?;
    let (categories, sessions) = (wiring.categories(), wiring.sessions());
    let target = SessionRef::parse(target)?;
    let (_, session) = get_session(&categories, &sessions, &target)?;
    let to = get_category(&categories, category)?;
    let ports = MovePorts {
        categories: &categories,
        sessions: &sessions,
        transaction: &wiring.session_transaction(),
    };
    match move_session(&ports, &session.id, &to.id)? {
        Some(moved) => output::session::moved(&target, &moved),
        None => output::session::not_moved(&target),
    }
    Ok(())
}

pub fn remove(target: &str, yes: bool) -> anyhow::Result<()> {
    let wiring = Wiring::open()?;
    let target = SessionRef::parse(target)?;
    let (_, session) = get_session(&wiring.categories(), &wiring.sessions(), &target)?;
    // Removed under a running `claude`, it would go on, out of sight.
    ensure_closed(&wiring.locks(), &session.id)?;
    if !yes && !prompt::confirm(&format!("Remove session \"{target}\"?"))? {
        bail!("not removed (pass --yes to confirm)");
    }
    remove_session(&wiring.sessions(), &session)?;
    output::session::removed(&target, &session);
    Ok(())
}

pub fn context(target: &str) -> anyhow::Result<()> {
    let wiring = Wiring::open()?;
    let (categories, sessions) = (wiring.categories(), wiring.sessions());
    let (_, session) = get_session(&categories, &sessions, &SessionRef::parse(target)?)?;
    let ports = ContextPorts {
        categories: &categories,
        sessions: &sessions,
        settings: &wiring.settings(),
        boards: &wiring.boards(),
    };
    println!(
        "{}",
        build_session_context(&ports, &session.id, now_unix())?
    );
    Ok(())
}
