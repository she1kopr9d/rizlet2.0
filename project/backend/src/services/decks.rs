use crate::{api::dto::administration::*,common::pagination::{Page,Pagination},repositories::user_decks,services::error::ServiceError,state::AppState};
use std::future::Future;
fn error(e:sqlx::Error)->ServiceError {match e {sqlx::Error::RowNotFound=>ServiceError::NotFound,sqlx::Error::Database(ref d) if d.is_foreign_key_violation()=>ServiceError::Validation("Выбранный язык или тег не найден".into()),sqlx::Error::Database(ref d) if d.is_unique_violation()=>ServiceError::Conflict("Такая запись уже существует"),e=>e.into()}}
fn valid(v:String,max:usize)->Result<String,ServiceError>{let v=v.trim();if v.is_empty()||v.chars().count()>max{Err(ServiceError::Validation(format!("Поле должно содержать от 1 до {max} символов")))}else{Ok(v.into())}}
fn language(v:String)->Result<String,ServiceError>{let v=v.trim().to_ascii_lowercase();if v.len()!=2||!v.bytes().all(|b|b.is_ascii_lowercase()){Err(ServiceError::Validation("Укажите язык из списка".into()))}else{Ok(v)}}
pub fn canonical_tag(raw: &str) -> Result<(String, String), ServiceError> {
    let display = raw.trim().trim_start_matches('#').trim();
    if display.is_empty() || display.chars().count() > 80 {
        return Err(ServiceError::Validation("Хэштег должен содержать от 1 до 80 символов".into()));
    }
    let mut slug = String::new();
    let mut separator = false;
    for ch in display.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            slug.push(ch);
            separator = false;
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !slug.is_empty() && !separator { slug.push('-'); separator = true; }
        } else if !slug.is_empty() && !separator {
            slug.push('-');
            separator = true;
        }
    }
    while slug.ends_with('-') { slug.pop(); }
    if slug.is_empty() || slug.len() > 80 {
        return Err(ServiceError::Validation("Некорректная длина хэштега".into()));
    }
    Ok((slug, display.to_string()))
}
fn clean(mut i:UserDeckInput)->Result<(UserDeckInput,Vec<(String,String)>),ServiceError>{
 i.title=valid(i.title,255)?;i.source_code=language(i.source_code)?;i.target_code=language(i.target_code)?;
 if i.source_code==i.target_code{return Err(ServiceError::Validation("Выберите разные языки".into()))}
 let mut tags=std::collections::BTreeMap::new();
 for value in &i.tags { let (slug,name)=canonical_tag(value)?; tags.entry(slug).or_insert(name); }
 for card in &mut i.cards { card.term=valid(std::mem::take(&mut card.term),2000)?;card.translation=valid(std::mem::take(&mut card.translation),2000)?; }
 if i.cards.len()>500{return Err(ServiceError::Validation("В одном запросе можно сохранить не более 500 карточек".into()))}
 i.tags.clear();Ok((i,tags.into_iter().collect()))
}
pub trait Command {
 type Output;
 fn execute(self,state:&AppState)->impl Future<Output=Result<Self::Output,ServiceError>>+Send;
}
pub async fn dispatch<C:Command>(state:&AppState,command:C)->Result<C::Output,ServiceError>{command.execute(state).await}
pub struct SaveDeck { pub owner_id:u64,pub input:UserDeckInput }
impl Command for SaveDeck {
 type Output=u64;
 async fn execute(self,state:&AppState)->Result<u64,ServiceError>{
  let (input,tags)=clean(self.input)?;
  let cards=input.cards.iter().map(|card|(card.term.clone(),card.translation.clone())).collect();
  user_decks::create(&state.db,self.owner_id,input,tags,cards).await.map_err(error)
 }
}
pub struct UpdateDeck { pub owner_id:u64,pub deck_id:u64,pub input:UserDeckUpdate }
impl Command for UpdateDeck {
 type Output=();
 async fn execute(self,state:&AppState)->Result<(),ServiceError>{
  let title=valid(self.input.title,255)?;
  let source=language(self.input.source_code)?;
  let target=language(self.input.target_code)?;
  if source==target{return Err(ServiceError::Validation("Выберите разные языки".into()))}
  user_decks::update_metadata(&state.db,self.owner_id,self.deck_id,title,source,target,self.input.is_public).await.map_err(error)
 }
}
pub async fn add_tag(s:&AppState,u:u64,id:u64,value:String)->Result<(),ServiceError>{
 let tag=canonical_tag(&value)?;user_decks::add_tag(&s.db,u,id,tag).await.map_err(error)
}
pub async fn mine(s:&AppState,u:u64,p:Pagination)->Result<Page<UserDeckSummary>,ServiceError>{Ok(user_decks::my_decks(&s.db,u,p).await?)}
pub async fn browse(s:&AppState,u:u64,p:Pagination,f:&CatalogFilter)->Result<Page<UserDeckSummary>,ServiceError>{if f.q.as_deref().unwrap_or("").chars().count()>100{return Err(ServiceError::Validation("Запрос поиска длиннее 100 символов".into()))} Ok(user_decks::browse(&s.db,u,p,f).await?)}
pub async fn catalog(s:&AppState)->Result<Catalog,ServiceError>{Ok(crate::repositories::catalog::catalog(&s.db).await?)}
pub async fn create(s:&AppState,u:u64,i:UserDeckInput)->Result<u64,ServiceError>{dispatch(s,SaveDeck{owner_id:u,input:i}).await}
pub async fn update(s:&AppState,u:u64,id:u64,i:UserDeckUpdate)->Result<(),ServiceError>{dispatch(s,UpdateDeck{owner_id:u,deck_id:id,input:i}).await}
pub async fn fork(s:&AppState,u:u64,id:u64)->Result<u64,ServiceError>{user_decks::fork(&s.db,u,id).await.map_err(error)}
pub async fn detail(s:&AppState,u:u64,id:u64)->Result<UserDeckDetails,ServiceError>{user_decks::detail(&s.db,u,id).await.map_err(error)}
pub async fn subscribe(s:&AppState,u:u64,id:u64)->Result<(),ServiceError>{user_decks::subscribe(&s.db,u,id).await.map_err(error)}
pub async fn unsubscribe(s:&AppState,u:u64,id:u64)->Result<(),ServiceError>{user_decks::unsubscribe(&s.db,u,id).await?;Ok(())}
pub async fn add_card(s:&AppState,u:u64,id:u64,i:UserCardInput)->Result<(),ServiceError>{user_decks::append_card(&s.db,u,id,valid(i.term,2000)?,valid(i.translation,2000)?).await.map_err(error)}
pub async fn import_cards(s:&AppState,u:u64,id:u64,cards:Vec<UserCardInput>)->Result<usize,ServiceError>{
 if cards.is_empty(){return Err(ServiceError::Validation("Добавьте хотя бы одну карточку для импорта".into()))}
 if cards.len()>500{return Err(ServiceError::Validation("За один раз можно импортировать не более 500 карточек".into()))}
 let cards=cards.into_iter().map(|card|Ok((valid(card.term,2000)?,valid(card.translation,2000)?))).collect::<Result<Vec<_>,ServiceError>>()?;
 user_decks::append_cards(&s.db,u,id,cards).await.map_err(error)
}
pub async fn delete_card(s:&AppState,u:u64,id:u64,c:u64)->Result<(),ServiceError>{user_decks::delete_card(&s.db,u,id,c).await.map_err(error)}
