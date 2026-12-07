# Processus des sites {#site-processes}

La plupart des projets ont besoin de plus que PHP pour fonctionner dans le
navigateur : un serveur de développement Vite pour le front, un worker Horizon
ou de file d'attente pour les jobs, peut-être un planificateur. Les processus
des sites permettent à Yerd d'exécuter ces commandes pour vous. Chacun
appartient à un site, démarre quand vous ouvrez ce site et s'arrête de nouveau
après un certain temps sans activité, si bien qu'un projet sur lequel vous ne
travaillez pas ne consomme ni mémoire ni CPU.

Un site [Laravel Rust](./laravel-rust) reçoit automatiquement son processus
serveur, `laravel-rust`, et un site [Laravel Go](./laravel-go) reçoit
`laravel-go` ; vous n'avez pas besoin de les ajouter ici.

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

Ouvrez `https://acme-shop.test` : Yerd démarre les deux, attend qu'ils soient
prêts, puis sert la page. Quinze minutes après la dernière requête, il les
arrête.

## Fonctionnement {#how-it-works}

Chaque processus a un **mode** qui indique quand il s'exécute :

| Mode | Démarre | S'arrête |
| --- | --- | --- |
| **À la demande** (par défaut) | À la première requête vers le site. | Quand le site est resté inactif pendant le délai d'inactivité (15 minutes par défaut). |
| **Toujours** | Au démarrage de Yerd. | Seulement quand vous l'arrêtez ou que Yerd s'arrête. Jamais arrêté pour inactivité. |
| **Manuel** | Seulement quand vous le démarrez (`yerd processes start`, ou le bouton Lecture). | Quand vous l'arrêtez, ou quand Yerd s'arrête. |

Et un **type** qui indique ce que Yerd attend :

- Un **démon** (par défaut) est une commande de longue durée comme `npm run dev`
  ou `php artisan horizon`. Il est considéré comme prêt quand son contrôle de
  disponibilité réussit, et Yerd le redémarre s'il plante. Un démon qui plante
  sans cesse est marqué en échec.
- Un processus à **exécution unique** est une étape comme
  `php artisan migrate --force`. Il doit se terminer avec le code de sortie 0
  avant que le site ne soit servi. Les processus à exécution unique passent en
  premier, un par un, dans l'ordre où vous les avez ajoutés, et les démons
  démarrent ensemble après eux.

### La première requête {#the-first-request}

Quand un site à la demande est à froid, le premier chargement de page dans le
navigateur démarre ses processus et affiche une page d'attente jusqu'à ce qu'ils
soient prêts. La page interroge discrètement le serveur en arrière-plan et
enchaîne d'elle-même sur votre page : il n'y a rien à cliquer.

**Show output** sur la page déplie une vue en direct de ce que les processus à
la demande du site ont affiché depuis leur démarrage (les 200 dernières lignes
de chacun, étiquetées avec le nom du processus quand il y en a plusieurs). Elle
suit la ligne la plus récente à mesure qu'elle arrive, sauf si vous remontez
pour lire quelque chose. Le panneau n'apparaît que sur cette machine : les
appareils du LAN et les visiteurs d'un partage ne voient jamais la sortie des
processus.

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="La page d'attente pour acme-shop.test : le logo Yerd dans un anneau qui tourne, « Starting acme-shop.test », une pastille d'état « Starting processes 0:04 », et une section « Why am I seeing this? » expliquant que les processus du site démarrent à la première requête et s'arrêtent en cas d'inactivité" />

