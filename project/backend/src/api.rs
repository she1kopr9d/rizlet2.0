#[allow(dead_code)] // Table projections are picked up when their routes are implemented.
pub mod dto;
pub mod error;
pub mod v1;
pub mod extractors;
pub mod response;
pub mod pagination;

#[cfg(test)]
mod tests;
