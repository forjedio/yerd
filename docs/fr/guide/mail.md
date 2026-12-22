# Capture des e-mails {#mail-capture}

Yerd intègre un **serveur SMTP de capture des e-mails** : un puits local qui intercepte
chaque e-mail que vos apps « envoient » et le conserve pour que vous puissiez l'inspecter, à la manière de Herd. Faites pointer
le mailer de votre app vers lui, et les réinitialisations de mot de passe, confirmations de commande et
notifications en file d'attente arrivent dans Yerd plutôt que dans une vraie boîte de réception. Rien n'est jamais relayé :
**les e-mails capturés ne quittent jamais votre machine**.

C'est l'équivalent pour le développement local de Mailpit / MailHog / Mailtrap, sauf qu'il n'y a
rien à installer ni à lancer : il fait partie du [démon `yerdd`](./daemon) qui
fait déjà tourner vos sites, PHP, le HTTPS et le DNS.

## Dans l'application de bureau {#in-the-desktop-app}

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="La page E-mails : la boîte de réception à côté d'une confirmation de commande HTML dans l'onglet Aperçu, avec sa pièce jointe PDF et une image distante bloquée" />

L'[application de bureau](./desktop-app) présente la capture des e-mails sur sa propre page **E-mails**
dans la barre latérale. C'est la façon la plus complète de piloter
la capture et de lire ce qui a été intercepté.

- La page est la **boîte de réception** : les messages capturés à gauche (les non lus
  marqués d'un point et comptés à côté de **Boîte de réception**) et le message ouvert à
  droite. Dans une fenêtre étroite, la liste devient un tableau et un message s'ouvre dans un
  panneau latéral.
- La barre d'outils affiche l'**état de la capture** : **Capture sur 2525** quand
  l'écouteur est actif, **Port 2525 occupé** quand la capture est activée mais que le port était occupé
  au démarrage, ou **Capture désactivée**. Juste après avoir basculé la capture, elle indique
  **Redémarrez Yerd pour appliquer** jusqu'au redémarrage du démon.
- **Configuration** contient l'interrupteur **Capturer les e-mails sortants**, l'adresse SMTP avec un
  lien **Changer de port** vers Réglages ▸ Ports de l'application (les deux modifications prennent
  effet au prochain redémarrage du démon), et les clés de messagerie du `.env` Laravel
  (`MAIL_HOST`, `MAIL_PORT`, …) prêtes à copier, avec un nom et une adresse d'expéditeur
  modifiables.
- **Toutes les apps** filtre la boîte de réception sur une seule app émettrice (le nom affiché de l'expéditeur,
  sinon le site qui l'a envoyé, sinon l'adresse), et le bouton corbeille efface
  tous les messages capturés.
- Le bouton de détachement ouvre la fenêtre **E-mails** séparée, avec la même boîte de réception et le même
  lecteur, pour garder les e-mails capturés à côté de votre éditeur et de votre navigateur.

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="La boîte de dialogue Configuration des e-mails : l'interrupteur de capture, l'adresse SMTP avec Changer de port, et les clés .env Laravel remplies à partir du nom et de l'adresse d'expéditeur" />

Dans une fenêtre étroite, la boîte de réception devient un tableau avec l'app émettrice, le destinataire
et l'heure, et un message s'ouvre dans un panneau par-dessus :

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="La page E-mails dans une fenêtre étroite, listant les e-mails capturés sous forme de tableau" />

Les e-mails capturés sont suivis comme **lus ou non lus**. Les nouveaux messages alimentent un
badge de non-lus affiché à trois endroits : une pastille sur l'élément **E-mails** de la barre latérale
(cliquez dessus pour ouvrir la fenêtre E-mails), un point orange sur l'icône de la barre système, et une
étiquette **E-mails (N)** dans le menu de la barre système. Cliquer sur un message le marque comme lu, et les messages non lus
sont mis en évidence dans la liste (le message sélectionné automatiquement à l'ouverture reste
non lu tant que vous ne cliquez pas dessus), si bien que le badge reflète toujours ce que vous n'avez pas encore
regardé.

## Depuis la ligne de commande {#from-the-command-line}

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## Activée par défaut {#on-by-default}