Les requêtes qui ne sont pas des chargements de page (appels `fetch()`, clients
d'API, envois de formulaires, requêtes de ressources) ne reçoivent jamais la
page d'attente. Yerd les retient jusqu'à ce que les processus soient prêts,
pendant au plus le temps d'attente (30 secondes par défaut). S'ils sont encore
en train de démarrer après ce délai, la requête reçoit un `503` avec un en-tête
`Retry-After` et le texte `Site processes are starting, retry shortly.`

### Quand un processus échoue {#when-a-process-fails}

Si un processus à exécution unique se termine avec un code non nul, ou si un
démon se termine ou ne devient jamais prêt, le site affiche à la place une page
d'échec. Elle nomme le processus, montre la fin de son journal et propose un
bouton **Try again** une fois la pause après échec (10 secondes par défaut)
écoulée.

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="La page d'échec : « acme-shop.test couldn't start », « The vite process failed: vite exited (exit 1) », les 11 dernières lignes du journal de vite se terminant par « Cannot find module @vitejs/plugin-vue », un bouton « Try again in 7s », la commande pour afficher le journal complet et une explication de la raison de cette page" />

Le journal indique généralement ce qui s'est mal passé : un `npm install`
manquant, un port déjà utilisé, une faute de frappe dans la commande.
Corrigez-le, puis réessayez.

Les visiteurs passant par un [partage](./sharing) ou depuis un autre appareil de
votre [réseau](./localhost-access) voient à la place une simple page « is
unavailable », sans nom de processus, commande ni journal : rien de votre
machine n'en sort.

## Gérer les processus dans l'application de bureau {#managing-processes-in-the-desktop-app}

Ouvrez **Sites**, sélectionnez le site et faites défiler l'inspecteur jusqu'à
**Processus**.

<ThemedImage light="/images/site-processes-light.png" dark="/images/site-processes-dark.png" alt="La carte Processus d'acme-shop.test avec le site Actif : migrate (Exécution unique, À la demande, Terminé 0), vite (Démon, À la demande, Actif, prêt sur fichier public/hot), horizon (Démon, À la demande, Actif) et schedule (Démon, Manuel, Arrêté), chacun avec des boutons journal, modifier et supprimer, et Réglages, Tout démarrer et Tout arrêter dans l'en-tête" />

- **Tout démarrer** et **Tout arrêter** dans l'en-tête démarrent ou arrêtent le
  site entier. Les processus à la demande démarrent et s'arrêtent toujours
  ensemble, car le site a besoin de tous pour être servi.
- **Redémarrer** (la flèche circulaire) redémarre un seul démon en cours
  d'exécution et laisse les autres tourner. C'est utile pour Horizon ou un
  worker de file d'attente, qui chargent votre code une seule fois et ne voient
  pas les modifications ultérieures avant d'être redémarrés.
- **Démarrer** et **Arrêter** sur une ligne n'apparaissent que pour les
  processus Toujours et Manuel, qui s'exécutent indépendamment.
- **Journaux**, **Modifier** et **Supprimer** figurent sur chaque ligne.

### Ajouter un processus {#adding-a-process}

**Ajouter un processus** ouvre une boîte de dialogue. **Partir de** préremplit
une commande courante, que vous pouvez ensuite modifier : Vite, Horizon, Worker
de file d'attente, Planificateur, Reverb ou Migrations. Un modèle déjà utilisé
par le site est grisé.

<ThemedImage light="/images/site-process-add-light.png" dark="/images/site-process-add-dark.png" alt="La boîte de dialogue Ajouter un processus avec le modèle Worker de file d'attente sélectionné : nom « queue », type Démon, commande « php artisan queue:work », répertoire de travail laissé à la racine du site, Démarre réglé sur À la demande, Prêt quand « Toujours actif après quelques secondes », signal d'arrêt SIGTERM et délai d'arrêt de 70 secondes" />

| Champ | Signification |
| --- | --- |
| **Nom** | Lettres minuscules, chiffres, `-` et `_`, jusqu'à 32 caractères, unique au sein du site. |
| **Démon / Exécution unique** | Le type, décrit plus haut. |
| **Commande** | La ligne de commande, exécutée via votre shell de connexion (voir [L'environnement](#the-environment)). |
| **Répertoire de travail** | Relatif au dossier racine du site. Laissez-le vide pour utiliser la racine. |
| **Démarre** | Le mode : À la demande, Toujours ou Manuel. |
| **Prêt quand** | Comment un démon prouve qu'il est prêt (voir [Contrôles de disponibilité](#readiness-checks)). |
| **Signal d'arrêt** | Ce que Yerd envoie pour l'arrêter : `SIGTERM`, `SIGINT` ou `SIGQUIT`. |
| **Délai d'arrêt** | Secondes à attendre après le signal d'arrêt avant de le tuer. Vide, il utilise la valeur globale par défaut. |

::: tip Workers de file d'attente et Horizon
Horizon et `queue:work` interprètent `SIGTERM` comme « terminer le job en cours,
puis quitter ». Horizon attend pour cela jusqu'au `timeout` de son superviseur
le plus long, 60 secondes par défaut : les modèles Horizon et Worker de file
d'attente fixent donc un délai d'arrêt de 70 secondes plutôt que de tuer un job
en cours de route. Un worker inactif quitte immédiatement. Si vous augmentez le
`timeout` d'une file, augmentez le délai d'arrêt en conséquence.
:::

### Journaux {#logs}

**Journaux** sur une ligne affiche les 200 dernières lignes de la sortie de ce
processus. **Actualiser** les recharge.

<ThemedImage light="/images/site-process-logs-light.png" dark="/images/site-process-logs-dark.png" alt="La boîte de dialogue des journaux de vite montrant la bannière de démarrage de Vite, l'URL locale, la ligne APP_URL du plugin Laravel et trois mises à jour de rechargement à chaud des modules" />

Les journaux se trouvent dans le répertoire d'état de Yerd, sous
`site-processes/<site>/<name>.log`. Quand un journal atteint la taille de
rotation (10 Mo par défaut), il est déplacé vers `<name>.log.1`, en remplaçant
le précédent, et un nouveau journal commence.

### Réglages du site {#site-settings}

**Réglages** dans l'en-tête de la carte regroupe les deux valeurs qu'un site
peut remplacer :

<ThemedImage light="/images/site-process-settings-light.png" dark="/images/site-process-settings-dark.png" alt="La boîte de dialogue Réglages des processus : « Arrêter après inactivité (minutes) » affichant 15 (par défaut), et « Réveil par partages et LAN » réglé sur Par défaut (activé)" />

- **Arrêter après inactivité** est le délai d'inactivité du site, en minutes.
  Laissez-le vide pour suivre la valeur globale par défaut.
- **Réveil par partages et LAN** détermine si une requête passant par un
  partage ou venant d'un autre appareil peut démarrer les processus arrêtés.
  Quand il est désactivé, ces requêtes sont servies sans rien démarrer : démarrez
  donc vous-même les processus avant de partager le site.

### Valeurs globales par défaut {#global-defaults}

**Réglages → Général → Processus des sites** définit les valeurs par défaut que
chaque site utilise, sauf s'il les remplace. Chaque champ affiche sa valeur
intégrée tant que vous ne la modifiez pas.

<ThemedImage light="/images/site-process-defaults-light.png" dark="/images/site-process-defaults-dark.png" alt="La carte Processus des sites dans les réglages Général, avec chaque champ à sa valeur par défaut : délai d'inactivité 15 minutes, attente de requête 30 s, pause après échec 10 s, délai d'exécution 600 s, contrôle de vie 3 s, délai d'arrêt 10 s, rotation des journaux 10 Mo, et Réveil par partages et LAN activé" />

| Réglage | Par défaut | Signification |
| --- | --- | --- |
| Délai d'inactivité | 15 min | Durée pendant laquelle un site peut rester sans requête avant l'arrêt de ses processus à la demande. |
| Attente de requête | 30 s | Durée pendant laquelle une requête hors page attend le démarrage des processus avant de recevoir un `503`. |
| Pause après échec | 10 s | Durée d'affichage d'un échec avant que la requête suivante ne réessaie. |
| Délai d'exécution | 600 s | Durée maximale d'un processus à exécution unique avant qu'il ne soit considéré en échec. |
| Contrôle de vie | 3 s | Durée pendant laquelle un démon sans autre contrôle de disponibilité doit rester actif pour être considéré comme prêt. |
| Délai d'arrêt | 10 s | Secondes entre le signal d'arrêt et l'arrêt forcé. |
| Rotation des journaux | 10 Mo | Taille à partir de laquelle le journal d'un processus fait l'objet d'une rotation. |
| Réveil par partages et LAN | Activé | Indique si les requêtes de partage et du LAN peuvent démarrer des processus. |

Les changements s'appliquent au prochain démarrage ou arrêt ; les processus en
cours ne sont pas redémarrés.

## Contrôles de disponibilité {#readiness-checks}

Yerd ne sert le site qu'une fois chaque démon prêt. Choisissez le contrôle qui
correspond à ce que fait la commande :

| Contrôle | CLI | Prêt quand |
| --- | --- | --- |
| Par défaut | `--ready default` | Le processus tourne toujours après le contrôle de vie (3 secondes). Convient aux workers comme Horizon. |
| Port | `--ready tcp:5173` | Quelque chose accepte les connexions sur ce port local. |
| Fichier | `--ready file:public/hot` | Le fichier existe, relativement au répertoire de travail. Le plugin Laravel pour Vite écrit `public/hot` dès que le serveur de développement est lancé, ce qui en fait le meilleur contrôle pour Vite. |
| Délai | `--ready delay:5` | Ce nombre de secondes s'est écoulé et le processus tourne toujours. |

## L'environnement {#the-environment}

Chaque commande s'exécute sous votre compte, via votre shell de connexion, et
voit donc le même `PATH` et les mêmes variables qu'un terminal. Les shims `php`,
`composer`, `node`, `npm` de Yerd et les autres [outils](./tooling) passent en
tête du `PATH` : `php artisan` utilise ainsi la version de PHP du site et `npm`
la [version de Node](./node) du site. Les réglages de
[proxy sortant](./corporate-networks) sont également transmis.

Chaque processus s'exécute dans son propre groupe de processus. L'arrêter envoie
le signal d'arrêt à tout le groupe, attend le délai d'arrêt, puis tue ce qui
reste, si bien que les processus enfants comme esbuild ne traînent pas.

## Partager les processus avec votre équipe {#sharing-processes-with-your-team}

Le [`.yerd.toml`](./project-file) d'un projet peut déclarer ses processus pour
que `yerd init` les configure pour tout le monde :

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

Comme ce sont des commandes que Yerd exécutera sur votre machine, `yerd init`
les affiche toutes en entier et demande confirmation avant de les importer.
L'application de bureau demande de la même façon. Yerd retient exactement ce
que vous avez approuvé ; si les processus du fichier changent par la suite, il
redemande. Si vous refusez, ou si vous lancez `yerd init` sans terminal, le
reste du fichier est appliqué et les processus sont ignorés avec un
avertissement. Consultez la [référence du fichier de projet](../reference/project-file#processes)
pour toutes les clés.

## Depuis la ligne de commande {#from-the-command-line}

Tout ce qui précède est disponible via [`yerd processes`](../reference/cli/processes) :

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
