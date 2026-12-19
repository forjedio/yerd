import type { LocaleKey } from '../../i18n'

/**
 * Every published comparison page, in the order they are listed on the home
 * page, the hub at `/vs/`, and the "also compare" strip on each page. Add a
 * tool here when its `docs/vs/<slug>.md` page lands, with a blurb per locale.
 */
export interface Comparison {
  slug: string
  name: string
  blurb: Record<LocaleKey, string>
}

export const comparisons: Comparison[] = [
  {
    slug: 'laravel-herd',
    name: 'Laravel Herd',
    blurb: {
      root: 'The same .test workflow on Linux too, with no Pro tier and the source in the open.',
      fr: 'Le même flux de travail en .test, sur Linux aussi, sans offre Pro et avec un code source ouvert.',
      es: 'El mismo flujo de trabajo con .test, también en Linux, sin plan Pro y con el código abierto.',
      nl: 'Dezelfde .test-workflow, ook op Linux, zonder Pro-abonnement en met open broncode.',
      de: 'Derselbe .test-Workflow, auch unter Linux, ohne Pro-Abo und mit offenem Quellcode.',
      zh: '同样的 .test 工作流，在 Linux 上也能用，没有 Pro 付费档，源代码完全公开。',
    },
  },
  {
    slug: 'lerd',
    name: 'Lerd',
    blurb: {
      root: 'Both MIT and both on Linux. Native processes instead of Podman containers.',
      fr: 'Tous deux sous licence MIT et sur Linux. Des processus natifs au lieu de conteneurs Podman.',
      es: 'Ambos con licencia MIT y ambos en Linux. Procesos nativos en lugar de contenedores Podman.',
      nl: 'Allebei MIT en allebei op Linux. Native processen in plaats van Podman-containers.',
      de: 'Beide unter MIT-Lizenz und beide unter Linux. Native Prozesse statt Podman-Container.',
      zh: '两者都采用 MIT 许可证，也都支持 Linux。使用原生进程，而不是 Podman 容器。',
    },
  },
  {
    slug: 'flock',
    name: 'Flock',
    blurb: {
      root: 'Both native and open source. MIT instead of AGPL, plus workers, LAN and legacy PHP.',
      fr: "Tous deux natifs et open source. MIT au lieu d'AGPL, avec en plus les workers, le LAN et les anciennes versions de PHP.",
      es: 'Ambos nativos y de código abierto. MIT en lugar de AGPL, además de workers, LAN y versiones antiguas de PHP.',
      nl: 'Allebei native en open source. MIT in plaats van AGPL, plus workers, LAN en oudere PHP-versies.',
      de: 'Beide nativ und Open Source. MIT statt AGPL, dazu Worker, LAN und ältere PHP-Versionen.',
      zh: '两者都是原生应用且开源。采用 MIT 而非 AGPL，另有 Worker、局域网和旧版 PHP 支持。',
    },
  },
  {
    slug: 'envkit',
    name: 'EnvKit',
    blurb: {
      root: 'Both free and all-in-one. Only Yerd is open source, with arm64 Linux and headless.',
      fr: 'Tous deux gratuits et tout-en-un. Seul Yerd est open source, avec Linux arm64 et un mode headless.',
      es: 'Ambos gratuitos y todo en uno. Solo Yerd es de código abierto, con Linux arm64 y modo headless.',
      nl: 'Allebei gratis en alles-in-één. Alleen Yerd is open source, met Linux arm64 en headless.',
      de: 'Beide kostenlos und All-in-one. Nur Yerd ist Open Source, mit Linux arm64 und Headless-Modus.',
      zh: '两者都免费且功能齐全。只有 Yerd 是开源的，并支持 arm64 Linux 和无界面模式。',
    },
  },
]
