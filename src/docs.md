## Capabilities

Depending on its configuration and the backing system, this service can expose:

- [ ] create_dir
- [x] stat
- [x] read
- [x] write
- [x] delete
- [x] list
- [ ] copy
- [ ] rename
- [ ] ~~presign~~

Inspect the effective capability set with [`opendal_core::Operator::info`] and
[`opendal_core::OperatorInfo::capability`] after building an operator.

## Configuration

Use [`crate::SledConfig`] for serializable configuration and this builder's
methods for direct construction.

- `datadir`: required path to the Sled data directory. Sled creates it if it
  does not exist.
- `tree`: optional named tree within that database. When omitted, the default
  Sled tree is used. Different trees in the same `datadir` are isolated.
- `root`: optional root prefix within the selected tree. Defaults to `/`.

## Example

### Via Builder

```rust,no_run
use opendal_core::Operator;
use opendal_core::Result;
use opendal_service_sled::Sled;

#[tokio::main]
async fn main() -> Result<()> {
    let builder = Sled::default()
        .datadir("/tmp/opendal/sled");

    let op: Operator = Operator::new(builder)?;
    Ok(())
}
```

### Via Builder with a named tree

```rust,no_run
use opendal_core::Operator;
use opendal_core::Result;
use opendal_service_sled::Sled;

#[tokio::main]
async fn main() -> Result<()> {
    let builder = Sled::default()
        .datadir("/tmp/opendal/sled")
        .tree("sled-tree");

    let op: Operator = Operator::new(builder)?;
    Ok(())
}
```
