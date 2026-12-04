<div align="center">

<img src="resources/icons/icon.png" alt="ROrganizer" width="128" height="128">

# ROrganizer

**Gère tes comptes Dofus Unity et Rétro au clavier. Open-source. Sans télémétrie.**

*Tu joues jusqu'à 8 comptes en parallèle ? Bascule de l'un à l'autre **d'un seul appui clavier ou souris**. Sans interagir avec Dofus, hors-ligne par défaut, sans usine à gaz.*

Site : [rorganizer.loulouw-labs.fr](https://rorganizer.loulouw-labs.fr/fr/)

[![Site](https://img.shields.io/badge/site-rorganizer.loulouw--labs.fr-97c459?labelColor=1c1c1a)](https://rorganizer.loulouw-labs.fr/fr/)
[![Version](https://img.shields.io/github/v/release/Loulouw/ROrganizer?display_name=tag&label=version&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![Téléchargements](https://img.shields.io/github/downloads/Loulouw/ROrganizer/total?label=t%C3%A9l%C3%A9chargements&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#licence)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2B%20%C2%B7%20macOS%2011%2B-0078D6)](https://github.com/Loulouw/ROrganizer/releases)
[![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)](https://www.rust-lang.org/)
[![Hors-ligne par défaut](https://img.shields.io/badge/hors--ligne-par%20d%C3%A9faut-2ea44f)](#-respect-de-ta-vie-privée)

<img src="resources/flags/fr.svg" height="16" alt="FR"> **Français** &nbsp;·&nbsp; <a href="README.en.md"><img src="resources/flags/en.svg" height="16" alt="EN"> English</a> &nbsp;·&nbsp; <a href="README.es.md"><img src="resources/flags/es.svg" height="16" alt="ES"> Español</a>

</div>

---

> ⚠️ **Attention aux contrefaçons.** ROrganizer se télécharge **uniquement**
> sur la page [Releases de ce dépôt GitHub](https://github.com/Loulouw/ROrganizer/releases),
> sous la forme d'**un seul fichier par système** : un `.exe` pour
> Windows, un `.dmg` pour macOS. Jamais dans une archive, jamais sous
> forme de script, jamais depuis un hébergeur de fichiers ou un lien
> partagé ailleurs. Tout fichier qui porte mon nom sans correspondre à
> cette description ne vient pas de moi — voir [SECURITY.md](SECURITY.md)
> pour vérifier ton téléchargement.

## Aperçu

<div align="center">
  <img src="resources/screenshots/main-dark-fr.png" alt="Aperçu de ROrganizer avec 4 comptes Dofus détectés" width="340">
</div>

## Pourquoi ROrganizer ?

Inspiré de **nAiO Organizer** — un outil que la communauté Dofus connaît
bien — mais **entièrement open-source**. Pour un outil qui écoute tes
raccourcis clavier et observe les fenêtres Dofus, c'est ce qui change
tout.

- 🔍 **Code source public**. N'importe qui peut le lire et vérifier
  qu'il n'y a aucun keylogger, aucune télémétrie, aucune connexion
  réseau cachée.
- 🔒 **Binaire vérifiable**. Chaque release est compilée par GitHub
  depuis le code public, jamais sur une machine personnelle, avec une
  attestation de provenance que tu peux contrôler en une commande.
  Personne d'autre ne peut en produire une. Voir
  [SECURITY.md](SECURITY.md).
- 🛠️ **Pérennité**. Si le projet s'arrête, n'importe qui peut le
  reprendre — ton outil ne meurt pas avec un seul mainteneur.

## ✅ Respect de ta vie privée

> **Hors-ligne par défaut · Aucune donnée collectée · Ne touche pas au jeu**

- L'app **ne se connecte à aucun serveur**, sauf si tu acceptes la
  vérification des mises à jour : une seule requête à GitHub par
  lancement, rien sur toi n'est envoyé, rien n'est téléchargé.
  Modifiable dans Réglages → À propos.
- L'app **ne touche pas à Dofus** : elle ne le lit pas, ne le modifie
  pas, ne lui envoie aucune commande de jeu. Elle se contente d'écouter
  tes raccourcis, de mettre la bonne fenêtre devant et, si tu le
  demandes, de la fermer.
- **Aucune frappe clavier n'est enregistrée**. Les raccourcis sont
  identifiés à la volée puis oubliés.
- Le seul fichier que l'app écrit, c'est **sa propre configuration**
  (tes raccourcis, ta langue, ton thème) dans le dossier AppData de
  Windows, ou `~/Library/Application Support` sur Mac.

## ⚡ Performances

<div align="center">
  <img src="resources/screenshots/perf-fr.svg" alt="Métriques de performance" width="720">
</div>

## Fonctionnalités

- 🔍 **Détection automatique** de tes comptes dès qu'ils sont lancés, que
  tu joues sur **Dofus**, **Dofus Rétro** ou **Dofus Expérimental**
- 🎯 **Un raccourci par compte** : touche du clavier ou bouton de souris
- 🔄 **Cycle entre tes comptes** avec un raccourci suivant / précédent
- ✋ **Glisse-dépose** pour ranger tes comptes dans l'ordre que tu veux
- 🌓 **Thème clair ou sombre**, en FR / EN / ES
- 📍 **Discret, où tu veux** : réduit dans la barre système ou dans la
  barre des tâches (sur Mac : la barre des menus ou le Dock), activable
  d'un clic
- 🗂️ **Barre des tâches rangée** (Windows) : un clic range les fenêtres
  Dofus dans l'ordre de tes comptes
- 👥 **Overlay des personnages** (Windows et Mac) : une petite barre
  au-dessus du jeu avec la tête de chaque perso, celui en cours surligné.
  Un clic sur une tête et tu y es ; horizontale ou verticale, tête de
  classe ou initiales, affichée avec Dofus ou en permanence, à la taille
  et à la place que tu veux
- ✖️ **Fermer un client** : clic droit sur sa tête dans l'overlay, ou,
  si tu l'actives dans les réglages, son raccourci avec Ctrl (au choix).
  Un client figé ? Recommence dans les 5 s pour forcer sa fermeture
- ⚙️ **Réglé à ta façon** : raccourcis seulement dans Dofus, fenêtre
  toujours au premier plan ou non, position retenue d'un lancement à l'autre

## Démarrage en 3 étapes

<div align="center">

| 1️⃣ &nbsp; **Télécharge** | 2️⃣ &nbsp; **Lance** | 3️⃣ &nbsp; **Configure** |
|:--|:--|:--|
| Récupère le `.exe` (Windows) ou le `.dmg` (Mac) depuis [Releases](https://github.com/Loulouw/ROrganizer/releases). Aucun installeur, aucune dépendance. | Windows : double-clique sur l'`.exe`. Mac : ouvre le `.dmg` et glisse ROrganizer dans Applications. ROrganizer détecte automatiquement tes comptes Dofus déjà lancés. | Clique sur **« définir »** à côté d'un compte, puis presse la touche ou le bouton de souris que tu veux lui attribuer. |

[![Télécharger ROrganizer](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F_T%C3%A9l%C3%A9charger_ROrganizer-97c459?style=for-the-badge&labelColor=1c1c1a)](https://github.com/Loulouw/ROrganizer/releases/latest)

</div>

Compatible Windows 10 et 11, et macOS 11 ou plus récent (Mac Apple
Silicon comme Intel).

**Sur Mac, deux autorisations au premier lancement :**

1. macOS bloque l'app, qui n'est pas signée par Apple (ça demande un
   abonnement payant). Ouvre **Réglages Système → Confidentialité et
   sécurité**, descends jusqu'au message sur ROrganizer et clique sur
   **« Ouvrir quand même »**. À refaire à chaque nouvelle version
   téléchargée.
2. ROrganizer affiche un bandeau qui demande l'autorisation
   **Accessibilité** (sur macOS 27.2, la liste s'appelle **Contrôle de
   l’appareil et accès aux données**) : sans elle, il ne voit pas les
   fenêtres Dofus et ne capte pas tes raccourcis. Clique sur **« Ouvrir
   les réglages »** puis active ROrganizer dans la liste que macOS ouvre.
   Elle est conservée d'une version à l'autre.

> 💡 **Tu préfères compiler depuis les sources ?**
> Avec le toolchain Rust `stable-x86_64-pc-windows-msvc` (via [rustup](https://rustup.rs)) :
> ```powershell
> cargo build --release
> .\target\release\rorganizer.exe
> ```
> Sur Mac, avec le toolchain `stable` et Xcode : `cargo build --release`,
> puis `./target/release/rorganizer` depuis un terminal autorisé dans
> **Accessibilité** (**Contrôle de l’appareil et accès aux données** sur
> macOS 27.2).

## FAQ

**Faut-il configurer chaque compte un par un ?**
Non. ROrganizer **détecte automatiquement** tous tes comptes Dofus
dès qu'ils sont lancés, sur le client classique comme sur **Dofus
Rétro** et **Dofus Expérimental**. Tu n'as qu'à leur attribuer un
raccourci en cliquant sur « définir » à côté de chacun — et c'est
mémorisé. Les comptes Rétro s'affichent sans icône de classe : leur
fenêtre ne l'indique pas.

**Ça consomme quoi quand je joue ?**
Très peu : **~75 Mo de RAM sous Windows, ~30 Mo sur Mac, et 0 % de CPU
au repos**. L'app reste silencieuse en arrière-plan jusqu'à ce que tu
presses un de tes raccourcis.

**Est-ce que je risque de me faire bannir ?**
ROrganizer **n'interagit pas avec Dofus**. Il ne lit pas le jeu, ne
le modifie pas, ne lui envoie aucune commande de jeu. Il se contente
de faire passer une fenêtre devant — exactement comme `Alt+Tab` sous
Windows ou `Cmd+Tab` sur Mac — et de la fermer quand tu le demandes,
comme `Alt+F4` ou `Cmd+Q`, en forçant si le client est figé. Cela dit,
l'utilisation d'outils tiers reste à tes risques au regard des
conditions générales d'utilisation d'Ankama.

**Mes raccourcis marchent-ils pendant que je suis en jeu ?**
Oui. Les raccourcis sont écoutés **au niveau global du système**,
donc ils fonctionnent peu importe la fenêtre au premier plan
(Dofus, navigateur, autre app…). Si tu préfères qu'ils ne marchent que
dans Dofus, coche l'option dans les réglages (la roue crantée). Sous
Windows, une nuance : si Dofus tourne en **administrateur**, lance
ROrganizer également en administrateur.

**Windows affiche un avertissement bleu au premier lancement, c'est normal ?**
Oui. ROrganizer n'est pas signé avec un **certificat code-signing**
(qui coûte ~300 €/an et n'est pas justifiable pour un projet
open-source gratuit). Windows SmartScreen affiche donc une alerte
par précaution sur tout exécutable peu connu. Clique sur
**« Informations complémentaires »** puis **« Exécuter quand même »**.
Pour vérifier que tu as bien le bon binaire, la marche à suivre est
détaillée dans [SECURITY.md](SECURITY.md) : comparaison du **SHA256**
affiché par GitHub sur la page de la release, et **attestation de
provenance** vérifiable en une commande à partir de la 1.3.0.

**Sur Mac, macOS refuse d'ouvrir l'app, c'est normal ?**
Oui. ROrganizer n'est pas signé par Apple, ce qui demande un abonnement
développeur payant. Au premier lancement de chaque version
téléchargée, ouvre **Réglages Système → Confidentialité et sécurité**,
descends jusqu'au message sur ROrganizer et clique sur **« Ouvrir quand
même »**. ROrganizer demande ensuite l'autorisation **Accessibilité**
(sur macOS 27.2 : **Contrôle de l’appareil et accès aux données**) :
c'est elle qui lui permet de voir les fenêtres Dofus, d'écouter tes
raccourcis et de mettre la bonne fenêtre devant. Tu l'accordes une
fois, elle reste valable pour les versions suivantes.

**Mon antivirus détecte un « trojan », l'app est-elle dangereuse ?**
Non, c'est un **faux positif**. Pour déclencher tes raccourcis même
quand Dofus est au premier plan, ROrganizer doit écouter le clavier et
la souris au niveau global de Windows, puis faire passer une fenêtre
devant. Un antivirus qui juge un programme sur sa forme, sans lire son
code, ne peut pas distinguer ce mécanisme de celui d'un logiciel
espion. Le nom affiché (souvent `Wacatac`) est une étiquette générique
attribuée automatiquement, pas l'identification d'un virus connu.

Ce que tu peux vérifier toi-même : le code source est public,
**aucune frappe clavier n'est enregistrée** et l'app **ne se connecte
à aucun serveur** (hormis GitHub, si tu as accepté la vérification des
mises à jour) — constatable dans le Moniteur de ressources
Windows. Chaque faux positif est signalé à Microsoft à la publication
d'une release, mais la correction met quelques jours à se propager. En
attendant, tu peux ajouter l'`.exe` en exclusion dans ton antivirus,
après avoir vérifié son SHA256.

**Comment je désinstalle l'application ?**
Sous Windows, supprime simplement l'`.exe`. Tes préférences sont
stockées dans `%APPDATA%\rorganizer\` — tu peux supprimer ce dossier
pour un nettoyage complet. **Aucun registre Windows modifié, aucun
service installé.** Sur Mac, mets ROrganizer à la corbeille depuis
Applications, puis supprime `~/Library/Application Support/rorganizer/`
si tu veux effacer tes préférences.

## Disclaimer

Outil tiers non affilié à Ankama Games ni au jeu Dofus. À utiliser à
tes risques et à consulter conformément aux conditions générales
d'utilisation de Dofus.

Certaines illustrations affichées dans l'application sont la propriété
d'Ankama Studio. **Dofus** et les visuels associés sont des marques
d'Ankama — tous droits réservés. Elles sont utilisées ici à des fins
purement illustratives et non commerciales.

## Licence

Distribué sous double licence, au choix :

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-APACHE)

Toute contribution est implicitement couverte par cette double
licence, sauf mention contraire.
