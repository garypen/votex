use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};

pub type DbPool = Pool<SqliteConnectionManager>;

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Poll {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String, // 'active', 'closed'
    pub total_voters: i32,
    pub created_at: i64,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Choice {
    pub id: String,
    pub poll_id: String,
    pub choice_text: String,
    pub vote_count: i32,
}

#[derive(Debug)]
pub enum DbError {
    Pool(String),
    Sqlite(rusqlite::Error),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::Pool(e) => write!(f, "Connection pool error: {}", e),
            DbError::Sqlite(e) => write!(f, "Database query error: {}", e),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        DbError::Sqlite(err)
    }
}

#[derive(Debug)]
pub enum VoteError {
    InvalidToken,
    PollClosed,
    DatabaseError(String),
}

impl From<DbError> for VoteError {
    fn from(err: DbError) -> Self {
        VoteError::DatabaseError(err.to_string())
    }
}

impl From<rusqlite::Error> for VoteError {
    fn from(err: rusqlite::Error) -> Self {
        VoteError::DatabaseError(err.to_string())
    }
}

pub fn init_db(pool: &DbPool) -> Result<(), DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    
    // Enable foreign keys
    conn.execute("PRAGMA foreign_keys = ON;", [])?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS polls (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT,
            status TEXT NOT NULL,
            total_voters INTEGER NOT NULL,
            created_at INTEGER NOT NULL
        );",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS poll_choices (
            id TEXT PRIMARY KEY,
            poll_id TEXT NOT NULL,
            choice_text TEXT NOT NULL,
            vote_count INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY(poll_id) REFERENCES polls(id) ON DELETE CASCADE
        );",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS unused_tokens (
            token TEXT PRIMARY KEY,
            poll_id TEXT NOT NULL,
            FOREIGN KEY(poll_id) REFERENCES polls(id) ON DELETE CASCADE
        );",
        [],
    )?;

    Ok(())
}

pub fn create_poll(
    pool: &DbPool,
    title: &str,
    description: &str,
    total_voters: i32,
    choices: Vec<String>,
) -> Result<(String, Vec<String>), DbError> {
    let mut conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let tx = conn.transaction()?;

    let poll_id = Uuid::new_v4().to_string();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    tx.execute(
        "INSERT INTO polls (id, title, description, status, total_voters, created_at)
         VALUES (?, ?, ?, 'active', ?, ?);",
        params![poll_id, title, description, total_voters, now],
    )?;

    for choice in choices {
        let choice_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO poll_choices (id, poll_id, choice_text, vote_count)
             VALUES (?, ?, ?, 0);",
            params![choice_id, poll_id, choice],
        )?;
    }

    let mut tokens = Vec::new();
    for _ in 0..total_voters {
        let token = Uuid::new_v4().simple().to_string();
        tx.execute(
            "INSERT INTO unused_tokens (token, poll_id) VALUES (?, ?);",
            params![token, poll_id],
        )?;
        tokens.push(token);
    }

    tx.commit()?;
    Ok((poll_id, tokens))
}

pub fn list_polls(pool: &DbPool) -> Result<Vec<Poll>, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let mut stmt = conn.prepare("SELECT id, title, description, status, total_voters, created_at FROM polls ORDER BY created_at DESC;")?;
    let poll_iter = stmt.query_map([], |row| {
        Ok(Poll {
            id: row.get::<_, String>(0)?,
            title: row.get::<_, String>(1)?,
            description: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            status: row.get::<_, String>(3)?,
            total_voters: row.get::<_, i32>(4)?,
            created_at: row.get::<_, i64>(5)?,
        })
    })?;

    let mut polls = Vec::new();
    for poll in poll_iter {
        polls.push(poll?);
    }
    Ok(polls)
}

pub fn get_poll(pool: &DbPool, poll_id: &str) -> Result<Option<Poll>, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let poll = conn.query_row(
        "SELECT id, title, description, status, total_voters, created_at FROM polls WHERE id = ?;",
        params![poll_id],
        |row| {
            Ok(Poll {
                id: row.get::<_, String>(0)?,
                title: row.get::<_, String>(1)?,
                description: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                status: row.get::<_, String>(3)?,
                total_voters: row.get::<_, i32>(4)?,
                created_at: row.get::<_, i64>(5)?,
            })
        },
    )
    .optional()?;
    Ok(poll)
}

