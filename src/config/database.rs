use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection("mysql", ConnectionConfig::new("mysql://laravel:secret@db:3306/laravel"))
        .apply_env(env);

    database
}
