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
| GET /profiles/{username} | 200, публичный профиль только с никнеймом; 404 если пользователь не найден |
| GET /auth/sessions | 200, активные refresh-сессии текущего пользователя |
| DELETE /auth/sessions/{id} | 204, отзыв своей сессии; access-токен этой сессии также становится недействительным |
| GET /admin/roles, GET /admin/permissions | 200, страница с meta |
| GET /admin/roles/{id} | 200, отдельная роль с полным набором кодов прав |
| POST /admin/roles | 201, созданная роль |
| GET /admin/users/{id}/roles | 200, объект с user_id и всеми назначенными ролями |
| DELETE /admin/roles/{id}, POST /auth/logout | 204 |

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
