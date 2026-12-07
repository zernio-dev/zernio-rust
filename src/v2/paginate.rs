use std::collections::HashSet;
use std::future::Future;

#[derive(Debug, Clone, PartialEq)]
pub struct CursorPage<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

pub struct CursorWalk<F> {
    fetch: F,
    cursor: Option<String>,
    seen: HashSet<String>,
    finished: bool,
}

impl<F, Fut, T, E> CursorWalk<F>
where
    F: FnMut(Option<String>) -> Fut,
    Fut: Future<Output = Result<CursorPage<T>, E>>,
{
    pub fn new(fetch: F) -> Self {
        CursorWalk {
            fetch,
            cursor: None,
            seen: HashSet::new(),
            finished: false,
        }
    }

    pub async fn next_page(&mut self) -> Option<Result<Vec<T>, E>> {
        if self.finished {
            return None;
        }
        let page = match (self.fetch)(self.cursor.clone()).await {
            Ok(page) => page,
            Err(error) => {
                self.finished = true;
                return Some(Err(error));
            }
        };
        self.advance(page.next_cursor.filter(|_| page.has_more));
        Some(Ok(page.items))
    }

    pub async fn collect_all(mut self) -> Result<Vec<T>, E> {
        let mut items = Vec::new();
        while let Some(page) = self.next_page().await {
            items.extend(page?);
        }
        Ok(items)
    }

    fn advance(&mut self, next_cursor: Option<String>) {
        match next_cursor {
            Some(cursor) if !cursor.is_empty() && self.seen.insert(cursor.clone()) => {
                self.cursor = Some(cursor);
            }
            _ => self.finished = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn page(items: &[u32], next_cursor: Option<&str>, has_more: bool) -> CursorPage<u32> {
        CursorPage {
            items: items.to_vec(),
            next_cursor: next_cursor.map(str::to_owned),
            has_more,
        }
    }

    #[tokio::test]
    async fn follows_the_cursor_until_has_more_is_false() {
        let requested = RefCell::new(Vec::new());
        let walk = CursorWalk::new(|cursor: Option<String>| {
            requested.borrow_mut().push(cursor.clone());
            async move {
                Ok::<_, String>(match cursor.as_deref() {
                    None => page(&[1, 2], Some("c1"), true),
                    Some("c1") => page(&[3, 4], Some("c2"), true),
                    _ => page(&[5], None, false),
                })
            }
        });
        assert_eq!(walk.collect_all().await.unwrap(), vec![1, 2, 3, 4, 5]);
        assert_eq!(
            *requested.borrow(),
            vec![None, Some("c1".to_owned()), Some("c2".to_owned())]
        );
    }

    #[tokio::test]
    async fn stops_on_a_repeated_cursor() {
        let calls = RefCell::new(0);
        let walk = CursorWalk::new(|_cursor: Option<String>| {
            *calls.borrow_mut() += 1;
            async { Ok::<_, String>(page(&[1], Some("same"), true)) }
        });
        assert_eq!(walk.collect_all().await.unwrap(), vec![1, 1]);
        assert_eq!(*calls.borrow(), 2);
    }

    #[tokio::test]
    async fn an_error_ends_the_walk() {
        let mut walk = CursorWalk::new(|_cursor: Option<String>| async {
            Err::<CursorPage<u32>, _>("boom".to_owned())
        });
        assert_eq!(walk.next_page().await, Some(Err("boom".to_owned())));
        assert_eq!(walk.next_page().await, None);
    }
}
