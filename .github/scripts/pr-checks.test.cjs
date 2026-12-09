const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const {
  checkTitle,
  checkBody,
  run,
} = require('./pr-checks.cjs');

const TEMPLATE = fs.readFileSync(
  path.join(__dirname, '..', 'pull_request_template.md'),
  'utf8',
);

test('checkTitle', () => {
  const cases = [
    ['[Feat] Per-site PHP settings', true],
    ['[Chore] something', false],
    ['[feat] lower case', false],
    ['[Feat]no space', false],
    ['[Feat] ', false],
    ['', false],
  ];
  for (const [title, valid] of cases) {
    assert.equal(checkTitle(title).length === 0, valid, `title: ${JSON.stringify(title)}`);
  }
});

test('checkBody accepts the real template and lenient variants', () => {
  const cases = [
    ['real template', TEMPLATE],
    ['CRLF line endings', TEMPLATE.replace(/\n/g, '\r\n')],
    [
      'case, spacing, punctuation and level',
      '### what  does this PR do\n\n#  TYPE OF CHANGE:\n\n## checklist\n',
    ],
    [
      'unenforced headings removed',
      TEMPLATE.replace('## Related issues', '').replace('## Platforms tested', ''),
    ],
    ['extra CodeRabbit section', `${TEMPLATE}\n## Summary by CodeRabbit\n\n- stuff\n`],
    ['maintainers section deleted', TEMPLATE.split('## Maintainers')[0]],
  ];
  for (const [name, body] of cases) {
    assert.deepEqual(checkBody(body), [], name);
  }
});

test('checkBody rejects bodies that do not use the template', () => {
  const cases = [
    ['null', null, /empty/],
    ['empty', '', /empty/],
    ['whitespace', '  \n\t\n', /empty/],
    ['comment only', '<!-- nothing here -->\n', /empty/],
    [
      'PR #333 style',
      '## What changes\n\ntext\n\n## Tests\n\nmore\n\n## Docs\n',
      /`What does this PR do\?`, `Type of change`, `Checklist`/,
    ],
    ['checklist removed', TEMPLATE.replace('## Checklist', ''), /Missing section headings: `Checklist`\.$/],
    [
      'heading only inside a comment',
      TEMPLATE.replace('## Checklist', '<!--\n## Checklist\n-->'),
      /`Checklist`/,
    ],
  ];
  for (const [name, body, pattern] of cases) {
    const problems = checkBody(body);
    assert.equal(problems.length, 1, name);
    assert.match(problems[0], pattern, name);
  }
});

function fake({ title, body }) {
  const calls = { failed: [], info: [] };
  const github = {
    rest: {
      pulls: {
        get: async () => ({ data: { title, body, base: { ref: 'main' } } }),
      },
    },
  };
  const context = { repo: { owner: 'o', repo: 'r' }, payload: { pull_request: { number: 7 } } };
  const core = {
    setFailed: (m) => calls.failed.push(m),
    info: (m) => calls.info.push(m),
  };
  return { args: { github, context, core }, calls };
}

test('run', async (t) => {
  await t.test('a non-compliant PR fails with every problem and the template link', async () => {
    const { args, calls } = fake({ title: 'thing', body: '' });
    await run(args);
    assert.equal(calls.failed.length, 1);
    assert.match(calls.failed[0], /title must start/);
    assert.match(calls.failed[0], /description is empty/);
    assert.ok(
      calls.failed[0].includes('https://github.com/o/r/blob/main/.github/pull_request_template.md'),
    );
    assert.equal(calls.info.length, 0);
  });

  await t.test('a compliant PR passes', async () => {
    const { args, calls } = fake({ title: '[Feat] thing', body: TEMPLATE });
    await run(args);
    assert.equal(calls.failed.length, 0);
    assert.equal(calls.info.length, 1);
  });
});
