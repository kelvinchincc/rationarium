// __LICENSE__

#[derive(Debug, Clone)]
#[allow(unused)]
pub enum DbPool {
    Sqlite(sqlx::sqlite::SqlitePool),
}
