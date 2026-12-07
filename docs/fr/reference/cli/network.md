# Réseau {#network}

`yerd network proxy` contrôle le proxy HTTP sortant que Yerd utilise pour ses
propres téléchargements, ses vérifications de mise à jour et les outils qu'il
exécute. Voir le [guide Proxy sortant](/fr/guide/corporate-networks) pour le
fonctionnement de la détection, de la liste de contournement et des
identifiants.

## Commandes {#commands}

| Commande | Description |
| --- | --- |
| `yerd network proxy status` | Affiche le mode, le proxy utilisé (mot de passe masqué) et sa provenance, ainsi que la liste de contournement. |
| `yerd network proxy set <URL> [--https <URL>] [--no-proxy <HOSTS>]` | Utilise un proxy manuel. HTTPS passe par le même proxy sauf si `--https` est fourni. `--no-proxy` prend une liste séparée par des virgules et remplace vos entrées de contournement. |
| `yerd network proxy system` | Détecte le proxy automatiquement (par défaut). Les URL manuelles enregistrées sont conservées. |
| `yerd network proxy off` | Se connecte directement, en ignorant les variables d'environnement de proxy. Les URL manuelles enregistrées sont conservées. |
| `yerd network proxy test` | Redétecte le proxy (y compris via votre shell de connexion) et récupère `https://files.yerd.app/latest.json` à travers lui. Sort avec `1` en cas d'échec. |

Toutes les commandes acceptent `--json`, qui affiche la réponse du démon en JSON.

## Exemples {#examples}

```sh
yerd network proxy set http://proxy.corp:3128 --no-proxy corp.com,10.0.0.0/8
yerd network proxy set http://alice:s3cret@proxy.corp:3128
yerd network proxy set http://127.0.0.1:3128      # a local px or cntlm
yerd network proxy status
yerd network proxy test
```

`URL` est en `http://` ou `https://`, avec un `user:password@` et un port
facultatifs. Le schéma vaut `http` par défaut et le port 80 ou 443. Les chemins,
les paramètres de requête et les URL SOCKS sont rejetés.
