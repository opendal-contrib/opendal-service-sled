#!/usr/bin/env bash
#
# Copyright 2026 opendal-contrib authors
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -n "${TMPDIR:-}" && "${TMPDIR}" != /* ]]; then
  TMPDIR="$(cd "$TMPDIR" && pwd)"
  export TMPDIR
fi
tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/opendal-sled-test.XXXXXX")"
tmp_dir="$(cd "$tmp_dir" && pwd)"
trap 'rm -rf "$tmp_dir"' EXIT

cd "$repo_root"

run_setup() {
  local name="$1"
  local tree="${2-}"
  local datadir="$tmp_dir/$name"
  mkdir -p "$datadir"

  local env_args=(
    -u OPENDAL_SLED_TREE
    "OPENDAL_SLED_DATADIR=$datadir"
    "OPENDAL_SLED_ROOT=/"
  )
  if [[ -n "$tree" ]]; then
    env_args+=("OPENDAL_SLED_TREE=$tree")
  fi

  env "${env_args[@]}" cargo test --test env_setup -- --ignored
}

run_setup default
run_setup named-tree sled-tree
