const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const {
  MARKER,
  BOT_LOGIN,
  checkTitle,
  checkBody,
  renderComment,
  run,
} = require('./pr-checks.cjs');

const TEMPLATE = fs.readFileSync(
  path.join(__dirname, '..', 'pull_request_template.md'),
  'utf8',
);

const URL = 'https://github.com/o/r/blob/main/.github/pull_request_template.md';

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

test('renderComment', () => {
  const failing = renderComment(['problem one', 'problem two'], URL);
  assert.ok(failing.startsWith(MARKER));
  assert.ok(failing.includes('- problem one'));
  assert.ok(failing.includes('- problem two'));
  assert.ok(failing.includes(URL));

  const resolved = renderComment([], URL);
  assert.ok(resolved.startsWith(MARKER));
  assert.match(resolved, /resolved/);
});

function fake({ title, body, comments = [] }) {
  const calls = { create: [], update: [], failed: [], info: [] };
  const github = {
    paginate: async (fn, params) => fn(params),
    rest: {
      pulls: {
        get: async () => ({ data: { title, body, base: { ref: 'main' } } }),
      },
      issues: {
        listComments: async () => comments,
        createComment: async (args) => calls.create.push(args),
        updateComment: async (args) => calls.update.push(args),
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

const GOOD = { title: '[Feat] thing', body: TEMPLATE };
const BAD = { title: 'thing', body: '' };

function sticky(body, login = BOT_LOGIN) {
  return { id: 99, user: { login }, body };
}

test('run state transitions', async (t) => {
  await t.test('first failure creates a comment and fails', async () => {
    const { args, calls } = fake(BAD);
    await run(args);
    assert.equal(calls.create.length, 1);
    assert.equal(calls.create[0].issue_number, 7);
    assert.ok(calls.create[0].body.startsWith(MARKER));
    assert.equal(calls.update.length, 0);
    assert.equal(calls.failed.length, 1);
  });

  await t.test('repeat failure with changed problems updates the comment', async () => {
    const { args, calls } = fake({ ...BAD, comments: [sticky(`${MARKER}\nold`)] });
    await run(args);
    assert.equal(calls.create.length, 0);
    assert.equal(calls.update.length, 1);
    assert.equal(calls.update[0].comment_id, 99);
    assert.equal(calls.failed.length, 1);
  });

  await t.test('fixing the PR updates the comment to resolved', async () => {
    const { args, calls } = fake({ ...GOOD, comments: [sticky(`${MARKER}\nold`)] });
    await run(args);
    assert.equal(calls.update.length, 1);
    assert.match(calls.update[0].body, /resolved/);
    assert.equal(calls.failed.length, 0);
    assert.equal(calls.info.length, 1);
  });

  await t.test('compliant PR without a comment does nothing', async () => {
    const { args, calls } = fake(GOOD);
    await run(args);
    assert.equal(calls.create.length, 0);
    assert.equal(calls.update.length, 0);
    assert.equal(calls.failed.length, 0);
  });

  await t.test('unchanged text is not rewritten', async () => {
    const { args, calls } = fake({ ...GOOD, comments: [sticky(renderComment([], URL))] });
    await run(args);
    assert.equal(calls.update.length, 0);
    assert.equal(calls.create.length, 0);
  });

  await t.test('a marker comment by another author is ignored', async () => {
    const { args, calls } = fake({ ...BAD, comments: [sticky(MARKER, 'someone')] });
    await run(args);
    assert.equal(calls.create.length, 1);
    assert.equal(calls.update.length, 0);
  });
});
