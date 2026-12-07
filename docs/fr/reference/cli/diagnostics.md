# État et diagnostics {#status-diagnostics}

| Commande | Description | Exemple |
| --- | --- | --- |
| `yerd ping` | Vérifie que le démon est en vie (affiche `pong`). | `yerd ping` |
| `yerd status` | Affiche un instantané de l'état du démon, du proxy, du DNS, des ports, de l'autorité de certification et de PHP. | `yerd status` |
| `yerd doctor` | Diagnostique les problèmes courants et rapporte les constats. | `yerd doctor` |
| `yerd doctor fix` | Tente des réparations sûres et non privilégiées (par exemple redémarrer un pool FPM planté). | `yerd doctor fix` |

```sh
yerd ping            # pong, if the daemon is up
yerd status          # one-screen health snapshot
yerd doctor          # report problems and remedies
yerd doctor fix      # apply safe automatic fixes, then list what still needs you
```

`yerd status` indique le PID du démon, sa durée de fonctionnement et sa RSS, la version, le TLD, les ports HTTP/HTTPS liés (en signalant le repli sans root ou un redirecteur de ports macOS actif), l'adresse du répondeur DNS, l'état et le chemin de confiance de l'autorité de certification, l'état d'installation du résolveur, la charge moyenne, le nombre de sites, et une liste des pools PHP par version (état, PID, socket d'écoute, RSS, mise à jour disponible).

`yerd doctor` affiche chaque constat avec une marque de gravité (`✓` ok, `⚠` avertissement, `✗` échec), une ligne de détail et un remède `→` lorsqu'il en existe un. `yerd doctor fix` liste d'abord ce qu'il a appliqué, puis ce qui demande encore une intervention manuelle.

L'un de ces constats est `DomainShadowed` (un `Warn`) : deux sites revendiquent le même domaine, donc le domaine principal d'un site est masqué par l'autre. Le remède consiste à retirer le doublon avec `yerd domain remove` ou à déplacer le site masqué vers un domaine libre avec `yerd domain primary`.

::: info Codes de sortie des diagnostics
`yerd doctor` (et `yerd doctor fix`) sortent avec `1` si un constat est de gravité `Fail`, sinon `0`. Un `Warn` seul ne fait **pas** échouer le code de sortie. C'est vrai en mode lisible comme en mode `--json`, donc doctor peut servir sans risque de garde-fou en CI.

Si le démon est injoignable, `yerd doctor` est traité à part : au lieu de l'erreur générique « démon injoignable », il fait apparaître un constat synthétique **Fail** `Le démon n'est pas en cours d'exécution` et sort avec `1`, si bien qu'un démon arrêté apparaît comme un échec de doctor, de façon cohérente entre `--json` et le code de sortie.
:::

Voir le [guide Diagnostics](../../guide/diagnostics) pour l'explication de chaque vérification.
