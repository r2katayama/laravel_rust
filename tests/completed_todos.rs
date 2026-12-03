use app::http::handlers::todos;
use app::models::Todo;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn a_todo_can_be_completed(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.post(format!("/todos/{}/completion", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    assert!(Todo::find_or_fail(todo.id).await?.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn completing_a_completed_todo_keeps_the_first_completion_time(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().completed().create().await?;
    let first = Todo::find_or_fail(todo.id).await?.completed_at;

    app.travel(1.hour());
    app.post(format!("/todos/{}/completion", todo.id))
        .await
        .assert_redirect();

    assert_eq!(Todo::find_or_fail(todo.id).await?.completed_at, first);

    Ok(())
}

#[laravel::test]
async fn a_completed_todo_can_be_reopened(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().completed().create().await?;

    app.delete(format!("/todos/{}/completion", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    assert!(Todo::find_or_fail(todo.id).await?.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn completing_a_missing_todo_is_not_found(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;
    let url = format!("/todos/{}/completion", todo.id);
    todo.delete().await?;

    app.post(&url).await.assert_not_found();
    app.delete(&url).await.assert_not_found();

    Ok(())
}
