# Changelog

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