pub fn get_poll_choices(pool: &DbPool, poll_id: &str) -> Result<Vec<Choice>, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let mut stmt = conn.prepare("SELECT id, poll_id, choice_text, vote_count FROM poll_choices WHERE poll_id = ?;")?;
    let choice_iter = stmt.query_map(params![poll_id], |row| {
        Ok(Choice {
            id: row.get::<_, String>(0)?,
            poll_id: row.get::<_, String>(1)?,
            choice_text: row.get::<_, String>(2)?,
            vote_count: row.get::<_, i32>(3)?,
        })
    })?;

    let mut choices = Vec::new();
    for choice in choice_iter {
        choices.push(choice?);
    }
    Ok(choices)
}

pub fn get_unused_tokens_count(pool: &DbPool, poll_id: &str) -> Result<i32, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let count = conn.query_row(
        "SELECT COUNT(*) FROM unused_tokens WHERE poll_id = ?;",
        params![poll_id],
        |row| row.get::<_, i32>(0),
    )?;
    Ok(count)
}

pub fn get_unused_tokens(pool: &DbPool, poll_id: &str) -> Result<Vec<String>, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let mut stmt = conn.prepare("SELECT token FROM unused_tokens WHERE poll_id = ?;")?;
    let token_iter = stmt.query_map(params![poll_id], |row| row.get::<_, String>(0))?;

    let mut tokens = Vec::new();
    for token in token_iter {
        tokens.push(token?);
    }
    Ok(tokens)
}

pub fn verify_token(pool: &DbPool, token: &str) -> Result<Option<String>, DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    let poll_id = conn.query_row(
        "SELECT poll_id FROM unused_tokens WHERE token = ?;",
        params![token],
        |row| row.get::<_, String>(0),
    )
    .optional()?;
    Ok(poll_id)
}

pub fn close_poll(pool: &DbPool, poll_id: &str) -> Result<(), DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    conn.execute(
        "UPDATE polls SET status = 'closed' WHERE id = ?;",
        params![poll_id],
    )?;
    Ok(())
}

pub fn delete_poll(pool: &DbPool, poll_id: &str) -> Result<(), DbError> {
    let conn = pool.get().map_err(|e| DbError::Pool(e.to_string()))?;
    conn.execute(
        "DELETE FROM polls WHERE id = ?;",
        params![poll_id],
    )?;
    Ok(())
}

