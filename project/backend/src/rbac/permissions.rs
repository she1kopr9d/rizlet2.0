//! Единственный источник правды о правах в системе.
//!
//! Добавить право = добавить:
//!   1. `PermissionDef` константу с code + verbose_name
//!   2. Его в `ALL`
//!   3. Маркерную структуру `impl Permission`
//!
//! `validate_registry()` при старте проверит, что все три добавлены.
//! `sync_permissions()` при старте приведёт БД в соответствие с `ALL`.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
pub struct PermissionDef {
    pub code: &'static str,
    pub verbose_name: &'static str,
}

pub const USERS_READ: PermissionDef = PermissionDef {
    code: "users.read",
    verbose_name: "Просмотр пользователей",
};

pub const USERS_WRITE: PermissionDef = PermissionDef {
    code: "users.write",
    verbose_name: "Создание и редактирование пользователей",
};

pub const ADMIN_PANEL: PermissionDef = PermissionDef {
    code: "admin.panel",
    verbose_name: "Доступ к админ-панели",
};

pub const ROLES_MANAGE: PermissionDef = PermissionDef {
    code: "roles.manage",
    verbose_name: "Управление ролями и правами",
};

pub const CONTENT_MANAGE: PermissionDef = PermissionDef {
    code: "content.manage",
    verbose_name: "Управление учебными материалами",
};

pub const ANALYTICS_VIEW: PermissionDef = PermissionDef {
    code: "analytics.view",
    verbose_name: "Просмотр аналитики обучения",
};

pub struct AnalyticsView;
impl Permission for AnalyticsView {
    const CODE: &'static str = ANALYTICS_VIEW.code;
}

pub struct ContentManage;
impl Permission for ContentManage {
    const CODE: &'static str = CONTENT_MANAGE.code;
}

pub const ALL: &[PermissionDef] = &[
    USERS_READ,
    USERS_WRITE,
    ADMIN_PANEL,
    ROLES_MANAGE,
    CONTENT_MANAGE,
    ANALYTICS_VIEW,
];

pub trait Permission {
    const CODE: &'static str;
}

pub struct UsersRead;
impl Permission for UsersRead {
    const CODE: &'static str = USERS_READ.code;
}

pub struct UsersWrite;
impl Permission for UsersWrite {
    const CODE: &'static str = USERS_WRITE.code;
}

pub struct AdminPanel;
impl Permission for AdminPanel {
    const CODE: &'static str = ADMIN_PANEL.code;
}

pub struct RolesManage;
impl Permission for RolesManage {
    const CODE: &'static str = ROLES_MANAGE.code;
}

pub fn validate_registry() -> Result<(), String> {
    let registry_codes: HashSet<&'static str> = ALL.iter().map(|p| p.code).collect();

    if registry_codes.len() != ALL.len() {
        return Err("Дубликаты code в ALL".into());
    }

    let marker_codes: HashSet<&'static str> = [
        <UsersRead as Permission>::CODE,
        <UsersWrite as Permission>::CODE,
        <AdminPanel as Permission>::CODE,
        <ContentManage as Permission>::CODE,
        <RolesManage as Permission>::CODE,
        <AnalyticsView as Permission>::CODE,
    ]
    .into_iter()
    .collect();

    for code in &registry_codes {
        if !marker_codes.contains(code) {
            return Err(format!(
                "Право '{code}' есть в ALL, но нет маркера impl Permission"
            ));
        }
    }
    for code in &marker_codes {
        if !registry_codes.contains(code) {
            return Err(format!("Маркер с кодом '{code}' есть, но нет в ALL"));
        }
    }

    Ok(())
}
