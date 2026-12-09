/**
 * PR convention checks used by .github/workflows/pr-checks.yml.
 *
 * Validates the bracket-prefix PR title and the presence of the core section
 * headings from .github/pull_request_template.md, and fails the check with an
 * explanation of each problem.
 *
 * The workflow runs on pull_request with a read-only token, so it can't comment
 * on fork PRs: the failing check's log is the only report. The PR title and body
 * are untrusted data, only matched against, never echoed or executed.
 */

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

async function run({ github, context, core }) {
  const { owner, repo } = context.repo;
  const number = context.payload.pull_request.number;
  const { data: pr } = await github.rest.pulls.get({ owner, repo, pull_number: number });
  const problems = [...checkTitle(pr.title), ...checkBody(pr.body)];

  if (problems.length > 0) {
    const templateUrl = `https://github.com/${owner}/${repo}/blob/${pr.base.ref}/.github/pull_request_template.md`;
    core.setFailed(
      [
        ...problems,
        `Please edit the PR to use the PR template: ${templateUrl}`,
        'Translations and screenshots are optional for contributors: a maintainer adds them before merge.',
      ].join('\n'),
    );
  } else {
    core.info('PR title and description are valid');
  }
}

module.exports = {
  TITLE_PATTERN,
  REQUIRED_HEADINGS,
  normaliseHeading,
  headingsIn,
  checkTitle,
  checkBody,
  run,
};
