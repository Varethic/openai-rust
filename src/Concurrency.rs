use crate::Error;
use futures_util::{StreamExt, stream};
use std::future::Future;

// Bounded native futures, no detached background requests. Order is input order.
pub async fn RunBounded<T, R, F, Fut>(inputs: Vec<T>, limit: usize, run: F) -> Result<Vec<R>, Error>
where
    F: Fn(T) -> Fut,
    Fut: Future<Output = R>,
{
    if limit == 0 || limit > 1024 {
        return Err(Error::InvalidRequest("Invalid concurrency limit".into()));
    }
    let mut results = stream::iter(inputs.into_iter().enumerate())
        .map(|(index, input)| {
            let future = run(input);
            async move { (index, future.await) }
        })
        .buffer_unordered(limit)
        .collect::<Vec<_>>()
        .await;
    results.sort_unstable_by_key(|(index, _)| *index);
    Ok(results.into_iter().map(|(_, result)| result).collect())
}
