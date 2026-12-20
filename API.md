# Rizlet API v1

Базовый путь — `/api/v1`. При сборке клиента настройте `VITE_API_URL` с этим префиксом. Для Nginx достаточно `/api/v1`. Защищённые маршруты принимают `Authorization: Bearer <access_token>`. Для управления ролями нужно право `roles.manage`.

## Переход на новый формат

Обновите клиент и сервер одновременно. Обычный JSON-ответ теперь содержит `data`, списки ролей и прав дополнительно содержат `meta`. Ошибки находятся в `error`. Формат входных JSON-объектов не менялся. Статус 204 по-прежнему означает пустое тело.

| Запрос | Результат |
| --- | --- |
| POST /auth/register | 202, сообщение в data.message |
| POST /auth/login | 200, идентификатор проверки в data.challenge_token |
| POST /auth/verify-2fa, POST /auth/refresh | 200, пара токенов в data |
| GET /auth/me | 200, профиль с полными массивами roles и permissions |
| GET /profiles/{username} | 200, публичные поля username, display_name, avatar_asset_id. При отсутствии пользователя 404 |
| GET /auth/sessions | 200, активные refresh-сессии текущего пользователя |
| DELETE /auth/sessions/{id} | 204, отзыв своей сессии; access-токен этой сессии также становится недействительным |
| GET /admin/roles, GET /admin/permissions | 200, страница с meta |
| GET /admin/roles/{id} | 200, отдельная роль с полным набором кодов прав |
| POST /admin/roles | 201, созданная роль |
| GET /admin/users/{id}/roles | 200, объект с user_id и всеми назначенными ролями |
| DELETE /admin/roles/{id}, POST /auth/logout | 204 |

## Фото профиля

У текущего пользователя, публичного профиля и пользователей в админке есть `display_name` и `avatar_asset_id`. При регистрации отображаемое имя совпадает с логином. Отсутствие фото обозначается `null`.

| Запрос относительно /api/v1 | Доступ | Результат |
| --- | --- | --- |
| PUT /auth/me/avatar | Bearer | Тело — байты PNG или JPEG до 2 МиБ и 4096 × 4096. Ответ 200 с `data.avatar_asset_id`. Повторная загрузка заменяет фото |
| GET /profiles/avatars/{asset_id} | Публичный | Изображение текущего аватара. Для других ресурсов 404 |
| DELETE /auth/me/avatar | Bearer | 204, в профиле снова инициалы |

Сервер проверяет содержимое, учитывает ориентацию и сохраняет PNG до 512 × 512 в assets.file_data. Невалидное изображение возвращает 422, превышение лимита размера — 413. Заменённое фото удаляется, если не используется учебным блоком.

## Управление пользователями

| Запрос | Право | Результат |
| --- | --- | --- |
| GET /admin/users?q=anna&page=1&per_page=20 | users.read | Страница пользователей. Поиск по имени, email или точному ID |
| GET /admin/users/{id} | users.read | Карточка пользователя |
| PATCH /admin/users/{id} | users.write | Смена email. Тело запроса содержит поле email |
| DELETE /admin/users/{id} | users.write | Удаление пользователя с назначениями ролей и refresh-сессиями |

Повторяющийся email и попытка удалить собственный аккаунт возвращают 409. Назначение, снятие и редактирование ролей требуют roles.manage.

## Страницы

`GET /api/v1/admin/roles?page=2&per_page=1`

```json
{
  "data": [{"id": 8, "verbose_name": "user", "permissions": []}],
  "meta": {
    "page": 2, "per_page": 1, "total": 2, "total_pages": 2,
    "has_next": false, "has_prev": true
  }
}
```

По умолчанию page = 1 и per_page = 20. Номер страницы — целое от 1 до 4294967295, размер — от 1 до 100. Роли упорядочены по id, права по code и id. COUNT и выборка выполняются в одной транзакции. Каждая роль занимает одну позицию независимо от количества прав. Пустая выборка имеет total_pages = 0. За пределами списка сервер возвращает 200 с пустым data и фактическими итогами, сохраняя запрошенный page. has_prev означает, что page больше 1.

