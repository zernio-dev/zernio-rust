#!/usr/bin/env bash
set -euo pipefail

spec="${1:?usage: scripts/generate-v2.sh <openapi-v2.sdk.json>}"
jar="${OPENAPI_GENERATOR_JAR:?set OPENAPI_GENERATOR_JAR to the openapi-generator-cli 7.23.0 jar}"
java_bin="${JAVA:-java}"
root="$(cd "$(dirname "$0")/.." && pwd)"
target="$root/src/v2"
work="$(mktemp -d -t rust-v2-gen.XXXXXX)"
trap 'rm -rf "$work"' EXIT

"$java_bin" ${JAVA_OPTS:--Xmx2500m} -jar "$jar" generate \
  -i "$spec" \
  -g rust \
  -o "$work/out" \
  --skip-validate-spec \
  --global-property apiTests=false,modelTests=false,apiDocs=false,modelDocs=false \
  --additional-properties=packageName=zernio,library=reqwest,supportMiddleware=true,useSingleRequestParameter=true,useChrono=false \
  --git-user-id=zernio-dev \
  --git-repo-id=zernio-rust > "$work/generator.log" 2>&1 || { cat "$work/generator.log"; exit 1; }

mkdir -p "$target"
rm -rf "$target/apis" "$target/models" "$target/operations_gen.rs"
cp -r "$work/out/src/apis" "$work/out/src/models" "$target/"
find "$target/apis" "$target/models" -name '*.rs' -exec sed -i -e 's/crate::/crate::v2::/g' {} +
find "$target/apis" -name '*.rs' -exec sed -i -E \
  -e '/^#\[derive\(Clone, Debug\)\]$/{N;s/^#\[derive\(Clone, Debug\)\]\npub struct ([A-Za-z0-9]+Params) \{$/#[derive(Clone, Debug, Default)]\npub struct \1 {/}' {} +
jq -r -f "$root/scripts/v2-operations.jq" "$spec" > "$target/operations_gen.rs"
echo "Generated zernio::v2 from $spec"
