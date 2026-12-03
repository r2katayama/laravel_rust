use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::domain::todo::{self, TitleError};
use crate::models::Todo;

#[laravel::input]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required.message("タイトルを入力してください。"))]
    title: String,
}

pub async fn index() -> laravel::Result<Page> {
    let todos = Todo::query().order_by(Todo::id.desc()).get().await?;

    head::merge(Head::new().title("ToDo"));

    Ok(inertia::render(
        "Todos/Index",
        props! { todos, titleMaxLength => todo::TITLE_MAX_LENGTH },
    ))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    let title = match todo::normalize_title(&input.title) {
        Ok(title) => title,
        Err(TitleError::Blank) => invalid!(title => "タイトルを入力してください。"),
        Err(TitleError::TooLong) => invalid!(
            title => format!("タイトルは{}文字以内で入力してください。", todo::TITLE_MAX_LENGTH),
        ),
    };

    create!(Todo { title }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;

    Ok(redirect!(index))
}
