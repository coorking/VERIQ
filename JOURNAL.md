# JOURNAL - Veriq

Derniere mise a jour : 27 novembre 2026

## Le projet
Veriq (ancien nom : Sceau) est le "cadenas des personnes". Avec l'IA, on peut cloner une voix ou un visage. Veriq prouve en un geste que la personne en face est la vraie. La cle secrete reste dans le telephone. Celui qui verifie n'installe rien : il recoit un lien. Gratuit pour les particuliers, payant pour les organisations.

## Decisions techniques
- Rust pour tout ce qui compte (cle, signature, verification, format des liens et codes), avec RustCrypto (courbe P-256). Jamais de cryptographie maison.
- v0 : coeur Rust compile en WebAssembly (wasm-bindgen). Ecran en HTML/CSS simples, minimum de JavaScript.
- Hebergement statique gratuit en HTTPS, sans carte bancaire (GitHub Pages).
- Les infos echangees (defi, reponse, cle publique) passent dans le lien apres le #, rien ne passe par un serveur.
- Cle stockee dans le navigateur (version de test). Cle non exportable WebCrypto si faisable simplement depuis Rust.
- Interface entierement en francais.
- Plus tard : serveur Axum, app Android reutilisant le coeur Rust, passkeys et Android Keystore.

## Mon poste (Windows)
- Rust 1.100.0, VS Code, cible wasm32-unknown-unknown, Git
- wasm-bindgen-cli 0.2.125 (meme numero que la bibliotheque dans Cargo.toml)
- miniserve 0.35.0 (serveur local)
- Dossier du projet : C:\Users\Hp\Documents\veriq

## En ligne
- Depot GitHub : https://github.com/coorking/VERIQ (public, nom en MAJUSCULES)
- Site : https://coorking.github.io/VERIQ/ (GitHub Pages, branche main, dossier racine)

## Fichiers du projet
Cargo.toml, src\lib.rs, index.html, construire.bat, JOURNAL.md, .gitignore (ignore target/). Le dossier pkg est envoye en ligne : c'est lui que le site utilise.

## Commandes
- Compiler : .\construire.bat
- Tester en local : miniserve . --index index.html -p 8080 puis http://localhost:8080 (Ctrl + C pour arreter)
- Mettre en ligne apres un changement : git add . puis git commit -m "message" puis git push (le site se met a jour en 1 a 2 minutes)

## Fait
- Etape 1 : Rust installe, "Bonjour Veriq" compile en WebAssembly et affiche dans le navigateur.
- Etape 2 : projet envoye sur GitHub, site en ligne en HTTPS avec GitHub Pages.

## Reste
- Etape 3 : creation de la cle P-256 en Rust, stockee dans le navigateur, affichage de l'empreinte de la cle publique.
- Ensuite : signature par un appui, verification, defi/reponse dans le lien (#), appairage par QR, test avec 20 a 30 personnes.
- Chiffre a mesurer : part des gens qui recoivent un lien de verification et creent leur Veriq en 24 h (au-dessus de 30 %, ca decolle ; sous 10 %, on change la mecanique).

## Regles de travail
- Etapes courtes : fichiers complets, nom, emplacement, commande exacte, resultat attendu.
- Claude prend les decisions techniques. Je confirme avant de passer a l'etape suivante.
- Erreur : je colle le message complet ; explication en 2 lignes + fichier corrige en entier.
- Versions exactes dans Cargo.toml, documentation recente verifiee avant d'ecrire le code.
- A la fin de chaque seance, Claude met a jour ce fichier, que je recolle au debut de la conversation suivante.