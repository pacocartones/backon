use std::cell::Cell;
use backon_macros::backon;

#[backon(context = true)]
async fn retry_value(value: Cell<u32>) -> Result<u32, ()> {
    Ok(value.get())
}
#[backon(context = true)]
fn retry_blocking(mut value: String) -> Result<usize, ()> {
    let owned = value;
    value = owned.to_uppercase();
    Ok(value.len())
}
#[backon(context = true)]
async fn retry_async(mut value: String) -> Result<usize, ()> {
    let owned = value;
    value = owned.to_uppercase();
    Ok(value.len())
}
#[backon(context = true)]
async fn read(value: Cell<u32>) -> Result<u32, ()> {
    #[cfg(any())]
    return Err(());
    Ok(value.get())
}
fn require_send(_: impl Send) {}
#[tokio::main(flavor = "current_thread")]
async fn main() {
    require_send(retry_value(Cell::new(42)));
    require_send(read(Cell::new(42)));
    assert_eq!(retry_blocking("abc".into()), Ok(3));
    assert_eq!(retry_async("abc".into()).await, Ok(3));
}
