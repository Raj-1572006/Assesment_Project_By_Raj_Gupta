use axum::{
    extract::{State, Path},
    Json,
};

use uuid::Uuid;
use sqlx::PgPool;
use redis::Client;

use crate::{
    models::{Article, CreateArticle},
    cache::{get_cache, set_cache},
};

#[derive(Clone)]

pub struct AppState{
    pub db:PgPool,
    pub redis: redis::Client,
}

pub async fn create_article(
    State(state):State<AppState>,
    Json(payload):Json<CreateArticle>,
)->Json<Article>{
    let article =Article {
        id:Uuid::new_v4(),
        title:payload.title,
        content:payload.content,
    };
    sqlx::query!(
        "INSERT INTO articles(id,title,content) Values ($1,$2,$3)",
        article.id,article.title,article.content
    ).execute(&state.db).await.unwrap();

    Json(article)
}
pub async fn get_article(
    Path(id):Path<Uuid>,
    State(state):State<AppState>,
)->Json<Article>{
    let cache_key=format!("article:{id}");
    if let Some(cached) =get_cache(&cache_key, &state.redis).await{
        return Json(serde_json::from_str(&cached).unwrap());
    } 
    let article=sqlx::query_as!(
        Article,
        "SELECT id, title, content FROM articles WHERE id=$1",
        id
    ).fetch_one(&state.db).await.unwrap();

    set_cache(&cache_key,
    &serde_json::to_string(&article).unwrap(), &state.redis).await;
    Json(article)
}