// `tsc` must reject a route name that isn't in the generated declarations.
import { spawnSync } from 'node:child_process';

const result = spawnSync(
    'npx',
    ['tsc', '--noEmit', '-p', 'tsconfig.misspelled.json'],
    { encoding: 'utf8' },
);

if (result.status === 0) {
    console.error('tsc accepted a misspelled route name');
    process.exit(1);
}
if (!result.stdout.includes('posts.shwo')) {
    console.error(`tsc failed for another reason:\n${result.stdout}${result.stderr}`);
    process.exit(1);
}

console.log('tsc rejects a misspelled route name');
