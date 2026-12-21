import * as remoteApi from './api'
import type { Card, Deck, Details, Language, Tag } from './api'
import type { ImportedDeck } from './import'

export interface StudyService {
  catalog(signal?: AbortSignal): ReturnType<typeof remoteApi.catalog>
  list(path: string, params: Record<string, string | number | undefined>, signal?: AbortSignal): ReturnType<typeof remoteApi.list>
  detail(id: number, signal?: AbortSignal): Promise<Details>
  create(input: { title: string; source_code: string; target_code: string; is_public: boolean; tags: string[]; cards: Array<{ term: string; translation: string }> }): Promise<number>
  update(id: number, input: { title: string; source_code: string; target_code: string; is_public: boolean }): Promise<void>
  removeDeck(id: number): Promise<void>
  adminRemoveDeck(id: number): Promise<void>
  card(id: number, term: string, translation: string): Promise<void>
  importCards(id: number, cards: Array<{ term: string; translation: string }>): Promise<number>
  addTag(id: number, tag: string): Promise<void>
  removeTag(id: number, tag: string): Promise<void>
  removeCard(id: number, cardId: number): Promise<void>
  subscribe(id: number): Promise<void>
  unsubscribe(id: number): Promise<void>
  fork(id: number): Promise<number>
}

/** Remote Proxy centralizes the authenticated HTTP boundary used by the deck screens. */
export class RemoteStudyProxy implements StudyService {
  catalog(signal?: AbortSignal) { return remoteApi.catalog(signal) }
  list(path: string, params: Record<string, string | number | undefined>, signal?: AbortSignal) { return remoteApi.list(path, params, signal) }
  detail(id: number, signal?: AbortSignal) { return remoteApi.detail(id, signal) }
  create(input: Parameters<StudyService['create']>[0]) { return remoteApi.create(input) }
  update(id: number, input: Parameters<StudyService['update']>[1]) { return remoteApi.update(id, input) }
  removeDeck(id: number) { return remoteApi.removeDeck(id) }
  adminRemoveDeck(id: number) { return remoteApi.adminRemoveDeck(id) }
  card(id: number, term: string, translation: string) { return remoteApi.card(id, term, translation) }
  importCards(id: number, cards: Array<{ term: string; translation: string }>) { return remoteApi.importCards(id, cards) }
  addTag(id: number, tag: string) { return remoteApi.addTag(id, tag) }
  removeTag(id: number, tag: string) { return remoteApi.removeTag(id, tag) }
  removeCard(id: number, cardId: number) { return remoteApi.removeCard(id, cardId) }
  subscribe(id: number) { return remoteApi.subscribe(id) }
  unsubscribe(id: number) { return remoteApi.unsubscribe(id) }
  fork(id: number) { return remoteApi.fork(id) }
}

/** Facade provides the page-level deck workflows and keeps parsing separate from transport. */
export class StudyFacade implements StudyService {
  private readonly remote: StudyService
  constructor(remote: StudyService = new RemoteStudyProxy()) { this.remote = remote }
  catalog = (signal?: AbortSignal): ReturnType<StudyService['catalog']> => this.remote.catalog(signal)
  list = (path: string, params: Record<string, string | number | undefined>, signal?: AbortSignal): ReturnType<StudyService['list']> => this.remote.list(path, params, signal)
  detail = (id: number, signal?: AbortSignal) => this.remote.detail(id, signal)
  create = (input: Parameters<StudyService['create']>[0]) => this.remote.create(input)
  update = (id: number, input: Parameters<StudyService['update']>[1]) => this.remote.update(id, input)
  removeDeck = (id: number) => this.remote.removeDeck(id)
  adminRemoveDeck = (id: number) => this.remote.adminRemoveDeck(id)
  card = (id: number, term: string, translation: string) => this.remote.card(id, term, translation)
  importCards = (id: number, cards: Array<{ term: string; translation: string }>) => this.remote.importCards(id, cards)
  addTag = (id: number, tag: string) => this.remote.addTag(id, tag)
  removeTag = (id: number, tag: string) => this.remote.removeTag(id, tag)
  removeCard = (id: number, cardId: number) => this.remote.removeCard(id, cardId)
  subscribe = (id: number) => this.remote.subscribe(id)
  unsubscribe = (id: number) => this.remote.unsubscribe(id)
  fork = (id: number) => this.remote.fork(id)
}

export const studyFacade: StudyService = new StudyFacade()
export type StudyDeckView = Deck
export type StudyCardView = Card
export type StudyLanguage = Language
export type StudyTag = Tag
export type ImportPreview = ImportedDeck
