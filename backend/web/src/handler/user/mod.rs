use crate::app::app_state::AppState;
use crate::handler::Error;
use crate::handler::Error::InternalServerError;
use crate::handler::user::get_response::GetResponse;
use crate::handler::user::post_request::PostRequest;
use crate::handler::user::post_response::PostResponse;
use crate::model::user::User;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};

mod get_response;
mod post_request;
mod post_response;

pub(crate) async fn get_handler(
    State(app_state): State<AppState>,
    Extension(user_id): Extension<i64>,
) -> Result<impl IntoResponse, Error> {
    let (executor, repository) = (app_state.executor, app_state.user_repository);

    let user = executor
        .without_commit(async move |conn| Ok(repository.find(conn, user_id).await?))
        .await
        .map_err(Error::from)?;

    Ok((
        StatusCode::OK,
        Json(GetResponse::new(user.name, user.email)),
    ))
}

pub(crate) async fn post_handler(
    State(app_state): State<AppState>,
    Json(request): Json<PostRequest>,
) -> Result<impl IntoResponse, Error> {
    let (jwt, executor, repository) =
        (app_state.jwt, app_state.executor, app_state.user_repository);

    let user_id = executor
        .with_commit(async move |conn| {
            Ok(repository
                .create(
                    conn,
                    User::new(request.name, request.email, request.password)?,
                )
                .await?)
        })
        .await
        .map_err(Error::from)?;

    let token = jwt
        .create_token(user_id)
        .await
        .map_err(|e| InternalServerError(e.to_string()))?;

    Ok((StatusCode::OK, Json(PostResponse::new(token))))
}

pub(crate) async fn delete_handler(
    State(app_state): State<AppState>,
    Extension(user_id): Extension<i64>,
) -> Result<impl IntoResponse, Error> {
    let (executor, repository) = (app_state.executor, app_state.user_repository);

    executor
        .with_commit(async move |conn| {
            repository.find(conn, user_id).await?;
            repository.delete(conn, user_id).await?;
            Ok(())
        })
        .await
        .map_err(Error::from)?;

    Ok(StatusCode::NO_CONTENT)
}
