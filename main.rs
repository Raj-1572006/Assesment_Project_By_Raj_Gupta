use axum::{Router,routing::{get,post}};
// use dotenvy::dotenv;
use std::env;
use redis::Client;
mod db;
mod models;
mod handlers;
mod cache;
use handlers::AppState;
use handlers::{create_article, get_article};


#[tokio::main]
async fn main(){
    dotenv().ok();
    let db_url =env::var("DATABASE_URL").unwrap();
    let redis_url=env::var("REDIS_URL").unwrap();

    let pool=db::connect_db(&db_url).await;
    let redis= Client::open(redis_url).unwrap();

    let state = AppState{
        db:pool,
        redis
    };
    let app=
    Router::new()
    .route("/article", post(create_article))
    .route("/article/:id", get(get_article)).with_state(state);


    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();


}
