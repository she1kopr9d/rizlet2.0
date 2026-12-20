use axum::{Router,Json,extract::{Path,Query,State},http::StatusCode,routing::{get,post,delete,put}};
use serde::Deserialize;
use crate::{api::{error::ApiError,extractors::CurrentUser,response::{ApiResponse,ApiResult,PaginatedResult}},api::dto::administration::{CatalogFilter,UserCardInput,UserCardsInput,UserDeckInput,UserDeckUpdate,UserTagInput,UserDeckSummary,UserDeckDetails,Catalog},common::pagination::Pagination,services::decks,state::AppState};
#[derive(Deserialize)]struct Filters{q:Option<String>,source:Option<String>,target:Option<String>,tag:Option<String>,sort:Option<String>}
pub fn routes()->Router<AppState>{Router::new().route("/catalog",get(catalog)).route("/browse",get(browse)).route("/mine",get(mine).post(create)).route("/{id}",get(detail).put(update)).route("/{id}/fork",post(fork)).route("/{id}/subscription",post(subscribe).delete(unsubscribe)).route("/{id}/cards",post(card)).route("/{id}/cards/import",post(import_cards)).route("/{id}/cards/{card}",delete(remove_card)).route("/{id}/tags",put(add_tag))}
async fn catalog(State(s):State<AppState>,_:CurrentUser)->ApiResult<Catalog>{Ok(ApiResponse::ok(decks::catalog(&s).await?))}
async fn mine(State(s):State<AppState>,u:CurrentUser,p:Pagination)->PaginatedResult<UserDeckSummary>{Ok(decks::mine(&s,u.id,p).await?.into())}
async fn browse(State(s):State<AppState>,u:CurrentUser,p:Pagination,Query(f):Query<Filters>)->PaginatedResult<UserDeckSummary>{Ok(decks::browse(&s,u.id,p,&CatalogFilter{q:f.q,source:f.source,target:f.target,tag:f.tag,sort:f.sort}).await?.into())}
async fn create(State(s):State<AppState>,u:CurrentUser,Json(i):Json<UserDeckInput>)->Result<(StatusCode,ApiResponse<u64>),ApiError>{Ok((StatusCode::CREATED,ApiResponse::ok(decks::create(&s,u.id,i).await?)))}
async fn detail(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>)->ApiResult<UserDeckDetails>{Ok(ApiResponse::ok(decks::detail(&s,u.id,id).await?))}
async fn update(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>,Json(i):Json<UserDeckUpdate>)->Result<StatusCode,ApiError>{decks::update(&s,u.id,id,i).await?;Ok(StatusCode::NO_CONTENT)}
async fn fork(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>)->Result<(StatusCode,ApiResponse<u64>),ApiError>{Ok((StatusCode::CREATED,ApiResponse::ok(decks::fork(&s,u.id,id).await?)))}
async fn subscribe(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>)->Result<StatusCode,ApiError>{decks::subscribe(&s,u.id,id).await?;Ok(StatusCode::NO_CONTENT)}
async fn unsubscribe(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>)->Result<StatusCode,ApiError>{decks::unsubscribe(&s,u.id,id).await?;Ok(StatusCode::NO_CONTENT)}
async fn card(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>,Json(i):Json<UserCardInput>)->Result<StatusCode,ApiError>{decks::add_card(&s,u.id,id,i).await?;Ok(StatusCode::NO_CONTENT)}
async fn import_cards(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>,Json(i):Json<UserCardsInput>)->ApiResult<usize>{Ok(ApiResponse::ok(decks::import_cards(&s,u.id,id,i.cards).await?))}
async fn remove_card(State(s):State<AppState>,u:CurrentUser,Path((id,card)):Path<(u64,u64)>)->Result<StatusCode,ApiError>{decks::delete_card(&s,u.id,id,card).await?;Ok(StatusCode::NO_CONTENT)}
async fn add_tag(State(s):State<AppState>,u:CurrentUser,Path(id):Path<u64>,Json(i):Json<UserTagInput>)->Result<StatusCode,ApiError>{decks::add_tag(&s,u.id,id,i.tag).await?;Ok(StatusCode::NO_CONTENT)}
