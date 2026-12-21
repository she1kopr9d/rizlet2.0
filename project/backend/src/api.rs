#[allow(dead_code)] // Table projections are picked up when their routes are implemented.
pub mod dto;
pub mod error;
pub mod extractors;
pub mod pagination;
pub mod response;
pub mod v1;

#[cfg(test)]
mod tests;
