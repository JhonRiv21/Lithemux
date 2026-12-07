use lithemux_core::modules::session::{SessionError, SessionTransaction};

use crate::support::in_memory_store::InMemoryStore;

impl InMemoryStore {
    /// The next transaction does its work and then fails, as a commit
    /// that does not go through.
    pub fn fail_the_next_commit(&self) {
        self.fail_commit.set(true);
    }
}

// Same contract as SqliteSessionTransaction: what `work` wrote is kept
// only if it, and the commit, succeed.
impl SessionTransaction for InMemoryStore {
    fn atomically(
        &self,
        work: &mut dyn FnMut() -> Result<(), SessionError>,
    ) -> Result<(), SessionError> {
        let (categories, sessions) = (
            self.categories.borrow().clone(),
            self.sessions.borrow().clone(),
        );
        let outcome = work().and_then(|()| {
            if self.fail_commit.replace(false) {
                Err(SessionError::NotFound("the commit failed".to_string()))
            } else {
                Ok(())
            }
        });
        if outcome.is_err() {
            *self.categories.borrow_mut() = categories;
            *self.sessions.borrow_mut() = sessions;
        }
        outcome
    }
}
