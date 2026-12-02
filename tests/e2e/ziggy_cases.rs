use laravel::prelude::*;

pub async fn index() -> &'static str { "index" }
pub async fn show(Params(_post): Params<String>) -> &'static str { "show" }
pub async fn files(Params(_path): Params<String>) -> &'static str { "files" }
pub async fn archive() -> &'static str { "archive" }
pub async fn tenant(Params((_account, _user)): Params<(String, u64)>) -> &'static str { "tenant" }
pub async fn update(Params(_post): Params<u64>) -> &'static str { "update" }
pub async fn search() -> &'static str { "search" }
pub async fn webhook() -> &'static str { "webhook" }

pub mod admin {
    pub async fn users() -> &'static str { "users" }
}
