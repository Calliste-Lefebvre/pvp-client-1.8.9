# Kalipso Launcher

Launcher Minecraft Java pour Windows, inspiré des anciens launchers : léger (~10 Mo), rapide, sans pub.

- **Jouer** : choisis une installation en bas, clique sur JOUER. Raccourcis vers OptiFine, Forge, Fabric, Iris Shaders et Sodium.
- **Installations** : versions officielles, snapshots, anciennes versions, **Iris & Sodium** (shaders en un clic, comme OptiFine), Fabric, Forge, et le **PvP Client 1.8.9** (Forge + le mod de ce dépôt, déjà intégré).
- Onglet **Tous** : tape une version (ex : 1.8.9) et tu vois tout ce qui existe pour elle (vanilla, OptiFine, Iris, Fabric, Forge, PvP Client).
- À la création d'une installation Forge ou Fabric, une liste de mods (les plus connus d'abord, avec description) : coche ceux que tu veux, ils s'installent tout seuls.
- **OptiFine** : sa licence interdit de le télécharger à ta place. Au premier lancement, le launcher ouvre la page officielle, tu cliques sur Download, il détecte le fichier et s'occupe du reste.
- **Skins** : voir ton skin, en ajouter à ta bibliothèque, en changer en un clic.
- **Paramètres** : comptes Microsoft, mémoire, Java, résolution, et tes **options du jeu** (touches, échelle de l'interface, toggle sprint, zoom OptiFine...) mises automatiquement dans chaque nouvelle installation.

Java est téléchargé tout seul (la bonne version pour chaque version du jeu). Chaque installation a son propre dossier (mondes, mods, packs de ressources) dans `%APPDATA%\.kalipsolauncher\instances`.

## Télécharger

Onglet **Actions** du dépôt > workflow **Launcher Windows** > dernier build vert > **KalipsoLauncher-Windows** (en bas). Dans le zip :

- `Kalipso Launcher_x.y.z_x64-setup.exe` : installateur (raccourci menu Démarrer) ;
- `KalipsoLauncher-portable.exe` : version sans installation.

Windows SmartScreen peut afficher « Windows a protégé votre ordinateur » (l'appli n'est pas signée) : *Informations complémentaires* > *Exécuter quand même*.

## Code

- `ui/` : l'interface (HTML/CSS/JS, sans framework) ;
- `src-tauri/src/` : le moteur en Rust (Tauri 2) : `auth.rs` connexion Microsoft, `game.rs` téléchargement et lancement, `loaders.rs` Forge/Fabric, `java.rs` Java automatique, `skins.rs`.

Compiler soi-même : installer Rust et Node.js, puis `npx @tauri-apps/cli@2 build` dans ce dossier.

Projet non officiel, sans lien avec Mojang ou Microsoft.