La capture des e-mails est **activée par défaut**. Le démon ouvre un petit écouteur SMTP sur
`127.0.0.1:2525` (le `DEFAULT_MAIL_PORT`) au démarrage : aucune configuration, aucune élévation, aucune
résolution `.test` requise. Il parle juste assez SMTP pour un mailer de développement (`EHLO`,
`MAIL FROM`, `RCPT TO`, `DATA`, `QUIT`) ; il n'y a **ni AUTH ni TLS**, et tous les
destinataires sont acceptés.

::: info Local uniquement, jamais relayé
Le serveur est un *puits*, pas un relais. Un message capturé est écrit sur le disque et
présenté pour inspection ; il n'est jamais transmis à un vrai serveur de messagerie, vous pouvez donc
tester les flux d'e-mails de votre app sans aucun risque qu'un message égaré atteigne une vraie
personne.
:::

::: tip Un échec de liaison n'est pas fatal
Si le port `2525` est déjà utilisé (par un autre outil de capture, par exemple), le démon journalise un
avertissement et fonctionne avec une capture *qui n'écoute pas* : vos sites ne tombent jamais à cause
d'un port de messagerie occupé. `yerd status` indique si l'écouteur s'est réellement lié.
:::

## Faire pointer une app vers Yerd {#pointing-an-app-at-yerd}

Configurez le mailer de votre app pour qu'il parle SMTP en clair à `127.0.0.1:2525`, sans
authentification ni chiffrement. Pour une app Laravel, cela tient en quatre lignes dans
`.env` :

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