Неверное значение или повтор параметра возвращает 422. Например, для `?page=0` ответ выглядит так

```json
{"error":{"code":"validation_error","message":"Ошибка валидации","details":{"page":"Номер страницы должен быть больше нуля"}}}
```

Для ошибок без привязки к полям details — пустой объект. Клиент читает error.message, а код и поля доступны через AxiosError.response.data.error.

## Как добавить новый список

1. В репозитории подсчитайте записи с теми же фильтрами и ограничениями доступа, что и при выборке. Задайте стабильный ORDER BY с уникальным ключом, передайте pagination.limit() и pagination.offset() через bind. Верните pagination.finish(items, total).
2. В сервисе реализуйте правила доступа и верните Page<T>. В обработчике примите Pagination после проверки прав и верните PaginatedResult<T>. Пример из backend/src/api/v1/admin/handlers.rs

```rust
pub async fn list_roles(
    State(state): State<AppState>,
    _: Requires<RolesManage>,
    pagination: Pagination,
) -> PaginatedResult<RoleWithPermissions> {
    Ok(rbac::list_roles(&state, pagination).await?.into())
}
```

3. На клиенте объявите стабильную функцию PageLoader<T> на уровне модуля и передайте её в usePagination. Для таблицы используйте meta и setPage с компонентом Pagination. Обычные методы HttpClient возвращают содержимое data, а getPage сохраняет метаданные. collectPages предназначена для небольших полных справочников в формах.

## Проверки

В project/backend выполните `cargo test --locked` и `cargo clippy --locked --all-targets -- -D warnings`. Для теста на MySQL 8 задайте RIZLET_TEST_DATABASE_URL для отдельной тестовой базы с правом создавать временные таблицы и запустите `cargo test --locked -- --include-ignored`. Тест создаёт таблицы только в своём соединении.

В project/frontend выполните `npm run build`, `npm run lint` и `node --test tests/api.test.mjs`. Последняя команда проверена на Node 24 с поддержкой TypeScript.

## Сессии пользователя

`GET /auth/sessions` требует access-токен и возвращает только активные сессии текущего пользователя. Объект содержит `id`, время выдачи и окончания refresh-токена, а также `current` для текущей сессии. `DELETE /auth/sessions/{id}` отзывает токен только если он принадлежит авторизованному пользователю; для чужой или уже неактивной сессии сервер отвечает 404. Отзыв сразу блокирует запросы с access-токеном этой сессии.

## Учебные разделы админки

Для всех маршрутов ниже требуется действующая сессия и право `admin.panel`. Чтобы включить редактирование каталога у нужной роли, назначьте ей `content.manage` через редактор ролей. Сервер регистрирует новое право при старте.

| Маршрут относительно /api/v1/admin | Дополнительное право | Назначение |
| --- | --- | --- |
| GET /catalog | — | Языки и теги |
| PUT /catalog/languages | content.manage | Создать или обновить язык по коду |
| PUT /catalog/tags | content.manage | Создать или обновить тег по коду |
| GET /decks | — | Страница словарей |
| POST /decks | content.manage | Создать словарь для указанного владельца |
| GET /decks/{id} | — | Словарь, страница карточек, теги и число подписчиков |
| POST /decks/{id}/cards | content.manage | Добавить карточку с термином и переводом в одной транзакции |
| PUT /decks/{id}/tags/{slug} | content.manage | Привязать существующий тег |
| GET /learning/users/{id} | users.read | Статистика, настройки и обзор обучения пользователя |
| PUT /learning/users/{id}/stats | users.read, users.write | Сохранить счётчики и дату последней активности |
| PUT /learning/users/{id}/settings | users.read, users.write | Сохранить параметры для будущих занятий |
| GET /learning/modules/{id} | users.read | Состав модуля, уроки, задания и порог экзамена |
| GET /learning/sessions/{id}/answers | users.read | Страница ответов конкретной попытки |

Обзор пользователя показывает до 50 модулей, 50 недавних попыток и 50 записей прогресса. Ответы, попытки и прогресс из этого раздела доступны для чтения. Загрузка файлов в этом разделе не предусмотрена. Текстовые ресурсы карточек создаются автоматически при сохранении.
