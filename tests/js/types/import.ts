import { route, useRoute } from 'ziggy-js';
import { Ziggy } from '../../fixtures/ziggy';

// TypeScript reads the import against ziggy.d.ts, next to ziggy.js.
route('posts.index', undefined, undefined, Ziggy);
route('posts.show', { post: 'hello-world' }, true, Ziggy);

// The README's bound `route()`, with and without the runtime URL.
const bound = useRoute(Ziggy);
bound('posts.show', { post: 'hello-world' });

const fromBrowser = useRoute({
    ...Ziggy,
    url: 'https://example.com',
    port: null,
});
fromBrowser('users.show', { account: 'acme', user: 42 });
