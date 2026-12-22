use crate::model::Error;
use crate::model::Error::{NotFound, Unexpected};
use crate::model::user::User;
use crate::model::user::repository::UserRepository;
use async_trait::async_trait;
use sqlx::PgConnection;

pub struct UserRepositoryImpl;

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn find(&self, conn: &mut PgConnection, user_id: i64) -> Result<User, Error> {
        const SQL: &str =
            r#"SELECT "user_id", "name", "email", "password_hash" FROM "user" WHERE user_id = $1"#;

        let user = sqlx::query_as::<_, User>(SQL)
            .bind(user_id)
            .fetch_one(conn)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => NotFound("ユーザが存在しません".to_string()),
                e => Unexpected(e.to_string()),
            })?;

        Ok(user)
    }

    async fn create(&self, conn: &mut PgConnection, user: User) -> Result<i64, Error> {
        const SQL: &str = r#"INSERT INTO "user"("name", "email", "password_hash") VALUES($1, $2, $3) RETURNING "user_id""#;

        let user_id = sqlx::query_scalar(SQL)
            .bind(user.name)
            .bind(user.email)
            .bind(user.password_hash)
            .fetch_one(conn)
            .await
            .map_err(|e| Unexpected(e.to_string()))?;

        Ok(user_id)
    }

    async fn delete(&self, conn: &mut PgConnection, user_id: i64) -> Result<(), Error> {
        const SQL: &str = r#"DELETE FROM "user" WHERE id = $1"#;

        sqlx::query(SQL)
            .bind(user_id)
            .execute(conn)
            .await
            .map_err(|e| Unexpected(e.to_string()))?;

        Ok(())
    }
}
