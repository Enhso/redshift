#!/usr/bin/env bash
# Build the wasm release into dist/ and zip it for itch.io.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --profile wasm-release --target wasm32-unknown-unknown
rm -r dist redshift-web.zip 2>/dev/null || true
wasm-bindgen --target web --no-typescript --out-dir dist --out-name redshift \
  target/wasm32-unknown-unknown/wasm-release/redshift.wasm
if command -v wasm-opt >/dev/null; then
  wasm-opt -Oz -o dist/redshift_bg.wasm.opt dist/redshift_bg.wasm
  mv dist/redshift_bg.wasm.opt dist/redshift_bg.wasm
fi
cp web/index.html dist/index.html
(cd dist && zip -qr ../redshift-web.zip .)
ls -l dist/redshift_bg.wasm redshift-web.zip
