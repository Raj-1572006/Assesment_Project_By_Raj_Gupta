use sqlx::{PgPool,postgres::PgPoolOptions};

pub async fn connect_db(url: &str)->PgPool{
    PgPoolOptions::new().max_connections(5).connect(url).await.expect("DataBase Connection failed")
}


