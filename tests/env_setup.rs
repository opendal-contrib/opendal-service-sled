// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use opendal_core::Configurator;
use opendal_core::EntryMode;
use opendal_core::ErrorKind;
use opendal_core::Operator;
use opendal_core::OperatorRegistry;
use opendal_core::Result;
use opendal_service_sled::SLED_SCHEME;
use opendal_service_sled::SledConfig;
use opendal_service_sled::register_sled_service;

fn config_from_env() -> Vec<(String, String)> {
    let datadir = env::var("OPENDAL_SLED_DATADIR")
        .expect("OPENDAL_SLED_DATADIR must be set; run scripts/test-sled.sh");
    let mut config = vec![("datadir".to_string(), datadir)];

    if let Ok(root) = env::var("OPENDAL_SLED_ROOT") {
        config.push(("root".to_string(), root));
    }
    if let Ok(tree) = env::var("OPENDAL_SLED_TREE") {
        config.push(("tree".to_string(), tree));
    }

    config
}

fn normalized_root(root: Option<&str>) -> String {
    let trimmed = root.unwrap_or_default().trim_matches('/');
    if trimmed.is_empty() {
        "/".to_string()
    } else {
        format!("/{trimmed}/")
    }
}

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock must be after the Unix epoch")
        .as_nanos();
    format!("{}-{nanos}", std::process::id())
}

struct IsolatedDatabase {
    path: PathBuf,
}

impl IsolatedDatabase {
    fn under(base: &str) -> Self {
        let base = PathBuf::from(base);
        let base = if base.is_absolute() {
            base
        } else {
            env::current_dir()
                .expect("get current directory")
                .join(base)
        };
        assert!(
            base.is_dir(),
            "OPENDAL_SLED_DATADIR must be an existing directory: {}",
            base.display()
        );

        let path = base.join(format!("opendal-sled-env-{}", unique_suffix()));
        fs::create_dir(&path).expect("create isolated sled database directory");
        Self { path }
    }

    fn path_str(&self) -> &str {
        self.path
            .to_str()
            .expect("isolated database path must be valid UTF-8")
    }
}

impl Drop for IsolatedDatabase {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[tokio::test]
#[ignore = "requires OPENDAL_SLED_DATADIR, optional OPENDAL_SLED_ROOT and OPENDAL_SLED_TREE; run scripts/test-sled.sh"]
async fn env_configured_setup_roundtrip_and_tree_isolation() -> Result<()> {
    register_sled_service(OperatorRegistry::get());

    let env_pairs = config_from_env();
    let configured = SledConfig::from_iter(env_pairs.clone())?;
    let configured_datadir =
        env::var("OPENDAL_SLED_DATADIR").expect("OPENDAL_SLED_DATADIR must be set");
    let root = env::var("OPENDAL_SLED_ROOT").ok();
    let tree = env::var("OPENDAL_SLED_TREE").ok();
    assert_eq!(
        configured.datadir.as_deref(),
        Some(configured_datadir.as_str())
    );
    assert_eq!(configured.root, root);
    assert_eq!(configured.tree, tree);

    let isolated = IsolatedDatabase::under(&configured_datadir);
    let datadir = isolated.path_str().to_string();
    let config_pairs: Vec<(String, String)> = env_pairs
        .into_iter()
        .map(|(key, value)| {
            if key == "datadir" {
                (key, datadir.clone())
            } else {
                (key, value)
            }
        })
        .collect();

    let config = SledConfig::from_iter(config_pairs.clone())?;
    assert_eq!(config.datadir.as_deref(), Some(datadir.as_str()));
    assert_eq!(config.root, root);
    assert_eq!(config.tree, tree);

    let op = Operator::via_iter(SLED_SCHEME, config_pairs.clone())?;
    assert_eq!(op.info().scheme(), SLED_SCHEME);
    assert_eq!(op.info().root(), normalized_root(root.as_deref()));
    assert!(Path::new(&datadir).is_dir());

    let namespace = format!("opendal-sled-env-{}", unique_suffix());
    let prefix = format!("{namespace}/");
    let object = format!("{namespace}/object.bin");
    let content = format!("sled configured through the environment: {namespace}").into_bytes();

    op.write(&object, content.clone()).await?;
    let meta = op.stat(&object).await?;
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), content.len() as u64);
    assert_eq!(op.read(&object).await?.to_vec(), content);

    let entries = op.list_with(&prefix).await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path(), object.as_str());

    drop(op);
    let reopened = Operator::via_iter(SLED_SCHEME, config_pairs.clone())?;
    assert_eq!(reopened.read(&object).await?.to_vec(), content);
    drop(reopened);

    let mut other_pairs = config_pairs.clone();
    other_pairs.retain(|(key, _)| key != "tree");
    if tree.is_none() {
        other_pairs.push(("tree".to_string(), "sled-tree".to_string()));
    }
    let other = Operator::via_iter(SLED_SCHEME, other_pairs)?;
    assert_eq!(
        other.stat(&object).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert!(other.list_with(&prefix).await?.is_empty());
    drop(other);

    let cleanup = Operator::via_iter(SLED_SCHEME, config_pairs)?;
    cleanup.delete(&object).await?;
    assert_eq!(
        cleanup.stat(&object).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert!(cleanup.list_with(&prefix).await?.is_empty());
    drop(cleanup);

    let isolated_path = isolated.path.clone();
    drop(isolated);
    assert!(!isolated_path.exists(), "isolated database was not removed");

    Ok(())
}
