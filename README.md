# Rond

Une petite appli pour apprendre les décimales de π par cœur : on les tape une par une, de mémoire, sur une feuille à petits carreaux. Pour **Windows, Linux et macOS**.

![Rond après 50 décimales : une faute soulignée en rouge, un indice en vert](docs/rond.png)

## Télécharger

| Système | Fichier |
|---|---|
| Windows 10 / 11 | [Rond-windows.exe](https://github.com/Pierre-Dunand-Chatellet/Rond/releases/latest/download/Rond-windows.exe) |
| Linux (x86_64) | [Rond-linux-x86_64.tar.gz](https://github.com/Pierre-Dunand-Chatellet/Rond/releases/latest/download/Rond-linux-x86_64.tar.gz) |
| macOS 11 ou plus (Apple Silicon et Intel) | [Rond-macos.zip](https://github.com/Pierre-Dunand-Chatellet/Rond/releases/latest/download/Rond-macos.zip) |

Rien à installer.

- **Windows** : le programme n'est pas signé, Windows peut afficher « Windows a protégé votre ordinateur » : « Informations complémentaires », puis « Exécuter quand même ».
- **Linux** : extraire l'archive, puis `./Rond`.
- **macOS** : l'application n'est pas signée par Apple : clic droit sur Rond, « Ouvrir », puis « Ouvrir » (une seule fois).

## Ce qu'elle fait

- 10 000 décimales, rangées par groupes de 10 comme dans les tables de π.
- Une faute s'écrit en rouge, soulignée, avec la bonne décimale ; on continue sans recommencer.
- « Indice » (ou la touche `?`) montre la décimale suivante, en vert.
- Le record compte les décimales tapées sans aucune faute depuis la première.
- « Commencer à la décimale » pour réviser un passage, par exemple à partir de la 762e (les six 9).
- La partie en cours est gardée : on la retrouve en rouvrant l'appli.
- Au clavier : les chiffres du haut (même en AZERTY, sans Maj) ou le pavé numérique.

L'appli écrit seulement un petit fichier d'état : `%APPDATA%\Rond` sous Windows, `~/Library/Application Support/Rond` sous macOS, `~/.local/share/Rond` sous Linux.

## Compiler

Rust stable, puis `cargo build --release`. Sous Windows, `build.ps1` compile et lance les tests.
