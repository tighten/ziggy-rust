# Changelog

## 0.4.0 - 2026-12-28

- Requires Laravel Rust 0.7. Applications still on Laravel Rust 0.4 should stay on 0.3.x of this
  crate.

## 0.3.0 - 2026-12-21

- Requires Laravel Rust 0.4. Applications still on Laravel Rust 0.2 should stay on 0.2.x of this
  crate.

## 0.2.0 - 2026-12-07

- Requires Laravel Rust 0.2. Applications still on Laravel Rust 0.1 should stay on 0.1.x of this
  crate.

## 0.1.2 - 2026-12-02

- `ziggy.d.ts` types the `Ziggy` export with `ziggy-js`'s own `Config` type instead of a copy of
  its shape.
- README: with Inertia, take the URL from a shared `appUrl` prop, which is right in the browser and
  during server-side rendering. The browser-only snippet no longer reads `window` on the server.
- README: documents the differences from PHP Ziggy, which were previously only in `NOTES.md`.

## 0.1.1 - 2026-12-02

- `ziggy.d.ts` now declares the `Ziggy` export of `ziggy.js`, so `import { Ziggy } from './ziggy'`
  type-checks when the declarations sit next to the JavaScript file.
- README: a typed way to bind `route()` to the config, and how to keep `APP_URL` from the machine
  that generated the file out of production links.
- `NOTES.md` is no longer published in the crate.

## 0.1.0 - 2026-12-02

- Initial release: `ziggy:generate` writes `ziggy.js` (and `ziggy.d.ts` with `--types`) from a
  Laravel Rust application's routes, for use with the `ziggy-js` npm package.
- Route names derived from handler paths, with explicit overrides and collision errors.
- `only`, `except`, and group filters.
