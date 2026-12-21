import { get_auth_client } from '../../services/_token_service'
export type Language={code:string;name:string;native_name:string}
export type Tag={slug:string;name:string}
export type Deck={deck_id:number;title:string;creator_id:number;owner_id:number;parent_deck_id:number|null;source_code:string;target_code:string;is_public:boolean;card_count:number;subscribed:boolean;used_in_learning:boolean;creator_name:string;tags:string}
export type Card={card_id:number;position:number;term:string|null;translation:string|null}
export type Details={deck:Deck;cards:Card[];editable:boolean}
export async function catalog(signal?:AbortSignal){return (await get_auth_client()).get<{languages:Language[];tags:Tag[]}>('/decks/catalog',{signal})}
export async function list(path:string,params:Record<string,string|number|undefined>,signal?:AbortSignal){return (await get_auth_client()).getPage<Deck>(path,params,signal)}
export async function detail(id:number,signal?:AbortSignal){return (await get_auth_client()).get<Details>('/decks/'+id,{signal})}
export async function create(input:{title:string;source_code:string;target_code:string;is_public:boolean;tags:string[];cards:Array<{term:string;translation:string}>}){return (await get_auth_client()).post<number>('/decks/mine',input)}
export async function update(id:number,input:{title:string;source_code:string;target_code:string;is_public:boolean}){return (await get_auth_client()).put<void>(`/decks/${id}`,input)}
export async function removeDeck(id:number){return (await get_auth_client()).delete<void>(`/decks/${id}`)}
export async function adminRemoveDeck(id:number){return (await get_auth_client()).delete<void>(`/admin/decks/${id}`)}
export async function card(id:number,term:string,translation:string){return (await get_auth_client()).post<void>(`/decks/${id}/cards`,{term,translation})}
export async function importCards(id:number,cards:Array<{term:string;translation:string}>){return (await get_auth_client()).post<number>(`/decks/${id}/cards/import`,{cards})}
export async function addTag(id:number,tag:string){return (await get_auth_client()).put<void>(`/decks/${id}/tags`,{tag})}
export async function removeTag(id:number,tag:string){return (await get_auth_client()).delete<void>(`/decks/${id}/tags/${encodeURIComponent(tag)}`)}
export async function removeCard(id:number,cardId:number){return (await get_auth_client()).delete<void>(`/decks/${id}/cards/${cardId}`)}
export async function subscribe(id:number){return (await get_auth_client()).post<void>(`/decks/${id}/subscription`)}
export async function unsubscribe(id:number){return (await get_auth_client()).delete<void>(`/decks/${id}/subscription`)}
export async function fork(id:number){return (await get_auth_client()).post<number>(`/decks/${id}/fork`)}
