# HTTPS et certificats {#https-certificates}

Yerd donne à chaque site `.test` un vrai certificat HTTPS de confiance, sans
aucune manipulation manuelle : pas d'OpenSSL, pas de `mkcert`, pas de fichiers
`.pem` à copier. Vous faites confiance **une seule fois**, pendant
l'installation, à une autorité de certification locale, et chaque site que vous
sécurisez reçoit ensuite un certificat neuf, valide pour le navigateur, dès
qu'il en a besoin.

Cette page explique comment cela fonctionne, comment activer et désactiver
HTTPS site par site, et la petite part de confiance que vous accordez lors de
l'étape d'élévation unique.

## En bref {#the-short-version}

```sh
# One-time: trust Yerd's local CA in your OS trust store (run via sudo).
sudo yerd elevate trust

# Per site: turn HTTPS on, then off.
yerd secure my-app      # -> https://my-app.test  (green padlock)
yerd unsecure my-app    # -> back to http://my-app.test only
```

Après `elevate trust`, `https://my-app.test` se charge dans votre navigateur
avec un certificat valide : aucun avertissement, aucune exception à accepter.

## Fonctionnement du HTTPS automatique {#how-automatic-https-works}

La partie TLS de Yerd se trouve dans la crate `yerd-tls`, entièrement construite
sur des bibliothèques en Rust pur :