pub fn cast_vote(pool: &DbPool, token: &str, choice_id: &str) -> Result<(), VoteError> {
    let mut conn = pool.get().map_err(|e| VoteError::DatabaseError(e.to_string()))?;
    let tx = conn.transaction()?;

    // 1. Verify token and find poll_id
    let poll_id: String = match tx.query_row(
        "SELECT poll_id FROM unused_tokens WHERE token = ?;",
        params![token],
        |row| row.get::<_, String>(0),
    ).optional()? {
        Some(id) => id,
        None => return Err(VoteError::InvalidToken),
    };

    // 2. Check if poll is active
    let status: String = tx.query_row(
        "SELECT status FROM polls WHERE id = ?;",
        params![poll_id],
        |row| row.get::<_, String>(0),
    )?;

    if status != "active" {
        return Err(VoteError::PollClosed);
    }

    // 3. Atomically delete token
    tx.execute(
        "DELETE FROM unused_tokens WHERE token = ?;",
        params![token],
    )?;

    // Check if there are any remaining unused tokens for this poll
    let remaining_tokens: i32 = tx.query_row(
        "SELECT COUNT(*) FROM unused_tokens WHERE poll_id = ?;",
        params![poll_id],
        |row| row.get(0),
    )?;

    if remaining_tokens == 0 {
        tx.execute(
            "UPDATE polls SET status = 'closed' WHERE id = ?;",
            params![poll_id],
        )?;
    }

    // 4. Atomically increment choice vote_count
    let rows_affected = tx.execute(
        "UPDATE poll_choices SET vote_count = vote_count + 1 WHERE id = ? AND poll_id = ?;",
        params![choice_id, poll_id],
    )?;

    if rows_affected == 0 {
        return Err(VoteError::DatabaseError("Invalid choice ID for this poll".to_string()));
    }

    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_db() -> DbPool {
        let manager = SqliteConnectionManager::memory();
        let pool = Pool::new(manager).expect("Failed to create in-memory pool");
        init_db(&pool).expect("Failed to initialize database");
        pool
    }

    #[test]
    fn test_create_and_get_poll() {
        let pool = setup_test_db();
        let choices = vec!["Option A".to_string(), "Option B".to_string()];
        
        let (poll_id, tokens) = create_poll(&pool, "Test Poll", "Description", 3, choices.clone())
            .expect("Failed to create poll");
        
        assert_eq!(tokens.len(), 3);

        // Get poll
        let poll = get_poll(&pool, &poll_id).expect("Failed to get poll").expect("Poll not found");
        assert_eq!(poll.title, "Test Poll");
        assert_eq!(poll.description, "Description");
        assert_eq!(poll.status, "active");
        assert_eq!(poll.total_voters, 3);

        // Get choices
        let poll_choices = get_poll_choices(&pool, &poll_id).expect("Failed to get choices");
        assert_eq!(poll_choices.len(), 2);
        assert_eq!(poll_choices[0].choice_text, "Option A");
        assert_eq!(poll_choices[1].choice_text, "Option B");
        assert_eq!(poll_choices[0].vote_count, 0);

        // Get unused tokens
        let unused_tokens = get_unused_tokens(&pool, &poll_id).expect("Failed to get unused tokens");
        assert_eq!(unused_tokens.len(), 3);
        assert_eq!(get_unused_tokens_count(&pool, &poll_id).expect("Failed to get count"), 3);
    }

    #[test]
    fn test_verify_and_cast_vote() {
        let pool = setup_test_db();
        let choices = vec!["Option A".to_string(), "Option B".to_string()];
        let (poll_id, tokens) = create_poll(&pool, "Test Poll", "Description", 2, choices)
            .expect("Failed to create poll");

        let token = &tokens[0];
        
        // Verify token
        let verified_poll_id = verify_token(&pool, token).expect("Failed to verify token");
        assert_eq!(verified_poll_id, Some(poll_id.clone()));

        // Get choices to find their IDs
        let poll_choices = get_poll_choices(&pool, &poll_id).expect("Failed to get choices");
        let choice_id = &poll_choices[0].id;

        // Cast vote
        cast_vote(&pool, token, choice_id).expect("Failed to cast vote");

        // Verify token is now invalid (consumed)
        let verified_again = verify_token(&pool, token).expect("Failed to verify token");
        assert_eq!(verified_again, None);

        // Verify vote count updated
        let updated_choices = get_poll_choices(&pool, &poll_id).expect("Failed to get choices");
        assert_eq!(updated_choices[0].vote_count, 1);
        assert_eq!(updated_choices[1].vote_count, 0);

        // Verify poll is still active (1 vote remaining)
        let poll = get_poll(&pool, &poll_id).expect("Failed to get poll").expect("Poll not found");
        assert_eq!(poll.status, "active");

        // Try casting with the same token again
        let err = cast_vote(&pool, token, choice_id).unwrap_err();
        assert!(matches!(err, VoteError::InvalidToken));

        // Cast second vote to close the poll automatically
        let token_2 = &tokens[1];
        let choice_id_2 = &updated_choices[1].id;
        cast_vote(&pool, token_2, choice_id_2).expect("Failed to cast second vote");

        // Verify poll is now closed
        let poll_final = get_poll(&pool, &poll_id).expect("Failed to get poll").expect("Poll not found");
        assert_eq!(poll_final.status, "closed");
    }

    #[test]
    fn test_cast_vote_on_closed_poll() {
        let pool = setup_test_db();
        let choices = vec!["Option A".to_string()];
        let (poll_id, tokens) = create_poll(&pool, "Test Poll", "", 1, choices)
            .expect("Failed to create poll");

        let poll_choices = get_poll_choices(&pool, &poll_id).expect("Failed to get choices");
        let choice_id = &poll_choices[0].id;
        let token = &tokens[0];

        // Close poll
        close_poll(&pool, &poll_id).expect("Failed to close poll");

        // Cast vote should fail
        let err = cast_vote(&pool, token, choice_id).unwrap_err();
        assert!(matches!(err, VoteError::PollClosed));
    }

    #[test]
    fn test_delete_poll_cascades() {
        let pool = setup_test_db();
        let choices = vec!["Option A".to_string()];
        let (poll_id, tokens) = create_poll(&pool, "Test Poll", "", 1, choices)
            .expect("Failed to create poll");

        let token = &tokens[0];

        // Ensure token exists
        assert!(verify_token(&pool, token).unwrap().is_some());

        // Delete poll
        delete_poll(&pool, &poll_id).expect("Failed to delete poll");

        // Verify poll is gone
        let poll = get_poll(&pool, &poll_id).expect("Failed to get poll");
        assert!(poll.is_none());

        // Verify choices are gone
        let poll_choices = get_poll_choices(&pool, &poll_id).expect("Failed to get choices");
        assert!(poll_choices.is_empty());

        // Verify token is gone (cascade delete)
        let verified = verify_token(&pool, token).expect("Failed to verify token");
        assert!(verified.is_none());
    }
}

