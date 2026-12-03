use laravel::prelude::*;

use crate::http::handlers::{completed_todos, todos, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.delete("/todos/{todo}", todos::destroy);
    route.post("/todos/{todo}/completion", completed_todos::store);
    route.delete("/todos/{todo}/completion", completed_todos::destroy);

    route.fallback(async || laravel::abort(404));
}
