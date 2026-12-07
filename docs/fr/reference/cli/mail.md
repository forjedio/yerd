# E-mails {#mail}

Les commandes `yerd mail` inspectent les e-mails capturés par le serveur SMTP de
capture d'e-mails intégré à Yerd. Ce serveur tourne dans le [démon
`yerdd`](../../guide/daemon) et est activé par défaut sur `127.0.0.1:2525` ;
pointez le mailer d'une application dessus et chaque message qu'elle envoie est
stocké localement pour inspection. Le [guide Capture
des e-mails](../../guide/mail) présente le modèle et la façon de brancher une
application ; cette page est la référence des commandes.

::: info Les e-mails capturés restent en local
Le serveur de capture est un puits, pas un relais : rien n'est jamais transféré.
Les e-mails stockés restent listables et effaçables même quand la capture est
désactivée, donc ces commandes fonctionnent que l'écouteur soit lié ou non.
:::

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd mail list` | Liste les e-mails capturés (du plus récent au plus ancien). |
| `yerd mail show <ID>` | Affiche les en-têtes et le corps d'un e-mail capturé. |
| `yerd mail clear` | Supprime tous les e-mails capturés. |

```sh
yerd mail list
yerd mail show 000003
yerd mail clear
```

## `yerd mail list` {#yerd-mail-list}

Affiche un tableau séparé par des tabulations de tous les e-mails capturés, **du
plus récent au plus ancien**, avec trois colonnes : `ID`, `FROM` et `SUBJECT`.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

- L'`ID` est un compteur monotone complété par des zéros (le nom du fichier
  `<id>.eml` sur disque, sans extension). Les identifiants ne sont jamais
  réutilisés, pas même après `clear`, donc un identifiant désigne toujours le
  même message tant qu'il est conservé.
- Un message sans objet s'affiche comme `(sans objet)`.
- Les tabulations, retours chariot et sauts de ligne à l'intérieur d'un en-tête
  sont remplacés par des espaces, afin qu'un en-tête replié ou sur plusieurs
  lignes ne casse pas le tableau.
- Quand rien n'a été capturé, la commande affiche `aucun e-mail capturé`.

## `yerd mail show <ID>` {#yerd-mail-show-id}

Affiche un e-mail capturé par son identifiant. L'`<ID>` est la valeur de la
colonne `ID` de `yerd mail list`.

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

La sortie comprend les en-têtes `From:`, `To:` et `Subject:`, une ligne vide,
puis le **corps texte** décodé du message. Les corps sont déjà décodés MIME
(jeu de caractères et encodage de transfert pris en charge).

| Contenu du message | Ce qu'affiche `show` |
| --- | --- |
| A un corps en texte brut | Le corps texte décodé. |
| HTML uniquement (pas de partie texte) | `(message uniquement HTML - ouvrez-le dans la visionneuse de l'interface graphique)` |
| Aucun corps | `(message vide)` |

::: tip Les corps HTML s'affichent dans l'application de bureau
La CLI n'affiche volontairement pas le HTML brut. Pour lire un message
uniquement HTML, images intégrées comprises, ouvrez-le dans la vue
**E-mails** de l'[application de bureau](../../guide/desktop-app), qui l'affiche
dans une visionneuse isolée.
:::

## `yerd mail clear` {#yerd-mail-clear}

Supprime **tous** les e-mails capturés et affiche `ok`.

```sh
yerd mail clear
```

Cela supprime tous les fichiers `.eml` stockés. Le compteur d'identifiants
n'est **pas** réinitialisé, donc une capture ultérieure ne réutilise jamais
l'identifiant d'un message effacé.

::: warning Pas de suppression message par message depuis la CLI
`yerd mail clear` supprime tout ou rien. Pour supprimer des messages
individuellement, utilisez la vue **E-mails** de l'[application de
bureau](../../guide/desktop-app).
:::

## Sortie JSON {#json-output}

Chaque commande accepte l'option globale `--json` pour une sortie exploitable
par une machine :

```sh
yerd mail list --json          # {"type":"mails","mails":[ ... ]}
yerd mail show 000003 --json   # {"type":"mail","mail":{ ... }}
```

`yerd mail list --json` affiche l'enveloppe de réponse IPC
`{"type":"mails","mails":[ ... ]}`, où chaque élément de `mails` contient les
métadonnées d'un e-mail capturé (`id`, `from`, `to`, `subject`, `date_epoch`,
`read`). `yerd mail show <id> --json` affiche `{"type":"mail","mail":{ ... }}`,
où `mail` est le message décodé complet, avec tous les `headers`, le
`html_body` et le `text_body` (ceux que le message contient), et `attachments`
lorsque le message comporte des parties fichier non intégrées (omis s'il est
vide). `date_epoch` est l'en-tête `Date:` du message en secondes epoch Unix, ou
`0` s'il est absent ou illisible.

## Voir aussi {#see-also}

- [Guide Capture des e-mails](../../guide/mail) : ce qu'est la capture et comment y pointer une application
- [Référence de configuration](../configuration) : la table `[mail]` (`enabled`, `port`)
- [yerd-mail](/developer/crates/yerd-mail) : la crate derrière ces commandes
