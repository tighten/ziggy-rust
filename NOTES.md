# Notes: "Verify first" findings

Checked on 2 December 2026 against `laravel-rust` 0.1.4 (and its `laravel-rust-http`, `-core`,
`-console` crates of the same version) from the Cargo registry, a scratch app made with
`laravel new --rust` (Laravel CLI 0.3.0), and `ziggy-js` 2.7.0. Where the source disagreed with
the spec, the source won; those differences are marked **Differs from spec**.

## 1. Route enumeration API

There is a public Rust API, so `route:list --json` isn't needed as a fallback.

- `Application::routes(&self) -> &RouteTable` (`laravel::foundation::Application`).
- `RouteTable::iter()` yields `&RouteInfo` in registration order, then fallbacks.
- `RouteInfo` (`laravel::routing::RouteInfo`, `#[non_exhaustive]`, public fields):
  `methods: Vec<String>`, `uri: String`, `domain: Option<String>`, `handler: String`,
  `middleware: Vec<String>`.
- The built-in `route:list` command (`laravel-rust/src/foundation/commands.rs`) does exactly this:
  a command struct whose `handle` takes `app: &Application`.
- Console commands may take `&Application`; HTTP handlers get only `CurrentRoute` for the matched
  route. The `laravel-docs` crate named in the spec wasn't available locally, so this follows
  `route:list` instead.

## 2. `route:list --json` shape

A JSON array of `RouteInfo`, one line:

```json
[{"methods":["GET","HEAD"],"uri":"/","domain":null,"handler":"app::http::handlers::welcome::show","middleware":["laravel::cookie::EncryptCookies", "..."]},
 {"methods":["GET","HEAD"],"uri":"/api/version","domain":null,"handler":"app::routes::api::routes::{{closure}}","middleware":[]},
 {"methods":["POST"],"uri":"/broadcasting/auth","domain":null,"handler":"laravel::broadcast::channels::Channels","middleware":["..."]},
 {"methods":["GET","POST","HEAD"],"uri":"/_workflow/resume","domain":null,"handler":"laravel::workflow::url::accept","middleware":[]},
 {"methods":["ANY"],"uri":"/{fallback}","domain":null,"handler":"app::routes::web::routes::{{closure}}","middleware":["..."]}]
```

- `methods`: a `GET` route gets `HEAD` appended (at the end, e.g. `["GET","POST","HEAD"]`). A
  route that answers every method (`any`, redirects, fallbacks) is `["ANY"]`.
- `uri`: the final URI, prefixes and the `/api` prefix included, with a leading slash.
- `handler`: the handler's `std::any::type_name`. Closures end in `::{{closure}}`. Routes without
  a handler describe their target: `view about`, `inertia Pricing`,
  `redirect 302 Found → /there`. **A fallback shows its handler's name**, so fallbacks are
  recognized by a URI ending in `{fallback}` with `["ANY"]` methods.
- Framework routes appear too (`/broadcasting/auth`, `/_workflow/resume`); they fall outside the
  handler prefix and are skipped.

## 3. Package registration

**Differs from spec:** there's no `DocsExt`-style extension hook in the framework. Packages
implement `laravel::foundation::ServiceProvider` (`config`, `register`, `boot`, all optional) and
the app adds them with `Application::configure().with_providers(|p| { p.add(Provider); })`.
Commands are registered in `register` with `app.commands().add::<Command>()`.

