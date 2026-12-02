import { route } from 'ziggy-js';

route('posts.index');
route('posts.show', { post: 'hello-world' });
route('posts.show', { post: { slug: 'hello-world' } });
route('users.show', { account: 'acme', user: 42 });
route('archive.show');
route('archive.show', { year: 2026 });
route('files.show', { path: 'a/b/c.txt' });
route().current('posts.*');
