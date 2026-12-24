use crate::Error;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct PageCursor {
    seen: HashSet<String>,
    pages: usize,
    maxPages: usize,
    finished: bool,
}

impl PageCursor {
    pub fn New(maxPages: usize) -> Result<Self, Error> {
        if maxPages == 0 {
            return Err(Error::InvalidRequest(
                "Pagination requires a positive page limit".into(),
            ));
        }
        Ok(Self {
            seen: HashSet::new(),
            pages: 0,
            maxPages,
            finished: false,
        })
    }

    // Use the actual cursor chosen by the resource's page contract.
    pub fn Advance(
        &mut self,
        cursor: Option<&str>,
        hasMore: bool,
    ) -> Result<Option<String>, Error> {
        if self.finished {
            return Ok(None);
        }
        self.pages = self
            .pages
            .checked_add(1)
            .ok_or(Error::Pagination("Page count overflow"))?;
        if !hasMore {
            self.finished = true;
            return Ok(None);
        }
        if self.pages >= self.maxPages {
            self.finished = true;
            return Err(Error::Pagination("Page limit reached"));
        }
        let Some(cursor) = cursor.filter(|value| !value.is_empty()) else {
            self.finished = true;
            return Err(Error::Pagination("Missing continuation cursor"));
        };
        if !self.seen.insert(cursor.to_owned()) {
            self.finished = true;
            return Err(Error::Pagination("Repeated continuation cursor"));
        }
        Ok(Some(cursor.to_owned()))
    }
}
