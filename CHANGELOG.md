# Changelog

## 0.1.0 - Unreleased

- Initial release: `ziggy:generate` writes `ziggy.js` (and `ziggy.d.ts` with `--types`) from a
  Laravel Rust application's routes, for use with the `ziggy-js` npm package.
- Route names derived from handler paths, with explicit overrides and collision errors.
- `only`, `except`, and group filters.
