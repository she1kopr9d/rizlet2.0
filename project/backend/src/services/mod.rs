pub mod auth;
pub mod error;
pub mod jwt;
pub mod password;
pub mod tokens;
pub mod rbac;
pub mod users;
pub mod learning;
// Core equations are consumed by the lesson/exam/review services as those workflows are added.
#[allow(dead_code)]
pub mod math_model;

pub mod profiles;

pub mod administration;
pub mod decks;
