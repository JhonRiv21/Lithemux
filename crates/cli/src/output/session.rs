use lithemux_core::modules::category::Category;
use lithemux_core::modules::session::{Moved, Profile, RenameCause, Session, SessionRef};

pub fn created(target: &SessionRef, category: &Category, session: &Session) {
    println!("Created session {target}");
    details(category, session);
    println!("Open it with: lithemux open {target}");
}

pub fn updated(target: &SessionRef, category: &Category, session: &Session) {
    println!("Updated session {target}");
    details(category, session);
}

pub fn moved(target: &SessionRef, moved: &Moved) {
    let now = format!("{}/{}", moved.to.slug, moved.session.slug);
    println!("Moved {target} to {now}");
    match moved.rename {
        Some(RenameCause::TakenInCategory) => println!(
            "  {} already had a session named {}",
            moved.to.slug, moved.before.slug
        ),
        Some(RenameCause::MessagingName) => println!(
            "  another session already answers to {}",
            moved.before.messaging_name(&moved.to)
        ),
        None => {}
    }
    if moved.left_without_coordinator() {
        println!(
            "  It arrives as a member: {} has no coordinator now",
            moved.from.slug
        );
    }
    println!("  name:       {}", moved.session.messaging_name(&moved.to));
    println!("  cwd:        {}", moved.session.effective_cwd(&moved.to));
    if moved.session.profile == Profile::Claude {
        println!("If it is running, the new name applies the next time it is resumed.");
    }
}

pub fn not_moved(target: &SessionRef) {
    println!(
        "{target} is already in {}: nothing changed.",
        target.category
    );
}

pub fn removed(target: &SessionRef, session: &Session) {
    println!("Removed session {target}.");
    if let Some(id) = session.claude_session_id.as_deref() {
        println!("Its Claude conversation is untouched: claude --resume {id}");
    }
}

fn details(category: &Category, session: &Session) {
    println!("  name:       {}", session.messaging_name(category));
    println!("  kind:       {}", session.kind.as_str());
    println!("  profile:    {}", session.profile.as_str());
    println!("  role:       {}", session.role);
    println!("  cwd:        {}", session.effective_cwd(category));
    println!(
        "  model:      {}",
        session.model.as_deref().unwrap_or("(user default)")
    );
    println!("  keep alive: {}", session.keep_alive);
}
