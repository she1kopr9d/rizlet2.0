use crate::models::{permission, role, user};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
pub struct AdminUserResponse {
    pub id: u64,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

impl From<user::AdminUser> for AdminUserResponse {
    fn from(model: user::AdminUser) -> Self {
        Self {
            id: model.id,
            display_name: model.display_name,
            avatar_asset_id: model.avatar_asset_id,
            username: model.username,
            email: model.email,
            created_at: model.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct PublicProfileResponse {
    pub username: String,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub public_deck_count: i64,
    pub public_card_count: i64,
    pub day_streak: i64,
}

impl From<user::PublicProfile> for PublicProfileResponse {
    fn from(model: user::PublicProfile) -> Self {
        Self {
            username: model.username,
            display_name: model.display_name,
            avatar_asset_id: model.avatar_asset_id,
            created_at: model.created_at,
            public_deck_count: model.public_deck_count,
            public_card_count: model.public_card_count,
            day_streak: model.day_streak,
        }
    }
}

#[derive(Serialize)]
pub struct PublicDeckResponse {
    pub deck_id: u64,
    pub title: String,
    pub source_code: String,
    pub target_code: String,
    pub card_count: i64,
    pub tags: String,
}

impl From<user::PublicDeck> for PublicDeckResponse {
    fn from(model: user::PublicDeck) -> Self {
        Self {
            deck_id: model.deck_id,
            title: model.title,
            source_code: model.source_code,
            target_code: model.target_code,
            card_count: model.card_count,
            tags: model.tags,
        }
    }
}

#[derive(Serialize)]
pub struct PermissionResponse {
    pub id: u64,
    pub code: String,
    pub verbose_name: String,
}

impl From<permission::Permission> for PermissionResponse {
    fn from(model: permission::Permission) -> Self {
        Self {
            id: model.id,
            code: model.code,
            verbose_name: model.verbose_name,
        }
    }
}

#[derive(Serialize)]
pub struct RoleResponse {
    pub id: u64,
    pub verbose_name: String,
    pub permissions: Vec<String>,
}

impl From<role::RoleWithPermissions> for RoleResponse {
    fn from(model: role::RoleWithPermissions) -> Self {
        Self {
            id: model.id,
            verbose_name: model.verbose_name,
            permissions: model.permissions,
        }
    }
}
