// The README's runtime-URL snippet must not touch `window` during server-side rendering.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { useRoute } from 'ziggy-js';
import { Ziggy } from '../fixtures/ziggy.js';

const bind = () =>
    useRoute(
        typeof window === 'undefined'
            ? Ziggy
            : {
                  ...Ziggy,
                  url: window.location.origin,
                  port: window.location.port ? Number(window.location.port) : null,
              },
    );

test('without a window, the generated URL is used', () => {
    assert.equal(typeof window, 'undefined');
    assert.equal(bind()('posts.index'), 'http://ziggy.test/posts');
});

test('in a browser, the URL comes from the window', () => {
    globalThis.window = { location: { origin: 'https://example.com', port: '' } };
    try {
        assert.equal(bind()('posts.index'), 'https://example.com/posts');
    } finally {
        delete globalThis.window;
    }
});
