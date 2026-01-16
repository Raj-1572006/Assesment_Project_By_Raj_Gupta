use redis::AsyncCommands;

pub async fn get_cache(
    key: &str,
    client: &redis::Client,
) -> Option<String> {
    let mut con = client.get_async_connection().await.ok()?;
    con.get(key).await.ok()
}

pub async fn set_cache(
    key: &str,
    val: &str,
    client: &redis::Client,
) {
    if let Ok(mut con) = client.get_async_connection().await {
        let _: Result<(), _> = con.set_ex(key, val, 60).await;
    }
}
