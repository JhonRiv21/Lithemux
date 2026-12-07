use crate::modules::session::error::SessionError;

/// Changes to sessions that are stored all at once, or not at all.
pub trait SessionTransaction {
    /// Runs `work` inside one write transaction, taken before `work` reads
    /// anything, and keeps what it wrote only if it succeeds.
    fn atomically(
        &self,
        work: &mut dyn FnMut() -> Result<(), SessionError>,
    ) -> Result<(), SessionError>;
}
