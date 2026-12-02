import { route, useRoute } from 'ziggy-js';
import { Ziggy } from '../../fixtures/ziggy';

// TypeScript reads the import against ziggy.d.ts, next to ziggy.js.
route('posts.index', undefined, undefined, Ziggy);
route('posts.show', { post: 'hello-world' }, true, Ziggy);

// The README's bound `route()`, with and without the runtime URL.
const bound = useRoute(Ziggy);
bound('posts.show', { post: 'hello-world' });

// The README's runtime URL, guarded for server-side rendering.
declare const window: { location: { origin: string; port: string } } | undefined;
const fromBrowser = useRoute(
    typeof window === 'undefined'
        ? Ziggy
        : {
              ...Ziggy,
              url: window.location.origin,
              port: window.location.port ? Number(window.location.port) : null,
          },
);
fromBrowser('users.show', { account: 'acme', user: 42 });
