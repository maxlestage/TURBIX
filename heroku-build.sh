#!/usr/bin/env bash
# Construit le serveur et le paquet du navigateur (WebAssembly). Lancé sur Heroku par
# RustConfig une fois que le buildpack emk/rust a installé Rust ; marche aussi à la
# main depuis le dépôt : ./heroku-build.sh
# Le Procfile démarre target/release/turbix.
set -euo pipefail
cd "$(dirname "$0")"

# Les dépendances git (Paquets et ses paquets) : déjà copiées dans vendor/ par le
# workflow de déploiement (rien à télécharger depuis GitHub), sinon récupérées par git,
# avec le jeton facultatif REPOS_TOKEN (config var) si des dépôts sont privés.
if [ -z "${REPOS_TOKEN:-}" ] && [ -n "${ENV_DIR:-}" ] && [ -f "$ENV_DIR/REPOS_TOKEN" ]; then
  REPOS_TOKEN=$(<"$ENV_DIR/REPOS_TOKEN")
fi
if [ -n "${REPOS_TOKEN:-}" ]; then
  export REPOS_TOKEN CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=credential.https://github.com.helper \
    GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
fi
offline=()
if [ -d vendor ] && [ -f .cargo/config.toml ]; then
  echo "       dépendances fournies dans vendor/"
  offline=(--offline)
fi

# Sur Heroku, Cargo compile dans le cache du buildpack (CARGO_TARGET_DIR).
target="${CARGO_TARGET_DIR:-target}"

echo "-----> Construction du serveur"
cargo build --release --locked "${offline[@]}" --bin turbix
mkdir -p target/release
if [ "$target" != target ]; then
  cp "$target/release/turbix" target/release/
fi
echo "       target/release/turbix prêt"

echo "-----> Construction du paquet du navigateur (WebAssembly)"
rustup target add wasm32-unknown-unknown
cargo build --lib --locked "${offline[@]}" --target wasm32-unknown-unknown --profile wasm-release

# wasm-bindgen doit avoir la version de Cargo.lock : un binaire publié, ou compilé.
version=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
bin="$target/wasm-bindgen-$version"
if [ ! -x "$bin/wasm-bindgen" ]; then
  mkdir -p "$bin"
  curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${version}/wasm-bindgen-${version}-x86_64-unknown-linux-musl.tar.gz" \
    | tar -xz --strip-components=1 -C "$bin" \
    || cargo install wasm-bindgen-cli --version "$version" --locked --root "$bin" --bin wasm-bindgen
  [ -x "$bin/wasm-bindgen" ] || mv "$bin/bin/wasm-bindgen" "$bin/"
fi
"$bin/wasm-bindgen" --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir pkg "$target/wasm32-unknown-unknown/wasm-release/turbix.wasm"
echo "       paquet du navigateur prêt dans pkg/"

# Les sources copiées ne servent plus : elles ne partent pas dans le slug.
if [ ${#offline[@]} -gt 0 ]; then
  rm -rf vendor .cargo
fi
