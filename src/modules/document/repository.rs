use sqlx::SqlitePool;

pub struct DocumentRepository {
    _db: SqlitePool,
}

impl DocumentRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { _db: db }
    }
}
