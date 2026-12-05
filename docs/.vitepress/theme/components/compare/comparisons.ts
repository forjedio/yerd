/**
 * Every published comparison page, in the order they are listed on the home
 * page, the hub at `/vs/`, and the "also compare" strip on each page. Add a
 * tool here when its `docs/vs/<slug>.md` page lands.
 */
export interface Comparison {
  slug: string
  name: string
  blurb: string
}

export const comparisons: Comparison[] = [
  {
    slug: 'laravel-herd',
    name: 'Laravel Herd',
    blurb: 'The same .test workflow on Linux too, with no Pro tier and the source in the open.',
  },
  {
    slug: 'lerd',
    name: 'Lerd',
    blurb: 'Both MIT and both on Linux. Native processes instead of Podman containers.',
  },
  {
    slug: 'flock',
    name: 'Flock',
    blurb: 'Both native and open source. MIT instead of AGPL, plus workers, LAN and legacy PHP.',
  },
  {
    slug: 'envkit',
    name: 'EnvKit',
    blurb: 'Both free and all-in-one. Only Yerd is open source, with arm64 Linux and headless.',
  },
]
