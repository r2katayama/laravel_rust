use app::domain::todo::TITLE_MAX_LENGTH;
use app::http::handlers::todos;
use app::models::Todo;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_todo_list_shows_the_newest_todo_first(app: Application) -> laravel::Result<()> {
    let older = Todo::factory().create().await?;
    let newer = Todo::factory().completed().create().await?;

    app.get("/todos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .has_count("todos", 2)
        .equals("todos.0.id", newer.id)
        .has("todos.0.completed_at")
        .equals("todos.1.id", older.id)
        .equals("todos.1.completed_at", json!(null))
        .equals("titleMaxLength", TITLE_MAX_LENGTH);

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_added(app: Application) -> laravel::Result<()> {
    app.post("/todos")
        .form([("title", "  牛乳を買う  ")])
        .await
        .assert_redirect_to(route!(todos::index)?);

    app.assert_database_has("todos", json!({ "title": "牛乳を買う", "completed_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_todo_needs_a_title(app: Application) {
    for blank in ["", "   ", "\u{3000} "] {
        app.post("/todos")
            .from("/todos")
            .form([("title", blank)])
            .await
            .assert_redirect_back_with_errors(&["title"]);
    }

    app.assert_database_count("todos", 0).await;
}

#[laravel::test]
async fn a_todo_title_cannot_exceed_the_maximum_length(app: Application) {
    let longest = "あ".repeat(TITLE_MAX_LENGTH);

    app.post("/todos")
        .from("/todos")
        .form([("title", format!("{longest}あ"))])
        .await
        .assert_redirect_back_with_errors(&["title"]);
    app.assert_database_count("todos", 0).await;

    app.post("/todos")
        .from("/todos")
        .form([("title", longest.clone())])
        .await
        .assert_valid(&[]);
    app.assert_database_has("todos", json!({ "title": longest })).await;
}

#[laravel::test]
async fn a_todo_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.delete(format!("/todos/{}", todo.id))
        .await
        .assert_redirect_to(route!(todos::index)?);

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_missing_todo_is_not_found(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;
    let url = format!("/todos/{}", todo.id);
    app.delete(&url).await;

    app.delete(&url).await.assert_not_found();

    Ok(())
}
