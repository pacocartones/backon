use std::cell::Cell;

use backon_macros::backon;

#[backon(context = true)]
async fn read(value: Cell<u32>) -> Result<u32, ()> {
    #[cfg(any())]
    return Err(());
    Ok(value.get())
}

fn require_send(_: impl Send) {}

fn main() {
    require_send(read(Cell::new(42)));
}
