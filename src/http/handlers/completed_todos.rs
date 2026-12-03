use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::domain;
use crate::http::handlers::todos;
use crate::models::Todo;

pub async fn store(mut todo: Todo) -> laravel::Result<Redirect> {
    let completed_at = domain::todo::complete(todo.completed_at, laravel::now().timestamp());

    update!(todo { completed_at }).await?;

    Ok(redirect!(todos::index))
}

pub async fn destroy(mut todo: Todo) -> laravel::Result<Redirect> {
    update!(todo {
        completed_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(todos::index))
}
