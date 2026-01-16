use serde::{Deserialize,Serialize};
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize)]
pub struct Article{
    pub id:Uuid,
    pub title:String,
    pub content: String,
}
#[derive(Debug, Deserialize)]
pub struct CreateArticle{
    pub title:String,
    pub content:String,
}