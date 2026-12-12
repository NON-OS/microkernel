// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The runner of the Node.js core tests node-parallel.txt lists, for a node
// that cannot start another node (NONOS has no fork):
//   node run-parallel.js LIST ROOT [TMP [FIRST [COUNT]]]
// ROOT is the top of the Node.js source tree, which holds test/; TMP, when
// given, is where the tests write (NODE_TEST_DIR of test/common/tmpdir.js).
// FIRST and COUNT pick a part of the list. Each test runs alone, one after
// the other, in a Worker of its own with the flags its line names, and is
// judged as tools/test.py judges a process: SKIP when it prints the TAP
// skip line, PASS when it ends with code 0 and threw nothing, TIMEOUT past
// NODE_PARALLEL_TIMEOUT ms (default 120000), else FAIL. One line per test
// and a summary line, each starting `node-parallel:`, go to stdout.
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { Worker } = require('node:worker_threads');

const [list, root, tmp, first = '0', count] = process.argv.slice(2);
if (!list || !root) {
  console.error('usage: node run-parallel.js LIST ROOT [TMP [FIRST [COUNT]]]');
  process.exit(2);
}
if (tmp) process.env.NODE_TEST_DIR = tmp;
const limit = Number(process.env.NODE_PARALLEL_TIMEOUT || 120000);
const all = fs.readFileSync(list, 'utf8').split('\n')
  .filter((line) => line && !line.startsWith('#'))
  .map((line) => line.split(' '));
const start = Number(first);
const tests = all.slice(start, count === undefined ? all.length : start + Number(count));
const SKIP = /^1\.\.0 # Skipped/m;

function verdict(timedOut, code, error, output) {
  if (timedOut) return 'TIMEOUT';
  if (SKIP.test(output)) return 'SKIP';
  return code === 0 && error === null ? 'PASS' : 'FAIL';
}

function run([file, ...execArgv]) {
  return new Promise((resolve) => {
    const chunks = [];
    let error = null;
    let timedOut = false;
    let worker;
    try {
      worker = new Worker(pathToFileURL(path.join(root, file)),
                          { execArgv, argv: [], stdout: true, stderr: true });
    } catch (e) {
      resolve({ result: 'FAIL', output: String(e && e.stack) });
      return;
    }
    worker.stdout.on('data', (d) => chunks.push(d));
    worker.stderr.on('data', (d) => chunks.push(d));
    worker.on('error', (e) => { error = e; chunks.push(Buffer.from(String(e && e.stack))); });
    const timer = setTimeout(() => { timedOut = true; worker.terminate(); }, limit);
    worker.on('exit', (code) => {
      clearTimeout(timer);
      // The streams of a Worker end after its exit event.
      setImmediate(() => {
        const output = Buffer.concat(chunks).toString();
        resolve({ result: verdict(timedOut, code, error, output), output });
      });
    });
  });
}

async function main() {
  const counts = { PASS: 0, FAIL: 0, SKIP: 0, TIMEOUT: 0 };
  for (const test of tests) {
    const { result, output } = await run(test);
    counts[result]++;
    console.log(`node-parallel: ${result} ${test[0]}`);
    if (result === 'FAIL' || result === 'TIMEOUT') {
      const lines = output.split('\n').filter(Boolean).slice(0, 6);
      for (const line of lines) console.log(`node-parallel:   ${line}`);
    }
  }
  console.log(`node-parallel: summary ${tests.length} run, ${counts.PASS} pass, ${counts.FAIL} fail,` +
              ` ${counts.SKIP} skip, ${counts.TIMEOUT} timeout`);
}

main();
