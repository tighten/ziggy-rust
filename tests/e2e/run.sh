#!/usr/bin/env bash
# End-to-end check: create a fresh Laravel Rust app, install this crate from the working tree,
# register routes covering every translation case, run `ziggy:generate --types`, and diff the
# output against tests/fixtures/e2e-ziggy.{js,d.ts}. Needs the `laravel` CLI.
set -euo pipefail

crate="$(cd "$(dirname "$0")/../.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cd "$work"
laravel new --rust app </dev/null >/dev/null
cd app

cargo add --path "$crate" >/dev/null
cp "$crate/tests/e2e/web.rs" src/routes/web.rs
cp "$crate/tests/e2e/ziggy_cases.rs" src/http/handlers/ziggy_cases.rs
echo 'pub mod ziggy_cases;' >> src/http/handlers/mod.rs
python3 - <<'PY'
p = 'src/app.rs'
s = open(p).read()
s = s.replace("use crate::routes;\n", "use crate::routes;\nuse ziggy::ZiggyExt;\n")
s = s.replace(
    "    Application::configure()\n",
    "    Application::configure()\n"
    "        .with_ziggy()\n"
    "        .with_ziggy_config(|ziggy| {\n"
    "            ziggy.name(\"inertia Pricing\", \"pricing\");\n"
    "        })\n",
    1,
)
open(p, 'w').write(s)
PY

APP_URL=http://localhost:8000 laravel ziggy:generate --types

diff -u "$crate/tests/fixtures/e2e-ziggy.js" resources/js/ziggy.js
diff -u "$crate/tests/fixtures/e2e-ziggy.d.ts" resources/js/ziggy.d.ts
echo "End-to-end output matches the fixtures."
