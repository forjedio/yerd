/**
 * PR convention checks used by .github/workflows/pr-checks.yml.
 *
 * Validates the bracket-prefix PR title and the presence of the core section
 * headings from .github/pull_request_template.md, then keeps one sticky comment
 * (found by MARKER) that reports problems and flips to "resolved" once fixed.
 *
 * Security: the workflow runs on pull_request_target, so this file always comes
 * from the base branch, never the PR. The PR title and body are untrusted data:
 * they are only matched against, never echoed into the comment or executed.
 */

const MARKER = '<!-- yerd-pr-checks -->';

const BOT_LOGIN = 'github-actions[bot]';

const TITLE_PATTERN = /^\[(Feat|Fix|Docs|Task|Meta)\] .+/;

const REQUIRED_HEADINGS = ['What does this PR do?', 'Type of change', 'Checklist'];

const HEADING_LINE = /^ {0,3}#{1,6}[ \t]+(.+?)[ \t#]*$/;

function normaliseHeading(text) {
  return text.toLowerCase().replace(/\s+/g, ' ').trim().replace(/[?:.]+$/, '').trim();
}

function stripComments(body) {
  return (body ?? '').replace(/\r/g, '').replace(/<!--[\s\S]*?-->/g, '');
}

function headingsIn(body) {
  const found = new Set();
  for (const line of stripComments(body).split('\n')) {
    const match = HEADING_LINE.exec(line);
    if (match) {
      found.add(normaliseHeading(match[1]));
    }
  }
  return found;
}

function checkTitle(title) {
  if (TITLE_PATTERN.test(title ?? '')) {
    return [];
  }
  return [
    'The title must start with `[Feat]`, `[Fix]`, `[Docs]`, `[Task]` or `[Meta]`, ' +
      'followed by a space and a short description, for example ' +
      '`[Feat] Per-site PHP runtime settings`.',
  ];
}

function checkBody(body) {
  if (stripComments(body).trim() === '') {
    return [
      'The description is empty. Please fill in the PR template.',
    ];
  }
  const found = headingsIn(body);
  const missing = REQUIRED_HEADINGS.filter((h) => !found.has(normaliseHeading(h)));
  if (missing.length === 0) {
    return [];
  }
  const list = missing.map((h) => `\`${h}\``).join(', ');
  return [
    `The description does not use the PR template. Missing section headings: ${list}.`,
  ];
}

function renderComment(problems, templateUrl) {
  if (problems.length === 0) {
    return [
      MARKER,
      '### PR conventions: resolved',
      '',
      'Everything looks good now: the title and description follow the conventions. Thanks!',
    ].join('\n');
  }
  return [
    MARKER,
    '### PR conventions: please update this PR',
    '',
    ...problems.map((p) => `- ${p}`),
    '',
    `Please edit the PR to use the [PR template](${templateUrl}). ` +
      'Translations and screenshots are optional for contributors: a maintainer adds them before merge.',
    '',
    'This comment updates itself when you edit the PR.',
  ].join('\n');
}

async function run({ github, context, core }) {
  const { owner, repo } = context.repo;
  const number = context.payload.pull_request.number;
  const { data: pr } = await github.rest.pulls.get({ owner, repo, pull_number: number });
  const problems = [...checkTitle(pr.title), ...checkBody(pr.body)];
  const templateUrl = `https://github.com/${owner}/${repo}/blob/${pr.base.ref}/.github/pull_request_template.md`;
  const comments = await github.paginate(github.rest.issues.listComments, {
    owner,
    repo,
    issue_number: number,
    per_page: 100,
  });
  const sticky = comments.find(
    (c) => c.user && c.user.login === BOT_LOGIN && (c.body ?? '').includes(MARKER),
  );
  const text = renderComment(problems, templateUrl);

  if (sticky && sticky.body !== text) {
    await github.rest.issues.updateComment({ owner, repo, comment_id: sticky.id, body: text });
  } else if (!sticky && problems.length > 0) {
    await github.rest.issues.createComment({ owner, repo, issue_number: number, body: text });
  }

  if (problems.length > 0) {
    core.setFailed(problems.join('\n'));
  } else {
    core.info('PR title and description are valid');
  }
}

module.exports = {
  MARKER,
  BOT_LOGIN,
  TITLE_PATTERN,
  REQUIRED_HEADINGS,
  normaliseHeading,
  headingsIn,
  checkTitle,
  checkBody,
  renderComment,
  run,
};
