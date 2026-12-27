# PvP Client 1.7.10

Version Forge 1.7.10 (10.13.4.1614) du PvP Client. Mêmes mods que la 1.8.9, sauf Old Animations
(la 1.7.10 a déjà les animations 1.7), plus un mode **plein écran sans bordure**.

## Mods

- **Toggle Sprint / Toggle Sneak** : R pour courir sans tenir Ctrl, G pour rester accroupi (touches modifiables dans Options > Contrôles)
- **Menu des mods** : Shift droit (activer/désactiver, réglages, « Déplacer les interfaces »)
- **CPS**, **Reach Display**, **Armor Status** (durabilité, objet en main, flèches avec un arc), **Potion Effects**
- **Sidebar** : déplacer/cacher le scoreboard, cacher les chiffres rouges
- **FOV** : FOV dynamique au sprint, mais l'effet Vitesse ne change plus le FOV
- **Fullbright**, **Low Fire**
- **Borderless** : F11 met le jeu en plein écran sans bordure, Alt+Tab ne fait plus sortir du plein écran

## Installation

1. Installer Forge 1.7.10 (10.13.4.1614) et OptiFine 1.7.10 si tu veux.
2. Mettre `pvpclient-1.7.10-2.0.0.jar` dans le dossier `.minecraft/mods`.

La config est dans `config/pvpclient.json`.

## Compiler

Le .jar est compilé automatiquement par GitHub Actions (onglet Actions > « Build PvP Client 1.7.10 »).
En local : `./gradlew build` dans ce dossier (Java 25 pour lancer Gradle, Java 8 est téléchargé tout seul pour compiler).
Le .jar est dans `build/libs/`.
