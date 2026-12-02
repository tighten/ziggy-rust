// Runs the real `ziggy-js` from npm against the generated fixture. Regenerate the fixture with
// `UPDATE_FIXTURES=1 cargo test --test fixtures`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { route } from 'ziggy-js';
import { Ziggy } from '../fixtures/ziggy.js';

const at = (location) => ({ ...Ziggy, location });

test('a plain route', () => {
    assert.equal(route('posts.index', undefined, undefined, Ziggy), 'http://ziggy.test/posts');
    assert.equal(route('posts.index', undefined, false, Ziggy), '/posts');
});

test('the root route', () => {
    assert.equal(route('welcome.show', undefined, undefined, Ziggy), 'http://ziggy.test');
    assert.equal(route('welcome.show', undefined, false, Ziggy), '/');
});

test('required parameters', () => {
    assert.equal(route('posts.update', { post: 7 }, undefined, Ziggy), 'http://ziggy.test/posts/7');
    assert.equal(route('posts.update', 7, undefined, Ziggy), 'http://ziggy.test/posts/7');
    assert.equal(
        route('posts.comments.show', [3, 9], undefined, Ziggy),
        'http://ziggy.test/posts/3/comments/9',
    );
    assert.throws(() => route('posts.update', {}, undefined, Ziggy), /'post' parameter is required/);
});

test('optional parameters', () => {
    assert.equal(route('archive.show', undefined, undefined, Ziggy), 'http://ziggy.test/archive');
    assert.equal(route('archive.show', { year: 2026 }, undefined, Ziggy), 'http://ziggy.test/archive/2026');
    assert.equal(
        route('archive.show', { year: 2026, month: 12 }, undefined, Ziggy),
        'http://ziggy.test/archive/2026/12',
    );
});

test('extra parameters become the query string', () => {
    assert.equal(
        route('posts.index', { page: 2, sort: 'new' }, undefined, Ziggy),
        'http://ziggy.test/posts?page=2&sort=new',
    );
});

test('a {post:slug} binding reads the slug from an object', () => {
    assert.equal(
        route('posts.show', { id: 1, slug: 'hello-world' }, undefined, Ziggy),
        'http://ziggy.test/blog/hello-world',
    );
    assert.equal(route('posts.show', 'hello-world', undefined, Ziggy), 'http://ziggy.test/blog/hello-world');
});

test('a default binding reads the id from an object', () => {
    assert.equal(route('posts.update', { id: 42, title: 'Hi' }, undefined, Ziggy), 'http://ziggy.test/posts/42');
});

test('a wildcard keeps its slashes', () => {
    assert.equal(
        route('files.show', { path: 'docs/2026/report.pdf' }, undefined, Ziggy),
        'http://ziggy.test/files/docs/2026/report.pdf',
    );
});

test('a domain route fills its domain parameters first', () => {
    assert.equal(route('users.show', ['acme', 42], undefined, Ziggy), 'http://acme.example.com/users/42');
    assert.equal(
        route('users.show', { account: 'acme', user: 42 }, undefined, Ziggy),
        'http://acme.example.com/users/42',
    );
});

test('an API and an admin prefix are part of the URI', () => {
    assert.equal(route('api.users.index', undefined, false, Ziggy), '/api/users');
    assert.equal(route('admin.users.index', undefined, false, Ziggy), '/admin/users');
});

test('a named Inertia route', () => {
    assert.equal(route('pricing', undefined, false, Ziggy), '/pricing');
});

test('route().current() matches the current URL', () => {
    assert.equal(route(undefined, undefined, undefined, at('http://ziggy.test/blog/hello')).current(), 'posts.show');
    assert.equal(route(undefined, undefined, undefined, at('http://ziggy.test/posts')).current('posts.*'), true);
    assert.equal(
        route(undefined, undefined, undefined, at('http://ziggy.test/blog/hello')).current('posts.show', {
            post: 'hello',
        }),
        true,
    );
    assert.equal(
        route(undefined, undefined, undefined, at('http://ziggy.test/files/a/b/c.txt')).current(),
        'files.show',
    );
    assert.equal(route(undefined, undefined, undefined, at('http://ziggy.test/archive/2026')).current(), 'archive.show');
    assert.equal(route(undefined, undefined, undefined, at('http://ziggy.test')).current(), 'welcome.show');
});

test('route().has() knows only the generated names', () => {
    assert.equal(route(undefined, undefined, undefined, Ziggy).has('posts.show'), true);
    assert.equal(route(undefined, undefined, undefined, Ziggy).has('about'), false);
});