- **[rcgen](https://github.com/rustls/rcgen)** génère et signe les certificats.
- **[rustls](https://github.com/rustls/rustls)** termine TLS dans le proxy
  inverse.

Il n'y a **aucune trace d'OpenSSL** dans la pile, et aucun appel à `mkcert`.
L'émission d'un certificat est un appel de bibliothèque, pas un processus
externe.

Les certificats sont organisés en deux niveaux :

```mermaid
flowchart TD
    CA["Yerd Local CA<br/>(racine auto-signée, approuvée une fois)"] -->|signe| Leaf["certificat feuille par site<br/>(par ex. my-app.test)"]
    Leaf -->|servi par| Proxy["proxy inverse rustls"]
    Proxy --> Browser["votre navigateur (cadenas vert)"]
```

### 1. L'autorité de certification locale {#_1-the-local-certificate-authority}

Au premier démarrage du démon (`yerdd`), celui-ci génère une AC locale unique,
un certificat racine auto-signé nommé **« Yerd Local CA »**, et stocke son
certificat et sa clé privée dans le répertoire de données du démon. La clé est
réservée à votre compte utilisateur (`0600`), et le certificat public est écrit
lisible par tous, mais non *modifiable* par le groupe ou les autres, afin que
l'assistant d'approbation puisse refuser un fichier altéré.

Cette AC a quelques propriétés délibérées :

- C'est une clé **ECDSA P-256** (fixée explicitement, et non laissée au choix
  par défaut d'une bibliothèque).
- Elle est marquée comme AC avec une **contrainte de longueur de chemin de 0** :
  elle ne peut signer que des certificats feuilles, jamais d'AC intermédiaires.
- Sa période de validité est d'environ **10 ans** à partir de sa génération.

L'AC expose une **empreinte SHA-256** stable calculée sur le DER de son
certificat. Cette empreinte est la frontière de sécurité utilisée partout où la
confiance est installée ou vérifiée : le nom du fichier sur le disque et toute
valeur affichée ne sont que des étiquettes lisibles.

::: info Une AC, de nombreux sites
Vous ne générez jamais une AC par site. Il existe exactement une AC par machine,
et chaque certificat de site est signé par elle. C'est pourquoi une seule
approbation suffit.
:::

### 2. Certificats feuilles par site {#_2-per-site-leaf-certificates}

Yerd n'émet **pas** à l'avance de certificats pour les sites que vous n'avez pas
visités. Le proxy émet plutôt un certificat feuille **à la demande, lors de la
première requête HTTPS** vers un hôte. Dans le magasin de certificats du démon,
le déroulement est le suivant :

1. Une négociation TLS arrive avec un nom d'hôte SNI (par exemple `my-app.test`).
2. Le magasin consulte son cache en mémoire. S'il trouve l'entrée, il réutilise
   la clé en cache.
3. **Sinon**, il demande à l'AC d'émettre une nouvelle feuille pour ce nom
   d'hôte, enregistre le certificat feuille et sa clé sous forme de fichiers PEM
   à côté de l'AC, les convertit en clé de signature rustls, la met en cache et
   termine la négociation.

Les noms d'hôte SNI sont d'abord normalisés (point final retiré, passage en
minuscules), si bien que `my-app.test`, `MY-APP.TEST` et `my-app.test.`
correspondent tous au même certificat en cache.

Chaque feuille est un certificat moderne, basé uniquement sur les SAN :

- **Pas de Common Name** : l'identité réside entièrement dans les Subject
  Alternative Names, comme l'attendent les navigateurs actuels.
- **Extended Key Usage : `serverAuth`**, ainsi que les usages de clé
  `digitalSignature` et `keyEncipherment`.
- Un **Authority Key Identifier** qui la relie à l'AC.
- Une courte période de validité (un peu plus d'un an), avec un début
  légèrement antidaté pour tolérer un décalage d'horloge.
- Sa propre **clé privée fraîchement générée** : les clés des feuilles ne sont
  jamais partagées avec l'AC ni entre elles.

### SAN génériques {#wildcard-sans}

La couche d'émission accepte des **noms DNS génériques** tels que
`*.my-app.test` comme Subject Alternative Names, en plus du nom d'hôte simple.
Les entrées SAN sont validées comme noms DNS `IA5String` (ASCII) ; les noms non
ASCII sont rejetés avec une erreur claire qui désigne l'entrée fautive. C'est ce
qui permet à un seul certificat de couvrir un site et ses sous-hôtes lorsque
c'est nécessaire. Une feuille générique est émise lorsque vous enregistrez un
domaine générique pour un site avec `yerd domain add <site> '*.<site>.test'`.

::: tip Pourquoi une feuille par hôte plutôt qu'un gros certificat
L'émission à la demande limite les certificats aux noms d'hôte que vous
utilisez réellement, et ajouter un nouveau site ne demande jamais de nouvelle
approbation : la nouvelle feuille est déjà signée par l'AC que vous avez
approuvée le premier jour.
:::

## Approuver l'AC (une fois) {#trusting-the-ca-once}

Une AC auto-signée n'est approuvée ni par votre système ni par vos navigateurs
tant que vous ne l'avez pas ajoutée à un magasin de confiance. Ce geste unique
constitue l'étape à faire une fois :

```sh
sudo yerd elevate trust
```

C'est la **seule** partie de HTTPS qui nécessite les droits root, et elle fait
partie de la configuration unique plus large. Consultez
[Élévation et privilèges](./elevation) pour une vue complète de ce qui
s'exécute avec privilèges et pourquoi.

En coulisses, `yerd elevate trust` n'effectue pas lui-même le travail
privilégié. Il demande au démon le chemin du certificat de l'AC, vérifie que ce
fichier appartient à votre utilisateur et n'est pas modifiable par tous, puis
invoque le petit binaire auditable **`yerd-helper`** pour installer l'AC dans le
magasin de confiance du système. L'assistant reçoit des arguments typés, ne
passe jamais par un shell, ne touche jamais au réseau, fait exactement une seule
chose, puis se termine.

La manière dont l'AC rejoint le magasin système dépend de la plateforme :

| Plateforme | Ce que fait `yerd-helper` |
|---|---|
| macOS | `security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain` (la même approche que `mkcert`) |
| Debian / Ubuntu / Alpine | écrit dans `/usr/local/share/ca-certificates`, puis exécute `update-ca-certificates` |
| RHEL / Fedora / CentOS | écrit dans `/etc/pki/ca-trust/source/anchors`, puis exécute `update-ca-trust extract` |
| Arch | écrit dans `/etc/ca-certificates/trust-source/anchors`, puis exécute `trust extract-compat` |

L'installation est **idempotente**. Sur macOS, `security` renvoie un code non
nul sans gravité lorsque le certificat est déjà présent ; Yerd reconnaît ce cas
(en confirmant que l'empreinte se trouve bien dans le trousseau Système) et le
traite comme un succès. Un véritable échec, comme une demande d'authentification
annulée ou un trousseau verrouillé, remonte toujours comme une erreur.

### Firefox et les autres applications NSS {#firefox-and-other-nss-apps}

Firefox (et quelques autres outils) **n'utilisent pas le magasin de confiance du
système**. Ils conservent leur propre base de certificats NSS par profil. Yerd
gère ce cas séparément : il peut installer l'AC dans chaque base NSS détectée
(les profils Firefox ainsi que `~/.pki/nssdb`) à l'aide de `certutil`.

Cette étape est **effectuée au mieux** :

- Si `certutil` n'est pas dans votre `PATH`, Yerd le consigne dans le journal et
  continue au lieu de faire échouer toute l'opération. (Installez les outils NSS
  de votre distribution, souvent `libnss3-tools`, pour activer la confiance dans
  Firefox.)
- Les résultats sont suivis profil par profil, de sorte qu'une base manquante
  ne bloque pas les autres.

::: warning Firefox affiche encore un avertissement ? Installez certutil
Si Chrome et Safari affichent le cadenas mais que Firefox signale un problème de
certificat, l'installation NSS a très certainement été ignorée faute de
`certutil`. Installez-le et relancez l'étape d'approbation.
:::

## PHP et l'AC locale {#php-and-the-local-ca}

Votre navigateur et le `curl` de votre shell font confiance au HTTPS des
`.test` dès que vous exécutez `sudo yerd elevate trust`, car ils lisent le
magasin de confiance du système. Le **PHP fourni est différent** : il vérifie
TLS avec son propre bundle de certificats OpenSSL, et non avec le trousseau du
système. Sans aide, un appel HTTPS en PHP vers un site `.test` sécurisé échoue
alors que le navigateur est satisfait :

```php
Http::get('https://site-b.test/api/example');
// cURL error 60: SSL certificate problem: unable to get local issuer certificate
```

Yerd corrige cela automatiquement. Au démarrage du démon, il écrit un bundle
géré, `cacert.pem`, dans son répertoire de données (les certificats racines
publics de votre hôte **plus** l'AC Yerd) et y fait pointer le PHP fourni via
`openssl.cafile` et `curl.cainfo`, à la fois pour FPM (les applications servies)
et pour la CLI (`artisan`, `tinker`, `composer`). Le `Http`/Guzzle de Laravel,
`file_get_contents('https://…')` et curl vérifient alors les certificats `.test`
comme le fait le navigateur.

::: info Le HTTPS public n'est jamais sacrifié
Le bundle géré inclut toujours les racines publiques de votre hôte, si bien que
PHP continue de vérifier le HTTPS de l'internet réel (Composer, API externes).
Si Yerd ne trouve aucune racine sur l'hôte, il laisse délibérément intact le
magasin de confiance par défaut de PHP plutôt que de risquer de casser le HTTPS
public, et `yerd doctor` le signalera.
:::

Si un appel HTTPS en PHP vers un site `.test` échoue encore avec
`cURL error 60` après une mise à jour de Yerd, le démon n'a très probablement
pas encore redémarré (le bundle est écrit au démarrage). Lancez `yerd doctor` :
il détecte un bundle manquant ou obsolète et peut le reconstruire :

```sh
yerd doctor        # reports "PHP doesn't trust the local CA" if wrong
yerd doctor fix    # rebuilds cacert.pem
```

Pour les appels `php` directs dans votre shell, assurez-vous que
l'environnement de Yerd est en place avec `yerd path install` (cela exporte
`PHPRC` pour que la CLI lise le `php.ini` de Yerd).

## Activer et désactiver HTTPS par site {#turning-https-on-and-off-per-site}

HTTPS est un interrupteur propre à chaque site. Les deux commandes prennent le
**nom** d'un site (et non une URL) :

```sh
yerd secure my-app      # serve my-app over HTTPS
yerd unsecure my-app    # stop serving my-app over HTTPS
```

| Commande | Effet |
|---|---|
| `yerd secure <site>` | Marque le site comme utilisant HTTPS. (Pour un site parqué, cela le transforme en entrée liée explicite, afin que l'indicateur ait un endroit où être enregistré.) |
| `yerd unsecure <site>` | Retire l'indicateur HTTPS ; le site n'est plus servi qu'en HTTP simple. |

Ce sont deux commandes ordinaires, **sans privilèges** : de simples appels CLI
que le démon applique à sa configuration des sites. Vous n'avez pas besoin de
`sudo` pour sécuriser ou désécuriser un site ; la seule étape privilégiée est
l'approbation de l'AC, que vous avez déjà faite une fois.

Vous pouvez voir d'un coup d'œil quels sites sont sécurisés :

```sh
yerd sites
```

La liste des sites indique pour chacun son type, sa version de PHP, sa racine
de documents et si HTTPS est activé. Pour un instantané complet du démon, y
compris le fait que l'AC soit ou non approuvée dans le magasin système, utilisez :

```sh
yerd status
```

Si `yerd status` indique que l'AC n'est pas approuvée, c'est le signal pour
lancer `sudo yerd elevate trust`. Le diagnostic de Yerd vous y renverra aussi :

```sh
yerd doctor
```

::: tip Ajoutez --json partout
Chaque commande accepte `--json` pour une sortie lisible par une machine, ce qui
est pratique si vous scriptez la configuration de vos sites ou intégrez Yerd à
votre CI.
:::

## Retirer la confiance {#removing-trust}

Si vous souhaitez un jour retirer l'AC de vos magasins de confiance, annulez
l'élévation :

```sh
sudo yerd unelevate trust
```

Cette commande est elle aussi idempotente : si l'empreinte de l'AC est absente
du magasin système, il n'y a simplement rien à retirer et la commande réussit
sans bruit.

## Voir aussi {#see-also}

- [Élévation et privilèges](./elevation) : le modèle complet de configuration
  unique et la frontière de privilèges de `yerd-helper`.
- [Sites](./sites) : parquer, lier et gérer les sites que vous sécurisez.
- [DNS et domaines .test](./dns) : comment `*.test` atteint le proxy en premier
  lieu.
- [Référence CLI](../reference/cli/) : toutes les commandes et options.
- Source : [`yerd-tls`](https://github.com/forjedio/yerd/tree/main/crates/yerd-tls)
  et [`yerd-helper`](https://github.com/forjedio/yerd/tree/main/bin/yerd-helper)
  sur GitHub.
