use sqlx::PgPool;

pub struct DocumentRepository {
    _db: PgPool,
}

impl DocumentRepository {
    pub fn new(db: PgPool) -> Self {
        Self { _db: db }
    }
}
