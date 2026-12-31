# Apache OpenDAL™ sled Service

[![CI](https://github.com/opendal-contrib/opendal-service-sled/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-sled/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-sled/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-sled` provides an embedded key-value storage backend backed by `sled`
for applications built with Apache OpenDAL™.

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
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_sled::{register_sled_service, Sled};

fn build_operator(builder: Sled) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_sled_service(OperatorRegistry::get());
}
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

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
`cargo test`.

## Documentation

- [Service configuration and examples](https://opendal.apache.org/services/sled)
- [Rust API documentation](https://docs.rs/opendal-service-sled)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-sled/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-sled/blob/main/NOTICE).
