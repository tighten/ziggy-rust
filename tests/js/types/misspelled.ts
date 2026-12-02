import { route } from 'ziggy-js';

// Unknown route names are only type errors with strict route names, as in PHP Ziggy.
declare module 'ziggy-js' {
    interface TypeConfig {
        strictRouteNames: true;
    }
}

route('posts.shwo');