`ZiggyExt` is still possible as a plain extension trait on `ApplicationBuilder`:
`with_ziggy()` calls `with_providers`, and `with_ziggy_config(|z| ..)` calls `with_config` (which
runs after every provider's `config`, so app settings win). `ZiggyConfig` is a config section set
with `config.set(..)` and changed with `config.section_mut::<ZiggyConfig>()`. Registering
`ZiggyServiceProvider` by hand works too.

Packages should depend on `laravel-rust` with `default-features = false`.

## 4. Model binding keys

- An explicit key is in the URI (`{post:slug}`) and becomes `bindings: { post: 'slug' }`.
- The default key isn't discoverable: `RouteInfo` doesn't expose handler argument types, and
  `HandlerId` keeps only a `TypeId` and name. So `bindings` is emitted only for explicit keys;
  passing a model object to `route()` then needs an `id` property, which is `ziggy-js`'s default.

## 5. Base URL

`app.config().app.url` (`laravel::config::app::App::url`), read from `APP_URL` with the trailing
slash removed, default `http://localhost`. The base path for output files is
`app.config().app.base_path` (`APP_BASE_PATH`, default `.`).

## 6. Inertia shared props

Shared props come from the app's own `HandleInertiaRequests::share`, or from
`laravel::inertia::share(key, value)` called while handling a request. A package could add a web
middleware that calls `inertia::share`, but nothing on the request path exposes the `RouteTable`
(it is reachable from `&Application` in commands only). The generated file is therefore the only
delivery path in v0.1; milestone 4 needs either a framework API or caching the config at boot.

## 7. URI edge cases

From `laravel-rust-http/src/routing/pattern.rs` and `domain.rs`:

| Syntax | Notes |
| --- | --- |
| `{name}` | A parameter. Text may come before it in a segment (`post-{id}`), not after. |
| `{name?}` | Optional; only whole trailing segments. Same syntax as Ziggy, passed through. |
| `{*name}` | Wildcard spanning slashes; can't be optional or take a key. Becomes `{name}` with `wheres: { name: '.*' }`. `ziggy-js` uses `encodeURI`, which keeps slashes either way. |
| `{name:field}` | Model binding key. Becomes `{name}` with `bindings`. |
| `{{` / `}}` | Literal braces. `ziggy-js` can't express them; such routes are skipped with a warning. |
| `domain("{account}.example.com")` | Each parameter is one whole host label. Reported in `RouteInfo::domain`; domain parameters come first in `parameters`, matching the framework's `Params` order. |
| `prefix("/admin")`, `/api` | Already applied in `RouteInfo::uri`. |
| `route.inertia(..)`, `route.view(..)`, redirects | No handler; `handler` is a description such as `inertia Pricing`. Skipped unless named in config. |
| `resource!(photos)` | Ordinary routes; `update` reports `["PUT","PATCH"]`. |

## Output contract (checked against `tighten/ziggy` source)

Confirmed from `src/Ziggy.php`, `src/Output/File.php`, `src/Output/Types.php`:

- `ziggy.js` is `const Ziggy = <json_encode output>;` followed by the `window.Ziggy` merge and
  `export { Ziggy };`. The JSON is compact and uses PHP's default escaping (`\/`, `\uXXXX` for
  non-ASCII), which this crate reproduces.
- Route entry key order: `uri`, `methods`, `wheres`, `domain`, `parameters`, `bindings`; empty
  keys are omitted.
- `port` is the URL's port as an integer, or `null`. `defaults` is `{}`.
- `ziggy.d.ts` starts with `/* This file is generated by Ziggy. */` and embeds the route list
  pretty-printed with PHP's 4-space `JSON_PRETTY_PRINT`.

Differences from PHP Ziggy, all deliberate:

- Routes are sorted by name (spec); PHP keeps registration order.
- `ziggy.d.ts` ends with `export declare const Ziggy: {..}` instead of `export {};`. TypeScript
  reads `import { Ziggy } from './ziggy'` against the `.d.ts` next to `ziggy.js`, so without it
  the import fails. `ziggy-js` doesn't export its `Config` type, so the declaration repeats its
  shape; the CI job against the newest `ziggy-js` catches drift.
- With no routes, `routes` is `{}` (PHP writes `[]`, which makes `interface RouteList []` invalid).
- `--group` with an unknown group, or `only` and `except` both set, is an error; PHP silently
  falls back to all routes.
- `ziggy-js` flags unknown route names as TypeScript errors only when the app opts into
  `TypeConfig { strictRouteNames: true }`; that's unchanged from PHP Ziggy.

## Prior art

The community `laravel-rust-ziggy` crate wasn't in the local registry and wasn't consulted. No
code was copied from anywhere.
