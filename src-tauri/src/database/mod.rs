use std::fmt::Display;

use eyre::Result;
use serde::{Deserialize, Serialize};
use sqlite::{Connection, State};
use tauri::AppHandle;
use tokio::{
    fs,
    sync::{Mutex, MutexGuard},
};

use crate::{comments::Comment, utils};

pub mod commands;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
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

#[derive(Default, Serialize, Deserialize)]
pub enum QueryOrder {
    #[serde(rename = "ASC")]
    #[default]
    Ascendent,
    #[serde(rename = "DESC")]
    Descendent,
}

impl Display for QueryOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueryOrder::Ascendent => f.write_str("ASC"),
            QueryOrder::Descendent => f.write_str("DESC"),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Query {
    id_pattern: String,
    user_id_pattern: String,
    display_name_pattern: String,
    comment_pattern: String,
    start_timestamp: String,
    end_timestamp: String,
    order: QueryOrder,
}

impl DatabaseManager {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let connection = Self::new_connection(app)?;
        Ok(Self {
            connection: Mutex::new(Some(connection)),
        })
    }

    pub async fn query(&self, query: Query) -> Result<Vec<CommentRow>> {
        let mut lock = self.lock_connection().await;
        let Some(connection) = &mut *lock else {
            return Ok(vec![]);
        };

        let mut statement = connection.prepare(format!(
            r#"
            SELECT * FROM 'comments'
                WHERE 
                    id LIKE :id_pattern AND
                    user_id LIKE :user_id_pattern AND
                    comment ->> '$.data.displayName' LIKE :display_name_pattern AND
                    comment ->> '$.data.comment' LIKE :comment_pattern AND
                    created_at BETWEEN :start_timestamp AND :end_timestamp
                ORDER BY created_at {}
                LIMIT 0, 30;
        "#,
            query.order
        ))?;

        statement.bind((":id_pattern", query.id_pattern.as_str()))?;
        statement.bind((":user_id_pattern", query.user_id_pattern.as_str()))?;
        statement.bind((":display_name_pattern", query.display_name_pattern.as_str()))?;
        statement.bind((":comment_pattern", query.comment_pattern.as_str()))?;
        statement.bind((":start_timestamp", query.start_timestamp.as_str()))?;
        statement.bind((":end_timestamp", query.end_timestamp.as_str()))?;

        let mut result = vec![];

        while let State::Row = statement.next()? {
            let id = statement.read::<String, _>("id")?;
            let service_id = statement.read::<String, _>("service_id")?;
            let user_id = statement.read::<String, _>("user_id")?;
            let json = statement.read::<String, _>("comment")?;
            let created_at = statement.read::<String, _>("created_at")?;

            let row = CommentRow {
                id,
                service_id,
                user_id,
                comment: json,
                created_at,
            };

            result.push(row);
        }
        Ok(result)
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

        let mut statement = connection.prepare(
            r#"
            INSERT INTO comments (id, service_id, user_id, comment, created_at)
            VALUES (:id, :service_id, :user_id, json(:comment), :created_at)
        "#,
        )?;

        statement.bind((":id", row.id.as_str()))?;
        statement.bind((":service_id", row.service_id.as_str()))?;
        statement.bind((":user_id", row.user_id.as_str()))?;
        statement.bind((":comment", row.comment.as_str()))?;
        statement.bind((":created_at", row.created_at.as_str()))?;

        let _ = statement.next()?;
        Ok(())
    }

    pub async fn clear_database(&self, app: &AppHandle) -> Result<()> {
        let mut lock = self.lock_connection().await;
        _ = lock.take();

        let destination = utils::prepare_app_data_path(app)?;

        let mut file = destination.clone();
        file.push("comments.db");
        let _ = fs::remove_file(file).await;

        let mut file = destination.clone();
        file.push("comments.db-shm");
        let _ = fs::remove_file(file).await;

        let mut file = destination.clone();
        file.push("comments.db-wal");
        let _ = fs::remove_file(file).await;

        *lock = Some(DatabaseManager::new_connection(app)?);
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
