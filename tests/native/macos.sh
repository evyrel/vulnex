#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ $(uname -s) == Darwin && -f dist/index.html ]]
root=$PWD
scratch=$(mktemp -d)
export VNX_SHOTS="$scratch/shots"
mkdir -p "$VNX_SHOTS" "$scratch/src-tauri"
echo "Native snapshots in $VNX_SHOTS"
cp -R Cargo.toml Cargo.lock crates dist "$scratch/"
cp -R src-tauri/{icons,src,Cargo.toml,build.rs,tauri.conf.json} "$scratch/src-tauri/"
mkdir -p "$scratch/tests"
cp -R tests/fixtures "$scratch/tests/"
export VNX_FIXTURE="$scratch/tests/fixtures/workspace"
clang -fobjc-arc -fmodules -c tests/native/smoke.m -o "$scratch/smoke.o"
cd "$scratch"
python3 - <<'PY'
from pathlib import Path
import json,uuid
styles=list(Path("dist/assets").glob("*.css"))
assert styles
for css in styles:
    with css.open("a") as f:
        f.write("\n[data-private]{background:#76717f!important;color:transparent!important;text-shadow:none!important;border-radius:3px;appearance:none!important}\n")
manifest=Path("src-tauri/Cargo.toml")
manifest.write_text(manifest.read_text().replace("[package]","[package]\nautobins=false")+'\n[[bin]]\nname="vulnex-smoke"\npath="src/main.rs"\n')
config=Path('src-tauri/tauri.conf.json')
obj=json.loads(config.read_text())
obj['identifier']='engineering.evyrel.vulnex.smoke'+uuid.uuid4().hex
obj['app']['windows'][0]['incognito']=True
config.write_text(json.dumps(obj))
main=Path('src-tauri/src/main.rs')
src=main.read_text()
assert src.count('.blocking_pick_folder()') == 1 and src.count('let s = Snapshot::load') == 1
src=src.replace('.blocking_pick_folder()', '.set_directory(env!("VNX_FIXTURE")).blocking_pick_folder()')
src=src.replace('let s = Snapshot::load','if path.canonicalize().ok()!=std::path::Path::new(env!("VNX_FIXTURE")).canonicalize().ok(){return Err("folder")} let s = Snapshot::load')
main.write_text(src)
main=Path("src-tauri/src/history.rs")
src=main.read_text()
assert src.count("app_local_data_dir()")==1
src=src.replace('app.path().app_local_data_dir().map_err(|_| "storage")?', 'std::path::PathBuf::from(env!("VNX_SHOTS")).join("db")')
assert "app_local_data_dir()" not in src
src=src.replace("use tauri::{AppHandle, Manager};","use tauri::AppHandle;")
src=src.replace("fn db(app:", "fn db(_app:")
main.write_text(src)
PY
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
cargo rustc --locked --offline -p vulnex --bin vulnex-smoke -- -C "link-arg=$scratch/smoke.o"
cp "$CARGO_TARGET_DIR/debug/vulnex-smoke" "$scratch/smoke"
"$scratch/smoke"