Envoyez un e-mail (une réinitialisation de mot de passe, `php artisan tinker` + `Mail::raw(...)`, une tâche
en file d'attente) et il est capturé immédiatement. N'importe quel framework ou langage fonctionne de la même façon :
tout ce qui peut envoyer du SMTP vers un port loopback sans authentification ni TLS.

::: warning N'y faites pas pointer la production
C'est une commodité de développement, sans authentification ni sécurité du
transport. Il n'écoute que sur loopback et n'est pas conçu pour être joignable depuis un réseau.
Réservez ces réglages à votre `.env` local.
:::

## Lire les e-mails capturés depuis la CLI {#reading-captured-mail-from-the-cli}

Trois sous-commandes couvrent la boucle habituelle. Voir la
[référence CLI de Mail](../reference/cli/mail) pour le format exact des sorties.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` affiche un tableau `ID`, `FROM` et `SUBJECT`, du plus récent au plus ancien. Passez
un identifiant à `yerd mail show` pour lire un message :

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` affiche les en-têtes et le **corps texte**. Un message qui ne contient qu'un
corps HTML (sans partie texte brut) affiche une courte note qui vous renvoie vers le lecteur graphique,
capable de l'afficher. `yerd mail clear` supprime tous les e-mails capturés.

::: tip Sortie lisible par une machine
Comme toutes les commandes `yerd`, les commandes mail acceptent l'option globale `--json` pour
les scripts : `yerd mail list --json` produit les métadonnées des e-mails capturés en JSON, et
`yerd mail show <id> --json` produit le message décodé complet (en-têtes et les deux
corps).
:::

## Le lecteur {#the-viewer}

Le lecteur de la page **E-mails** de l'[application de bureau](./desktop-app) et de la fenêtre
autonome **E-mails** (ouverte avec le bouton de détachement de la page E-mails, le badge de non-lus
de la barre latérale, l'élément **E-mails** de la barre système ou ⇧⌘M) décode chaque message pour
vous : un corps **HTML** rendu dans l'onglet **Aperçu**, la source HTML brute sous forme de texte dans
**HTML**, le corps texte brut dans **Texte** et tous les en-têtes dans **En-têtes**. Depuis l'interface graphique, vous pouvez lire et supprimer des
messages individuels, tout effacer, ouvrir les **pièces jointes** et suivre les liens **http(s) /
mailto / tel** dans les corps HTML comme texte brut (ils s'ouvrent dans le navigateur
ou le gestionnaire de votre OS).

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="La fenêtre autonome E-mails avec un e-mail de réinitialisation de mot de passe ouvert" />

Le corps HTML est assaini avec **DOMPurify** et rendu dans un **Shadow DOM**
dans le lecteur (pour que les clics sur les liens fonctionnent de façon fiable dans WKWebView sous macOS). Les liens
`http(s)` / `mailto` / `tel` ouvrables sont marqués et ouverts via le navigateur ou le
gestionnaire de l'OS ; les liens `#section` internes font défiler le message, et tout autre lien ne fait
rien, si bien qu'un message ne peut jamais faire naviguer l'app. Le message est confiné à
son panneau : ses styles ne peuvent rien positionner par-dessus le reste de la fenêtre.
Les images en ligne référencées par `cid:` sont intégrées sous forme d'URL `data:`.
Les images distantes, feuilles de style, arrière-plans CSS (y compris `image-set()`) et
attributs `background` de tableau (par exemple un logo servi en `https://`) sont **bloqués
par défaut**, pour que le simple fait d'ouvrir un message ne puisse pas contacter l'extérieur. Les ressources locales se
chargent toujours : tout ce qui se trouve sur votre TLD Yerd (un logo à `https://shop.test/logo.png`),
`localhost` ou une adresse loopback est servi par votre propre machine. Une barre à côté des
onglets indique ce qui a été bloqué (par exemple « 1 image distante bloquée ») ; utilisez **Charger**
quand vous voulez l'afficher, et **Masquer** pour le bloquer à nouveau. L'onglet **En-têtes** liste ces
URL sous **Contenu distant**.

Quand l'onglet **Aperçu** est ouvert, un sélecteur **Auto / Clair / Sombre** à côté des onglets
change l'affichage du message lui-même, jamais le thème de l'app, et votre choix est
mémorisé. **Auto** suit votre système ; **Clair** et **Sombre** appliquent les styles clairs
ou sombres du message lui-même. Un message sans styles sombres s'affiche de la même façon dans tous les modes.

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="L'onglet En-têtes d'un e-mail capturé, listant chaque en-tête et l'image de suivi bloquée sous Contenu distant" />

Les pièces jointes non intégrées apparaissent dans un bandeau sous
l'en-tête du message et s'ouvrent avec l'app par défaut de l'OS ; **Supprimer** retire le message
ouvert après confirmation. Un message dont le corps ne peut pas être lu (par exemple un
fichier `.eml` manquant) propose quand même **Supprimer** dans le lecteur.

## Configuration {#configuration}

Les réglages de capture des e-mails se trouvent dans votre [fichier de configuration](../reference/configuration), dans
une table `[mail]` :

```toml
[mail]
enabled = true
port = 2525
```

Les deux clés ont une valeur par défaut (activée, port `2525`), si bien qu'une configuration écrite avant l'existence de la capture
fonctionne toujours, et une installation par défaut n'écrit aucune table `[mail]`. Vous
n'avez normalement pas à modifier ce fichier à la main : pilotez-le depuis l'[application de bureau](./desktop-app),
qui garde la configuration synchronisée.

::: warning Les modifications s'appliquent au prochain redémarrage du démon
Changer le port ou activer/désactiver la capture est enregistré immédiatement mais ne prend effet
qu'au **prochain démarrage/redémarrage du démon** : il n'y a pas de reliaison à chaud. Lancez
`yerd restart daemon` pour appliquer une modification tout de suite.
:::

Les e-mails capturés sont stockés dans le répertoire de données du démon, sous `<data>/mail`, avec un
fichier `.eml` par message plus un cache de métadonnées `index.json`. Le stockage conserve un
nombre limité de messages récents (les plus anciens sont évincés au-delà du plafond) et reste
toujours disponible : les e-mails déjà capturés restent listables et effaçables même quand la
capture est désactivée.

## Voir aussi {#see-also}

- [Référence CLI de Mail](../reference/cli/mail) : `list`, `show`, `clear` en détail
- [L'application de bureau](./desktop-app) : où se trouvent la vue E-mails et le lecteur E-mails
- [Référence de configuration](../reference/configuration) : la table `[mail]`
- [Le démon](./daemon) : comment `yerdd` lie le serveur de capture
- Approfondissement développeur : [yerd-mail](/developer/crates/yerd-mail)
