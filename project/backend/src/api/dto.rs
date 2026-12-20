//! Read DTOs for the MySQL schema in database/scripts/rizlet.sql.
//! Project only the fields needed by each endpoint and enforce access there.
//! Credentials and binary file data are excluded. Existing endpoint contracts
//! remain in their v1 modules. DECIMAL fields serialize as exact strings.

pub mod content;
pub mod identity;
pub mod learning;

pub mod administration;
