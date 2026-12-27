# Kalipso Launcher & PvP Client

**[English](#english) | [Français](#français)**

## English

I'm trying to rebuild a Minecraft launcher the way they used to be: it opens fast, the interface is simple, and you click Play. It only offers the best version of Minecraft, which is of course **Minecraft Java Edition**.

This repository holds two projects:

- **Kalipso Launcher**, a Windows launcher in [`launcher/`](launcher/), written in Rust (Tauri 2) with a plain HTML/CSS/JS interface;
- **PvP Client**, a Forge mod for 1.8.9 (in `src/`) and 1.7.10 (in [`pvpclient-1.7.10/`](pvpclient-1.7.10/)) that the launcher can install for you.

> **Status:** work in progress. Built with AI-assisted coding.

### The launcher

- **Lightweight.** No ads and no web framework. Being quick to start is the main goal.
- **In sync between versions.** Set your key bindings once and the launcher can put them back in every installation at each launch, from old versions to recent ones. Your other game options (FOV, interface scale, render distance...) are applied to each new installation.
- **The essential mods.** Forge, Fabric, Iris and Sodium are installed for you, and you tick the mods you want from a list. OptiFine has to be downloaded from its official page because of its licence; the launcher opens the page, detects the file and does the rest.
- **One folder per installation**, so worlds, mods and resource packs don't get mixed up.
- **Automatic Java.** The right version is downloaded for each version of the game.
- **Microsoft accounts and skins.** Several accounts, and a skin library you can switch from.

The launcher's interface is in French for now.

#### Download

You need to be signed in to GitHub. Open the [**Actions**](https://github.com/Calliste-Lefebvre/pvp-client-1.8.9/actions/workflows/launcher.yml) tab, choose the latest green **Launcher Windows** run, and download **KalipsoLauncher-Windows** at the bottom of the page. The zip contains an installer and a portable version.

The app is not signed, so Windows SmartScreen may show a warning.

### The PvP Client mod (Forge 1.8.9)

Works with OptiFine, which is installed separately. Press **Right Shift** in game to open the menu: the list of mods is on the left, their settings on the right, and a button lets you drag every HUD element with the mouse. Settings are saved in `.minecraft/config/pvpclient.json`.

The 1.7.10 version has the same mods except Old Animations, plus borderless fullscreen.

| Mod | What it does |
| --- | --- |
| Old Animations | 1.7 blockhitting, 1.7 eating, drinking and bow animations, smooth sneaking, red armour when hit |
| Toggle Sprint | press R to sprint without holding Ctrl, G to stay crouched (toggle sneak) |
| Chat | transparent chat background or custom opacity, press H to hide or show the chat |
| CPS | clicks per second, left and right |
| Reach Display | distance of your last hit |
| Armor Status | durability of your armour and held item, arrows left with a bow |
| Potion Effects | active effects and their duration |
| Sidebar | move or hide the scoreboard, hide the red numbers |
| FOV | keep dynamic FOV when sprinting but not with Speed, bow zoom, forced FOV |
| Fullbright | maximum brightness |
| Low Fire | lower or hidden fire when you are burning |

#### Install the mod without the launcher

1. Install [Forge 1.8.9](https://files.minecraftforge.net) (11.15.1.2318), "Install client".
2. In the **Actions** tab, open the latest green **Run Gradle Build** run and download **mod-jar**.
3. Download [OptiFine 1.8.9 HD U M5](https://optifine.net/downloads).
4. Put both `.jar` files in `%appdata%\.minecraft\mods`.
5. Start Minecraft with the **forge 1.8.9** profile.

#### Build the mod

Gradle runs on **Java 17** and the project uses a **Java 8** SDK. Run `./gradlew build`; the `.jar` is written to `build/libs/`. In IntelliJ, the **Minecraft Client** configuration starts a test game (without OptiFine).

The code is in `src/main/java/fr/pvpclient/`: one file per mod in `module/impl/`, the menus in `gui/`, and the changes to Minecraft's own code in `mixin/`.

---

## Français

J'essaie de refaire un launcher Minecraft comme à l'ancienne : il s'ouvre vite, l'interface est simple, et on clique sur Jouer. Il propose seulement la meilleure version de Minecraft, c'est-à-dire **Minecraft Java Edition**.

Ce dépôt contient deux projets :

- **Kalipso Launcher**, un launcher Windows dans [`launcher/`](launcher/), écrit en Rust (Tauri 2), avec une interface en HTML/CSS/JS sans framework ;
- **PvP Client**, un mod Forge pour la 1.8.9 (dans `src/`) et la 1.7.10 (dans [`pvpclient-1.7.10/`](pvpclient-1.7.10/)) que le launcher peut installer tout seul.

> **État :** projet en cours. Développé avec l'aide de l'IA.

### Le launcher

- **Léger.** Pas de pub, pas de framework web. Démarrer vite est l'objectif principal.
- **Synchronisé entre les versions.** Tu règles tes touches une fois, et le launcher peut les remettre dans toutes tes installations à chaque lancement, des anciennes versions aux plus récentes. Tes autres options (FOV, échelle de l'interface, distance d'affichage...) sont appliquées à chaque nouvelle installation.
- **Les mods essentiels.** Forge, Fabric, Iris et Sodium s'installent tout seuls, et tu coches les mods que tu veux dans une liste. OptiFine doit être téléchargé sur sa page officielle à cause de sa licence : le launcher ouvre la page, détecte le fichier et s'occupe du reste.
- **Un dossier par installation**, pour ne pas mélanger les mondes, les mods et les packs de ressources.
- **Java automatique.** La bonne version est téléchargée pour chaque version du jeu.
- **Comptes Microsoft et skins.** Plusieurs comptes, et une bibliothèque pour changer de skin.

#### Télécharger

Il faut être connecté à GitHub. Dans l'onglet [**Actions**](https://github.com/Calliste-Lefebvre/pvp-client-1.8.9/actions/workflows/launcher.yml), ouvre le dernier **Launcher Windows** vert, puis télécharge **KalipsoLauncher-Windows** en bas de la page. Le zip contient un installateur et une version portable.

L'application n'est pas signée, donc Windows SmartScreen peut afficher un avertissement.

### Le mod PvP Client (Forge 1.8.9)

Compatible OptiFine (à installer séparément, sa licence interdit de l'inclure).

La version 1.7.10 a les mêmes mods sauf Old Animations, plus le plein écran sans bordure.

#### Le menu des mods

Appuie sur **Shift droit** en jeu (ou Échap > Mod Options > PvP Client > Config). Une fenêtre s'ouvre au milieu de l'écran, le jeu reste visible autour :

- à gauche, la liste des mods avec un interrupteur pour chacun ;
- à droite, les réglages du mod choisi (cases, curseurs, textes) ;
- le bouton **Déplacer les interfaces** affiche toutes les interfaces en même temps : tu les glisses à la souris, Échap pour revenir.

Les réglages sont enregistrés dans `.minecraft/config/pvpclient.json`. Dans les textes, `&` donne des couleurs (`&a` vert, `&c` rouge, `&e` jaune...).

#### Les mods

| Mod | Ce qu'il fait |
| --- | --- |
| Old Animations | blockhit 1.7, manger/boire/arc 1.7, parer en cassant un bloc, bras qui frappe en parant, sneak doux, armure rouge aux coups |
| Toggle Sprint | touche R pour courir sans tenir Ctrl, touche G pour rester accroupi (toggle sneak), réglables dans Contrôles, texte et position modifiables |
| Chat | fond du chat transparent ou opacité au choix, touche H pour le cacher ou l'afficher |
| CPS | clics par seconde (gauche et droit) |
| Reach Display | distance de ton dernier coup |
| Armor Status | durabilité de l'armure et de l'objet en main, flèches restantes avec un arc |
| Potion Effects | effets de potion et leur durée, sans ouvrir l'inventaire |
| Sidebar | déplacer ou cacher le scoreboard, cacher les chiffres rouges |
| FOV | garder le FOV dynamique au sprint sans qu'il change avec Vitesse, zoom de l'arc, FOV forcé |
| Fullbright | luminosité au maximum |
| Low Fire | feu plus bas (ou caché) quand tu brûles |

#### Jouer avec le mod (sans rien compiler)

1. Installe **Forge 1.8.9** (version 11.15.1.2318) depuis https://files.minecraftforge.net, option "Install client".
2. Récupère le fichier `pvpclient-x.y.z.jar` : sur GitHub, onglet **Actions** > dernier build vert > **mod-jar** (en bas de la page).
3. Télécharge **OptiFine 1.8.9 HD U M5** depuis https://optifine.net/downloads.
4. Mets les deux `.jar` dans `%appdata%\.minecraft\mods` (crée le dossier `mods` s'il n'existe pas).
5. Lance le launcher Minecraft avec le profil **forge 1.8.9**.

#### Modifier le code (IntelliJ)

1. Installe deux Java (https://adoptium.net/temurin/releases) : **Java 17** et **Java 8** (JDK, Windows x64, .msi).
2. Installe **IntelliJ IDEA Community**.
3. Clone ce dépôt (dans IntelliJ : *File > New > Project from Version Control*, colle l'URL GitHub).
4. Réglages importants :
   - *File > Project Structure > Project > SDK* : choisis **Java 8** ;
   - *File > Settings > Build, Execution, Deployment > Build Tools > Gradle > Gradle JVM* : choisis **Java 17**.
5. Clique sur l'icône de synchro Gradle (l'éléphant, à droite). Le premier chargement télécharge Minecraft et Forge : compte 5 à 15 minutes.
6. Pour tester : lance la configuration **Minecraft Client** en haut à droite (bouton ▶). OptiFine ne marche pas dans ce mode test, c'est normal ; teste-le dans le vrai jeu.
7. Pour créer le `.jar` : onglet Gradle > *Tasks > build > build*. Le fichier est dans `build/libs/`.

#### Où est quoi

| Fichier | Rôle |
| --- | --- |
| `src/main/java/fr/pvpclient/PvPClient.java` | démarrage du mod |
| `.../module/ModuleManager.java` | liste des mods, sauvegarde, touche Shift droit |
| `.../module/impl/` | un fichier par mod |
| `.../module/settings/` | types de réglages (case, curseur, texte, choix) |
| `.../gui/GuiModMenu.java` | le menu des mods |
| `.../gui/GuiHudEditor.java` | l'écran pour déplacer les interfaces |
| `.../mixin/` | modifications du code de Minecraft (animations, feu, scoreboard, sneak) |

---

Mod based on / Base du mod : [Forge1.8.9Template](https://github.com/nea89o/Forge1.8.9Template) (public domain / domaine public).

Unofficial project, not affiliated with Mojang or Microsoft. / Projet non officiel, sans lien avec Mojang ou Microsoft.
