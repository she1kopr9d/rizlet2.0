use serde::Serialize;

#[derive(Clone, Copy, Debug)]
pub struct Pagination {
    page: u32,
    per_page: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaginationMeta {
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_prev: bool,
}

pub struct Page<T> {
    pub items: Vec<T>,
    pub meta: PaginationMeta,
}

impl<T> Page<T> {
    pub fn map<U>(self, convert: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(convert).collect(),
            meta: self.meta,
        }
    }
}

impl Pagination {
    pub fn new(page: u32, per_page: u32) -> Result<Self, (&'static str, &'static str)> {
        if page == 0 {
            return Err(("page", "Номер страницы должен быть больше нуля"));
        }
        if !(1..=100).contains(&per_page) {
            return Err(("per_page", "Размер страницы должен быть от 1 до 100"));
        }
        Ok(Self { page, per_page })
    }

    pub fn for_list(self, number: Option<u32>) -> Result<Self, crate::common::error::ServiceError> {
        Self::new(number.unwrap_or(self.page), self.per_page)
            .map_err(|(_, msg)| crate::common::error::ServiceError::Validation(msg.into()))
    }
    pub fn limit(self) -> u32 {
        self.per_page
    }

    pub fn offset(self) -> u64 {
        u64::from(self.page - 1) * u64::from(self.per_page)
    }

    pub fn finish<T>(self, items: Vec<T>, total: u64) -> Page<T> {
        Page {
            items,
            meta: self.meta(total),
        }
    }
    pub fn meta(self, total: u64) -> PaginationMeta {
        let total_pages = total.div_ceil(u64::from(self.per_page));
        PaginationMeta {
            page: self.page,
            per_page: self.per_page,
            total,
            total_pages,
            has_prev: self.page > 1,
            has_next: u64::from(self.page) < total_pages,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        assert!(Pagination::new(0, 20).is_err());
        assert!(Pagination::new(1, 0).is_err());
        assert!(Pagination::new(1, 101).is_err());
        assert_eq!(
            Pagination::new(u32::MAX, 100).unwrap().offset(),
            429496729400
        );
    }
    #[test]
    fn exact_and_partial_pages() {
        let p = Pagination::new(2, 20).unwrap();
        assert_eq!(p.offset(), 20);
        let last = p.finish::<u8>(vec![], 40).meta;
        assert!(last.has_prev && !last.has_next);
        assert_eq!(last.total_pages, 2);
        let middle = p.finish::<u8>(vec![], 41).meta;
        assert!(middle.has_prev && middle.has_next);
        assert_eq!(middle.total_pages, 3);
    }
}
