A direct `?` in an async context body.

```compile_fail,E0277
use std::num::ParseIntError;
use backon_macros::backon;

#[backon(context = true)]
async fn parse(value: String) -> Result<u32, ParseIntError> {
    let parsed = value.parse::<u32>()?;
    Ok(parsed)
}
```

A direct `?` in a blocking context body.

```compile_fail,E0277
use std::num::ParseIntError;
use backon_macros::backon;

#[backon(context = true)]
fn parse(value: String) -> Result<u32, ParseIntError> {
    let parsed = value.parse::<u32>()?;
    Ok(parsed)
}
```

A direct `return` in an async context body.

```compile_fail,E0308
use std::num::ParseIntError;
use backon_macros::backon;

#[backon(context = true)]
async fn parse(value: String) -> Result<u32, ParseIntError> {
    if value.is_empty() {
        return Ok(0);
    }
    value.parse::<u32>()
}
```

A direct `return` in a blocking context body.

```compile_fail,E0308
use std::num::ParseIntError;
use backon_macros::backon;

#[backon(context = true)]
fn parse(value: String) -> Result<u32, ParseIntError> {
    if value.is_empty() {
        return Ok(0);
    }
    value.parse::<u32>()
}
```

Control: a `Cell` argument keeps the future `Send` without an inner block.

```
use std::cell::Cell;
use backon_macros::backon;

#[backon(context = true)]
async fn read(value: Cell<u32>) -> Result<u32, ()> {
    Ok(value.get())
}

fn require_send(_: impl Send) {}

fn main() {
    require_send(read(Cell::new(42)));
}
```

The inner block borrows it, and the future is not `Send`.

```compile_fail,E0277
use std::cell::Cell;
use backon_macros::backon;

#[backon(context = true)]
async fn read(value: Cell<u32>) -> Result<u32, ()> {
    async { Ok(value.get()) }.await
}

fn require_send(_: impl Send) {}

fn main() {
    require_send(read(Cell::new(42)));
}
```

Control: an argument can be moved and assigned again without an inner block.

```
use backon_macros::backon;

#[backon(context = true)]
fn upper(mut value: String) -> Result<usize, ()> {
    let owned = value;
    value = owned.to_uppercase();
    Ok(value.len())
}

fn main() {
    assert_eq!(upper(String::from("abc")), Ok(3));
}
```

Not inside the closure.

```compile_fail,E0382
use backon_macros::backon;

#[backon(context = true)]
fn upper(mut value: String) -> Result<usize, ()> {
    (|| {
    let owned = value;
    value = owned.to_uppercase();
    Ok(value.len())
    })()
}

fn main() {
    assert_eq!(upper(String::from("abc")), Ok(3));
}
```

`Context mode`: an associated function without a receiver works.

```
use backon_macros::backon;

struct Owner;

impl Owner {
    #[backon(context = true)]
    fn take(payload: String) -> Result<String, ()> {
        Ok(payload.clone())
    }
}

fn main() {
    assert_eq!(Owner::take(String::from("a")), Ok(String::from("a")));
}
```

