---
description: Importez les réglages par site de Laravel Herd, Laravel Valet, Lerd, Flock et EnvKit dans un .yerd.toml, un projet à la fois ou tous les sites d'un coup, sans modifier l'autre outil.
---

# Importer depuis d'autres outils {#importing-from-other-tools}

Vous venez de [Laravel Herd](https://herd.laravel.com), de [Laravel Valet](https://laravel.com/docs/valet),
de [Lerd](https://github.com/lerd-env/lerd), de Flock ou d'EnvKit ?
Yerd lit les réglages que ces outils conservent pour chaque projet (sa version
de PHP, le HTTPS, les domaines supplémentaires, les services et, quand la correspondance est nette,
ses processus), les écrit dans le [`.yerd.toml`](./project-file) du projet, puis applique ce fichier.
Les fichiers de l'autre outil sont seulement lus : Yerd ne le modifie jamais, ne l'arrête jamais et
ne le désinstalle jamais. Vous pouvez donc le garder installé pendant que vous essayez Yerd, et
revenir en arrière à tout moment.

Il y a deux façons de faire :

- **Un projet à la fois**, depuis la boîte de dialogue de liaison, le menu ··· d'un site ou `yerd init`.
- **Tout ce que connaît un outil**, avec le bouton **Importer depuis…** de la page **Sites** ou
  `yerd migrate <herd|valet|lerd|flock>`. Cela parque les dossiers parqués de l'outil, lie ses sites,
  écrit les réglages de chaque projet et recrée ses proxys.

Dans les deux cas, vous voyez d'abord un aperçu, et rien n'est écrit tant que vous ne l'avez pas accepté.

::: tip Importez avant de désinstaller
Lancez l'import tant que les fichiers de l'autre outil sont encore sur le disque. Arrêter l'outil
(voir [Passer à Yerd](./switching-to-yerd)) ne pose aucun problème ; supprimer son dossier de
réglages, si.
:::

## Ce que lit l'import de chaque outil {#what-each-tool-s-import-reads}

| Outil | Par projet | À l'échelle de la machine (import groupé) |
| --- | --- | --- |
| Laravel Herd (macOS) | `herd.yml`, `.valetrc`, `.valetphprc` | Le dossier Valet de Herd : `config.json` (TLD et dossiers parqués), ses liens `Sites`, `Certificates`, et les marqueurs de PHP isolé et de proxy dans `Nginx` |
| Laravel Valet (macOS) | `.valetrc`, `.valetphprc` | `~/.config/valet` : `config.json` (TLD et dossiers parqués), ses liens `Sites`, `Certificates`, et les marqueurs de PHP isolé et de proxy dans `Nginx` |
| Lerd | `.lerd.yaml` avec `.lerd.local.yaml` par-dessus, `.php-version` | `config.yaml` (TLD et dossiers parqués) et `sites.yaml` (sites liés) |
| Flock | `.flockrc` dans le dossier et ses parents | `config.json` (TLD, dossiers parqués, sites et proxys) |
| EnvKit | `envkit.json` avec `envkit.local.json` par-dessus | Non lu : EnvKit s'importe un projet à la fois |

Yerd trouve ces fichiers là où chaque outil les range par défaut. Ceux de Lerd respectent
`XDG_CONFIG_HOME` et `XDG_DATA_HOME`, et ceux de Flock respectent `FLOCK_HOME`, tels que les voit le
démon Yerd.

`.valetrc` et `.valetphprc` comptent pour Herd uniquement quand Herd connaît le dossier (un lien,
un dossier parqué ou un `herd.yml`) ; sinon, ils comptent pour Valet. Les registres machine de
Herd et de Valet, et donc leur import groupé (**Importer depuis…** et `yerd migrate`), ne sont lus
que sur macOS. Trouver un seul projet à partir de `herd.yml`, `.valetrc` ou `.valetphprc` fonctionne
sur tous les systèmes.

### Ce qui est repris et ce qui ne l'est pas {#what-maps-and-what-doesn-t}

L'ordre de priorité propre à chaque outil est conservé. Pour Herd, une version de PHP isolée
l'emporte sur `herd.yml`, qui l'emporte sur `.valetphprc` et `.valetrc`. Pour Valet, une version de PHP isolée
l'emporte sur `.valetphprc`, qui l'emporte sur `.valetrc`. Pour Lerd, `.lerd.yaml`
l'emporte sur `.php-version`, qui l'emporte sur `sites.yaml`. Les domaines perdent le TLD de l'autre
outil et deviennent des [domaines supplémentaires](./sites) Yerd : `admin.shop.test` devient donc
`admin.shop`.

| Outil | Importé | Indiqué comme non importé |
| --- | --- | --- |
| Herd | Nom du site, PHP, HTTPS, alias et liens supplémentaires, services de `herd.yml` | `integrations`, `workspaces`, `app_server` et les autres clés de `herd.yml` sans équivalent dans Yerd |
| Valet | Nom du site, PHP, HTTPS, liens supplémentaires | Un `LocalValetDriver.php` personnalisé |
| Lerd | PHP, Node, HTTPS, domaines, services, workers Laravel `queue`, `schedule` et `horizon`, workers personnalisés | Définitions de services personnalisés, workers `reverb` et `stripe`, `public_dir`, réglages FrankenPHP et de conteneur, `db` (les bases de données ne sont pas créées) |
| Flock | PHP, Node, HTTPS, alias et sous-domaines | Types de sites non PHP, `server`, `worker`, `reverb`, `root` |
| EnvKit | PHP, extensions, domaine et alias, moteurs de base de données en tant que services, processus, le planificateur, les workers de file d'attente | Valeurs de `php.ini`, `tasks`, `hooks`, `web_server`, les bases de données elles-mêmes, arguments de file d'attente non sûrs |

Chaque réglage non importé est indiqué avec sa raison : rien ne disparaît en silence. Un `.nvmrc`
ou un `.node-version` dans le projet l'emporte toujours sur une version de Node venant d'un autre
outil, car Yerd lit lui-même ces fichiers.

::: info Un `.yerd.toml` existant l'emporte toujours
Aucun import n'est proposé pour un dossier qui possède déjà un `.yerd.toml`. Modifiez ou supprimez
d'abord le fichier si vous voulez le remplacer. Un import groupé applique plutôt le fichier
existant tel quel.
:::

## Un projet à la fois {#one-project-at-a-time}

### Dans l'application de bureau {#in-the-desktop-app}

Ouvrez **Nouveau site** → **Dossier existant** (ou **Lier le site** dans la palette de commandes) et
choisissez le projet. Quand un autre outil a des réglages pour lui, un bandeau l'indique, avec un
interrupteur **Les importer** activé par défaut. **Voir ce qui est importé** ouvre l'aperçu : le
`.yerd.toml` que Yerd va écrire, et les réglages qu'il laisse de côté. Quand plusieurs outils
connaissent le dossier, choisissez-en d'abord un. Désactiver l'interrupteur lie le dossier de la
façon habituelle.

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="La boîte de dialogue de liaison avec un bandeau indiquant que le dossier contient des réglages de Herd, l'interrupteur Les importer activé et l'aperçu du .yerd.toml qui sera écrit" />

Un site que Yerd sert déjà (un dossier parqué, par exemple) affiche une petite étiquette
**Importer** dans la liste quand un autre outil a des réglages pour lui. Son menu ··· propose alors
**Importer les réglages de {tool}…**, qui ouvre le même aperçu, puis écrit et applique le fichier
quand vous acceptez.

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="La boîte de dialogue Importer les réglages d'un site, montrant le .yerd.toml traduit depuis Lerd et les réglages non importés" />

Après que vous avez parqué un dossier, un avis indique combien de ses projets sont connus d'autres
outils, et propose l'import groupé quand la configuration de cet outil a été trouvée sur cette
machine.

### Depuis le terminal {#from-the-terminal}

Dans un dossier sans `.yerd.toml`, [`yerd init`](../reference/cli/init) propose l'import avant son
assistant :

```sh
cd ~/code/shop
yerd init
```

Il affiche le fichier qu'il écrirait et les réglages qu'il laisse de côté, puis pose la question.
Répondre non lance l'assistant habituel à la place. `yerd link` et `yerd park` affichent une
indication d'une ligne quand le dossier contient les réglages d'un autre outil.

## Tous les sites d'un coup {#every-site-at-once}

**Importer depuis…** sur la page **Sites**, ou `yerd migrate`, importe tous les sites que l'outil
connaît sur cette machine. Herd et Valet ne sont proposés que sur macOS.

```sh
yerd migrate lerd
```

Vous voyez d'abord le plan :

- **Les dossiers parqués** que Yerd va parquer (ou qu'il parque déjà).
- **Les sites**, chacun avec ce qui lui arrive : lié, déjà un site, ou servi depuis son dossier
  parqué, et si un `.yerd.toml` est écrit ou si celui déjà présent dans le dossier est appliqué.
- **Les proxys**, recréés en tant que [proxys inverses](./proxies) Yerd, avec HTTPS quand l'outil
  l'avait.
- **Les conflits**, comme un nom déjà utilisé par un autre site Yerd. Ces sites sont ignorés avec
  un avertissement ; tout le reste est quand même importé.

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="La boîte de dialogue Importer depuis un autre outil montrant le dossier parqué de Lerd, ses sites avec ce qui arrive à chacun, un proxy et l'interrupteur des processus" />

Rien ne change tant que vous n'avez pas confirmé. Sans terminal, `yerd migrate` affiche seulement
le plan ; ajoutez `--yes` pour importer sans confirmation. `--json` affiche le plan, ou le résultat
de la tâche avec `--yes`. Consultez la [référence de la commande](../reference/cli/sites#yerd-migrate).

## Les processus demandent votre autorisation {#processes-need-your-permission}

Certains réglages deviennent des [processus de site](./site-processes), comme le worker de file
d'attente de Lerd ou le planificateur d'EnvKit. Yerd exécute ces commandes en votre nom : elles ne
sont donc importées que si vous les autorisez, comme pour un `.yerd.toml` versionné :

- Pour un seul projet, la boîte de dialogue d'approbation des processus liste chaque commande avant
  que quoi que ce soit ne soit écrit.
- Pour un import groupé, un seul interrupteur **Autoriser ces processus** (désactivé par défaut)
  couvre les sites qui en déclarent. La CLI pose la question une fois, avec non par défaut.
- `yerd migrate --yes` n'autorise jamais les processus ; le reste de chaque site est quand même
  importé.

Les commandes comme les `custom_workers` de Lerd et les `processes` d'EnvKit sont copiées telles
quelles. Aucune ne s'exécute avant que vous l'ayez approuvée dans la demande de confiance des
processus.

## Voir aussi {#see-also}

- [Passer à Yerd](./switching-to-yerd) - arrêter l'autre outil et confier les ports à Yerd
- [Fichier de projet](./project-file) - ce que contient `.yerd.toml` et où vont vos modifications locales
- [Sites](./sites) - sites parqués et liés
- [`yerd init`](../reference/cli/init) et [`yerd migrate`](../reference/cli/sites#yerd-migrate)
