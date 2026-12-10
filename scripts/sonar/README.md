# SonarQube issues

Downloads the open SonarQube issues and the security hotspots awaiting review
for the project into local files. Nothing is sent anywhere except the SonarQube
server.

Needs Node 20.12 or newer. There are no dependencies to install.

## Setup

```sh
cp scripts/sonar/.env.example scripts/sonar/.env
```

Then fill in `SONAR_HOST_URL`, `SONAR_TOKEN` and `SONAR_PROJECT_KEY` (the same
values the SonarQube workflow reads from the repository secrets). Use a
**User** token (My Account > Security) with Browse permission on the project:
a project analysis token, like the one CI uses, can read issues but is refused
hotspots, and the script then skips them with a warning. `.env` is gitignored.

## Run

```sh
node scripts/sonar/fetch-issues.mjs                       # main branch
node scripts/sonar/fetch-issues.mjs --branch my-branch    # a branch
node scripts/sonar/fetch-issues.mjs --pull-request 123    # a pull request
node scripts/sonar/fetch-issues.mjs --out /some/dir       # another output folder
```

`SONAR_BRANCH` and `SONAR_PULL_REQUEST` in `.env` do the same as the flags.
Branch and pull request analysis need a SonarQube edition that supports them;
on Community Build every scan, including PR scans, replaces the main analysis.
Variables already set in the shell override `.env`.

## Output

Written to `scripts/sonar/output/` (gitignored), replaced on every run:

- **`issues.md`**: a summary, the security hotspots grouped by file (most
  likely vulnerable first), every issue grouped by file with its line range,
  message, rule and key, then the description of every rule involved.
- **`issues.json`**: the same data in structured form (`meta`, `summary`,
  `issues`, `hotspots`, `rules`), most severe first.

Only unresolved issues and hotspots with status To Review are fetched.
SonarQube's search API stops at 10,000 results; the script warns if there are
more.

Line numbers come from the last analysis, so check the code still matches
before fixing an issue.
