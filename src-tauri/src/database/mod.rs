use eyre::Result;
use sqlite::Connection;
use tauri::AppHandle;
use tokio::sync::{Mutex, MutexGuard};

use crate::{comments::Comment, utils};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentRow {
    id: String,
    service_id: String,
    user_id: String,
    comment: String,
    created_at: String,
}

pub struct DatabaseManager {
    connection: Mutex<Option<Connection>>,
}

impl DatabaseManager {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let connection = Self::new_connection(app)?;
        Ok(Self {
            connection: Mutex::new(Some(connection))
        })
    }

    pub async fn insert(&self, comment: &Comment) -> Result<()> {
        let id = comment.data.id.clone();
        let service_id = comment.id.clone();
        let user_id = comment.data.user_id.clone();
        let json = serde_json::to_string(comment)?;
        let created_at = comment.data.timestamp.clone();

        let row = CommentRow {
            id,
            service_id,
            user_id,
            comment: json,
            created_at,
        };

        let mut lock = self.lock_connection().await;
        let Some(connection) = &mut *lock else {
            return Ok(());
        };

        let mut statement = connection.prepare(r#"
            INSERT INTO comments (id, service_id, user_id, comment, created_at)
            VALUES (:id, :service_id, :user_id, json(:comment), :created_at)
        "#)?;

        statement.bind((":id", row.id.as_str()))?;
        statement.bind((":service_id", row.service_id.as_str()))?;
        statement.bind((":user_id", row.user_id.as_str()))?;
        statement.bind((":comment", row.comment.as_str()))?;
        statement.bind((":created_at", row.created_at.as_str()))?;

        let state = statement.next()?;
        Ok(())
    }

    pub(crate) async fn lock_connection(&self) -> MutexGuard<'_, Option<Connection>> {
        self.connection.lock().await
    }

    pub(crate) fn new_connection(app: &AppHandle) -> Result<Connection> {
        let mut path = utils::prepare_app_data_path(app)?;
        path.push("comments.db");
        
        let connection = sqlite::open(path.clone())?;

        let schema = r#"
            BEGIN TRANSACTION;

            CREATE TABLE IF NOT EXISTS comments (
                id TEXT NOT NULL PRIMARY KEY, 
                service_id TEXT NOT NULL, 
                user_id TEXT NOT NULL, 
                comment JSON NOT NULL, 
                created_at TIMESTAMP NOT NULL
            );

            COMMIT;
        "#;

        connection.execute(schema)?;
        Ok(connection)
    }
}