# opendal-service-sled

[![CI](https://github.com/opendal-contrib/opendal-service-sled/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-sled/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/opendal-service-sled.svg)](https://crates.io/crates/opendal-service-sled)
[![docs.rs](https://docs.rs/opendal-service-sled/badge.svg)](https://docs.rs/opendal-service-sled)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-sled/blob/main/LICENSE)

`opendal-service-sled` is an independently developed and released,
community-maintained storage service for Apache OpenDAL™. It provides an
embedded key-value backend backed by `sled` and is maintained outside the Apache
Software Foundation (ASF) under the `opendal-contrib` organization.

This project is derived from the Apache OpenDAL sled service. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project.

Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software
Foundation.

## Compatibility

| `opendal-service-sled` | `opendal-core` | MSRV |
| --- | --- | --- |
| 0.60.0 | 0.60.0 | 1.95 |

## Configuration

`datadir` is required and points to the directory Sled creates or opens. `tree`
is optional; when omitted, the default Sled tree is used, and different trees in
the same `datadir` are isolated. `root` is optional and defaults to `/`.

```rust
use opendal_core::{Operator, Result};
use opendal_service_sled::Sled;

fn build_default_tree() -> Result<Operator> {
    Operator::new(Sled::default().datadir("/tmp/opendal/sled"))
}

fn build_named_tree() -> Result<Operator> {
    Operator::new(
        Sled::default()
            .datadir("/tmp/opendal/sled")
            .tree("sled-tree"),
    )
}
```

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-sled
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, Result};
use opendal_service_sled::Sled;

fn build_operator(builder: Sled) -> Result<Operator> {
    Operator::new(builder)
}
```

`Operator::new` does not require registry setup. For scheme-driven construction
with `Operator::from_uri` or `Operator::via_iter`, register the `sled` scheme on
the process-wide `OperatorRegistry` before building an operator:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_sled::{SLED_SCHEME, register_sled_service};

fn build_from_scheme() -> Result<Operator> {
    register_sled_service(OperatorRegistry::get());
    Operator::via_iter(SLED_SCHEME, [
        ("datadir".to_string(), "/tmp/opendal/sled".to_string()),
        ("tree".to_string(), "sled-tree".to_string()),
    ])
}
```

Scheme-driven configuration also accepts a URI such as
`sled:///tmp/opendal/sled?tree=sled-tree`, with optional `root` set as a query
option. Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the [`opendal-core` crate](https://crates.io/crates/opendal-core)
for composition details.

## Testing

Run the unit, integration, and documentation tests from a clean checkout:

```shell
cargo test
```

These tests use isolated temporary Sled directories and need no external
service or Apache checkout. They cover the default setup (`datadir` only) and
the named `sled-tree` setup, including persistence and isolation between
trees.

The historical behavior setup used `OPENDAL_SLED_DATADIR`, optional
`OPENDAL_SLED_TREE`, and `OPENDAL_SLED_ROOT`; sample values are in
[`.env.example`](.env.example). The service does not read `.env` files or these
environment variables itself. Run both environment-configured setups locally
with:

```shell
./scripts/test-sled.sh
```

The script creates fresh temporary base directories, maps the variables to
operator options, and runs both setups. The test itself creates a unique
disposable database subdirectory inside the configured `OPENDAL_SLED_DATADIR`
directory and removes it on completion, so any existing store at that path stays
unchanged. The script then removes only the temporary directories it created.
The CI workflow runs the same script on Rust 1.95 and stable in addition to
`cargo test`, and checks the packaged crate archive on stable.

## Documentation

- [Rust API documentation](https://docs.rs/opendal-service-sled)
- [Crate on crates.io](https://crates.io/crates/opendal-service-sled)
- [`opendal-core` Rust API documentation](https://docs.rs/opendal-core)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-sled/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-sled/blob/main/NOTICE).
