# Ziggy for Laravel Rust

[![CI](https://github.com/tighten/ziggy-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/tighten/ziggy-rust/actions/workflows/ci.yml)

Use your [Laravel Rust](https://laravel.com/rust) routes in JavaScript with
[Ziggy](https://github.com/tighten/ziggy).

This crate reads your application's routes and generates the config object that the
[`ziggy-js`](https://www.npmjs.com/package/ziggy-js) npm package already understands, so your
frontend gets the same `route()` helper Laravel PHP developers know.

```ts
route('posts.show', { post: 1 }); // 'http://localhost/posts/1'
```

## Installation

```bash
cargo add tighten-ziggy
npm install ziggy-js
```

Register Ziggy in `src/app.rs`:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use ziggy::ZiggyExt;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_ziggy()
        // ...
}
```

Then generate your routes file:

```bash
laravel ziggy:generate            # writes resources/js/ziggy.js
laravel ziggy:generate --types    # also writes resources/js/ziggy.d.ts
```

Re-run the command whenever your routes change, for example from a Vite plugin or a `build.rs`
step of your own.

## Route names

Laravel Rust routes don't have names: you link to them by their handler, as in
`route!(users::show, 1)`. Ziggy needs names, so this crate derives each route's name from its
handler path. It strips the handler prefix (`app::http::handlers::` by default) and turns `::` into
`.`:

| Handler | Route name |
| --- | --- |
| `app::http::handlers::users::show` | `users.show` |
| `app::http::handlers::admin::users::index` | `admin.users.index` |
| `app::http::handlers::posts::comments::store` | `posts.comments.store` |

Some routes don't get a name automatically, and `ziggy:generate` lists each one it skips:

- Routes without a handler function: closures, `route.view(..)`, `route.inertia(..)`, and
  redirects.
- Routes whose handler lives outside the prefix, such as routes from packages.
- Fallback routes.
- A handler on several URIs names only its first route.

Give any of them a name in your config, using the handler exactly as `laravel route:list` prints it:

```rust
use ziggy::ZiggyExt;

Application::configure()
    .with_ziggy()
    .with_ziggy_config(|ziggy| {
        ziggy
            .name("inertia Pricing", "pricing")
            .name("app::http::handlers::welcome::show", "home")
            .name_uri("app::http::handlers::posts::index", "/articles", "articles.index");
    })
```

If two routes end up with the same name, `ziggy:generate` fails and names both handlers.

> Route names are part of your frontend's API. Renaming or moving a handler module renames its
> route.

## Usage

Pass the generated config to `route()`:

```ts
import { route } from 'ziggy-js';
import { Ziggy } from './ziggy';

route('posts.index', undefined, undefined, Ziggy);       // 'http://localhost/posts'
route('posts.show', { post: 1 }, undefined, Ziggy);      // 'http://localhost/posts/1'
route('posts.index', { page: 2 }, undefined, Ziggy);     // 'http://localhost/posts?page=2'
route('files.show', { path: 'a/b.txt' }, undefined, Ziggy); // 'http://localhost/files/a/b.txt'
```

To avoid passing `Ziggy` every time, make a `route()` bound to it in a module of your own, and
import `route` from there:

```ts
// resources/js/routes.ts
import { useRoute } from 'ziggy-js';
import { Ziggy } from './ziggy';

export const route = useRoute(Ziggy);
```

(Despite its name, `useRoute` isn't a React hook and works anywhere.)

### The application URL

`ziggy.js` contains the URL from `APP_URL` at the moment you ran `ziggy:generate`, so a file
generated on your machine builds absolute URLs like `http://localhost:8000/posts`. There are three
ways to get the right URL in production.

**With Inertia, share the running application's URL** (recommended). It's correct in every
environment, in the browser and during server-side rendering. Add it to your shared props:

```rust
// src/http/middleware/handle_inertia_requests.rs
async fn share(&self, request: &Request) -> laravel::Result<Props> {
    Ok(props! {
        // ...
        appUrl => laravel::config().app.url.clone(),
    })
}
```

Then use it in a hook of your own, in place of `useRoute`:

```ts
// resources/js/routes.ts
import { usePage } from '@inertiajs/react'; // or '@inertiajs/vue3'
import { useRoute } from 'ziggy-js';
import { Ziggy } from './ziggy';

export function useAppRoute() {
    const { appUrl } = usePage<{ appUrl: string }>().props;
    const port = new URL(appUrl).port;

    return useRoute({ ...Ziggy, url: appUrl, port: port ? Number(port) : null });
}
```

```tsx
const route = useAppRoute();

<a href={route('posts.show', post)}>{post.title}</a>
```

**Generate the file for the environment you deploy to**, for example in your build step:

```bash
laravel ziggy:generate --url=https://example.com
```

**Without Inertia, take the URL from the browser:**

```ts
// resources/js/routes.ts
import { useRoute } from 'ziggy-js';
import { Ziggy } from './ziggy';

// Keep the generated URL wherever there's no `window`, such as server-side rendering.
export const route = useRoute(
    typeof window === 'undefined'
        ? Ziggy
        : {
              ...Ziggy,
              url: window.location.origin,
              port: window.location.port ? Number(window.location.port) : null,
          },
);
```

Relative URLs never contain the host: `route('posts.index', undefined, false)` is `/posts`.

Everything else in the [`ziggy-js` documentation](https://github.com/tighten/ziggy#usage) works
the same: `route().current()`, `route().has()`, `route().params`, and so on.

### Route model binding

A parameter with a key, such as `/blog/{post:slug}`, is generated with its binding, so you may pass
the model itself:

```ts
route('posts.show', post); // 'http://localhost/blog/hello-world', from post.slug
```

Other model parameters fall back to the object's `id` property, which is the default route key.

### React

Ziggy includes a `useRoute()` hook:

```tsx
import { useRoute } from 'ziggy-js';
import { Ziggy } from './ziggy';

export default function PostLink({ post }) {
    const route = useRoute(Ziggy);

    return <a href={route('posts.show', post)}>{post.title}</a>;
}
```

### Vue

Ziggy includes a Vue plugin that makes `route()` available in your components:

```ts
import { createApp } from 'vue';
import { ZiggyVue } from 'ziggy-js';
import { Ziggy } from './ziggy';
import App from './App.vue';

createApp(App).use(ZiggyVue, Ziggy).mount('#app');
```

```vue
<a :href="route('posts.show', post)">{{ post.title }}</a>
```

With Inertia, install the plugin in `createInertiaApp`'s `setup`:

```ts
setup({ el, App, props, plugin }) {
    createApp({ render: () => h(App, props) })
        .use(plugin)
        .use(ZiggyVue, Ziggy)
        .mount(el);
},
```

### TypeScript

If you use TypeScript, generate with `--types`. `laravel ziggy:generate --types` writes `ziggy.d.ts`
next to `ziggy.js`. It types the `Ziggy` export, so `import { Ziggy } from './ziggy'` type-checks
without `allowJs`, and it gives `route()` autocompletion for your route names and parameters. To
make unknown route names a type error, opt in to strict route names:

```ts
declare module 'ziggy-js' {
    interface TypeConfig {
        strictRouteNames: true;
    }
}
```

## The `ziggy:generate` command

```bash
laravel ziggy:generate [path]
```

| Option | Description |
| --- | --- |
| `path` | Where to write the file. Default: `resources/js/ziggy.js`. A directory gets `ziggy.js`. |
| `--types` | Also write TypeScript declarations next to the file (`ziggy.d.ts`). |
| `--types-only` | Write only the TypeScript declarations. |
| `--url <url>` | Use this URL instead of `APP_URL`. |
| `--group <name>` | Include only the routes of a configured group. |
| `--json` | Print the config as JSON instead of writing files. |

## Filtering routes

Choose which routes the frontend sees with name patterns, where `*` matches anything. Set either
`only` or `except`, not both:

```rust
.with_ziggy_config(|ziggy| {
    ziggy.except(["admin.*", "debug.*"]);
})
```

```rust
.with_ziggy_config(|ziggy| {
    ziggy.only(["posts.*", "users.show", "!posts.destroy"]);
})
```

In `only`, a pattern starting with `!` excludes the routes it matches.

Groups are named sets of patterns. Generate one with `--group`:

```rust
.with_ziggy_config(|ziggy| {
    ziggy
        .group("admin", ["admin.*", "users.*"])
        .group("author", ["posts.*"]);
})
```

```bash
laravel ziggy:generate resources/js/ziggy-admin.js --group=admin
```

## Configuration

| Method | Default | Description |
| --- | --- | --- |
| `handler_prefix(..)` | `app::http::handlers::` | The prefix stripped from handler paths to derive names. |
| `only([..])` / `except([..])` | none | Name patterns to include or exclude. |
| `group(name, [..])` | none | A named set of patterns for `--group`. |
| `name(handler, name)` | none | An explicit name for a handler's route. |
| `name_uri(handler, uri, name)` | none | An explicit name for one of a handler's URIs. |
| `output_path(..)` | `resources/js/ziggy.js` | The default output path. |
| `types(bool)` | `false` | Always write TypeScript declarations. |

## Differences from PHP Ziggy

The generated `ziggy.js` and `ziggy.d.ts` match PHP Ziggy's, except:

- Routes are sorted by name; PHP Ziggy keeps registration order.
- `ziggy.d.ts` ends with `export declare const Ziggy: import('ziggy-js').Config;` instead of
  `export {};`, so `import { Ziggy } from './ziggy'` type-checks.
- With no routes, `routes` is `{}`. PHP Ziggy writes `[]`, which makes `interface RouteList []`
  invalid TypeScript.
- `--group` with an unknown group, or `only` and `except` both set, is an error. PHP Ziggy
  silently falls back to all routes.
- `bindings` is generated only for parameters with an explicit key, such as `{post:slug}`.

## Testing

```bash
cargo test                   # Rust unit and snapshot tests
cd tests/js && npm install && npm test  # ziggy-js and tsc against the generated fixture
tests/e2e/run.sh             # a fresh `laravel new` app, end to end
```

Regenerate the snapshot fixtures with `UPDATE_FIXTURES=1 cargo test --test fixtures`.

## License

MIT. See [LICENSE](LICENSE).
