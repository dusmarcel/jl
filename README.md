# jl

Idiomatic, async access to the REST API of [j-lawyer.org](https://www.j-lawyer.org) from Rust.

j-lawyer.org is an open-source law office management software. Its server
provides a REST API below `/j-lawyer-io/rest`. This crate wraps that API in
typed Rust methods.

> **Status:** early development. Only a small part of the API is covered so
> far, and the interface may still change.

## Installation

The crate is not published on crates.io. Add it as a Git dependency:

```toml
[dependencies]
jl = { git = "https://github.com/dusmarcel/jl" }
```

## Example

```rust,no_run
#[tokio::main]
async fn main() -> Result<(), jl::Error> {
    let jlc = jl::JLC::new("admin", "secret", "jlawyer.example.com", 8080, false);

    for case in jlc.cases_list().await? {
        println!("{case}\n");
    }
    Ok(())
}
```

`JLC::new` takes the user name, password, host, port and whether to use
HTTPS. The API is expected at `http(s)://<host>:<port>/j-lawyer-io/rest`.

## Supported endpoints

| Endpoint             | Method             |
|----------------------|--------------------|
| `GET /v1/cases/list` | `JLC::cases_list`  |

Other endpoints can be called with `JLC::get`, which returns the raw HTTP
response.

## Language

The API and documentation are in English. Text meant for end users, such as
the `Display` output of `Case` and the error messages, is in German, because j-lawyer.org is used
almost exclusively in German-speaking countries.

## Development

```sh
cargo test       # unit tests and integration tests against a local mock server
cargo doc --open # API documentation
```

The tests need no running j-lawyer server.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE_APACHE](LICENSE_APACHE))
- MIT license ([LICENSE_MIT](LICENSE_MIT))

at your option.
