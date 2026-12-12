// run-parallel-test.sh: a test that skips itself with the TAP line.
'use strict';
console.log('1..0 # Skipped: not here');
process.exit(0);
