use uuid::Uuid;

/// Core user model used across the backend
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub password_hash: String,
}
