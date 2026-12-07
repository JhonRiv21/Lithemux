use rusqlite::{Transaction, TransactionBehavior};

use crate::modules::session::error::SessionError;
use crate::modules::session::ports::session_transaction::SessionTransaction;
use crate::platform::store::connection::Db;
use crate::platform::store::error::StoreError;

/// The repositories of the same `Db` write inside the transaction.
pub struct SqliteSessionTransaction<'a> {
    db: &'a Db,
}

impl<'a> SqliteSessionTransaction<'a> {
    pub fn new(db: &'a Db) -> Self {
        SqliteSessionTransaction { db }
    }
}

impl SessionTransaction for SqliteSessionTransaction<'_> {
    /// `IMMEDIATE`: the write lock is taken at the start, so nothing else
    /// writes between what `work` reads and what it writes.
    fn atomically(
        &self,
        work: &mut dyn FnMut() -> Result<(), SessionError>,
    ) -> Result<(), SessionError> {
        let transaction =
            Transaction::new_unchecked(self.db.conn(), TransactionBehavior::Immediate)
                .map_err(StoreError::from)?;
        // Dropped without a commit, it rolls back.
        work()?;
        transaction.commit().map_err(StoreError::from)?;
        Ok(())
    }
}
