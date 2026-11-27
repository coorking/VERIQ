# JOURNAL - Veriq

Derniere mise a jour : 27 novembre 2026

## Le projet
Veriq (ancien nom : Sceau) est le "cadenas des personnes". Avec l'IA, on peut cloner une voix ou un visage. Veriq prouve en un geste que la personne en face est la vraie. La cle secrete reste dans le telephone. Celui qui verifie n'installe rien : il recoit un lien. Gratuit pour les particuliers, payant pour les organisations.

## Decisions techniques
- Rust pour tout ce qui compte (cle, signature, verification, format des liens et codes), avec RustCrypto (courbe P-256). Jamais de cryptographie maison.
- v0 : coeur Rust compile en WebAssembly (wasm-bindgen). Ecran en HTML/CSS simples, minimum de JavaScript.
- Hebergement statique gratuit en HTTPS, sans carte bancaire (GitHub Pages).
- Les infos echangees (defi, reponse, cle publique) passent dans le lien apres le #, rien ne passe par un serveur.
- Cle secrete stockee en texte dans le navigateur (localStorage), version de test sans protection materielle. Une cle non exportable WebCrypto n'est pas faisable simplement depuis Rust ; la vraie protection viendra avec les passkeys.
- Signature : ECDSA P-256 avec SHA-256. Signature de 64 octets, affichee en hexadecimal (128 caracteres). Cle publique : 65 octets, format non compresse (130 caracteres hexadecimaux).
- Interface entierement en francais.
- Plus tard : serveur Axum, app Android reutilisant le coeur Rust, passkeys et Android Keystore.

## Versions figees (Cargo.toml)
wasm-bindgen =0.2.125, p256 =0.13.2 (features ecdsa, std), sha2 =0.10.8, rand_core =0.6.4 (getrandom), getrandom =0.2.17 (js).
L'outil wasm-bindgen-cli doit avoir le meme numero que la bibliotheque wasm-bindgen (0.2.125).

## Mon poste (Windows)
- Rust 1.100.0, VS Code, Git, cible wasm32-unknown-unknown
- wasm-bindgen-cli 0.2.125, miniserve 0.35.0 (serveur local)
- Dossier du projet : C:\Users\Hp\Documents\veriq

## En ligne
- Depot GitHub : https://github.com/coorking/VERIQ (public, nom en MAJUSCULES)
- Site : https://coorking.github.io/VERIQ/ (GitHub Pages, branche main, dossier racine)

## Fichiers du projet
- Cargo.toml : dependances et versions figees
- src\lib.rs : coeur Rust. Fonctions exposees : creer_cle() (cle secrete en hexadecimal), cle_publique(cle_secrete), empreinte(cle_pub) (SHA-256, 10 octets, 5 groupes de 4 caracteres), signer(cle_secrete, message) (signature en hexadecimal), verifier(cle_pub, message, signature_hex) (vrai ou faux)
- index.html : ecran en francais (creer mon Veriq, empreinte, cle publique, signer un message, verifier une signature, supprimer) et petit JavaScript qui relie l'ecran au coeur Rust. Les accents sont ecrits en entites HTML ou en \u pour eviter les problemes de collage dans PowerShell.
- construire.bat : compile Rust en WebAssembly dans le dossier pkg
- JOURNAL.md, .gitignore (ignore target/)
- Le dossier pkg est envoye en ligne : c'est lui que le site utilise.

## Commandes
- Compiler : .\construire.bat
- Tester en local : miniserve . --index index.html -p 8080 puis http://localhost:8080 (Ctrl + C pour arreter)
- Mettre en ligne : git add . puis git commit -m "message" puis git push (site a jour en 1 a 2 minutes)
- IMPORTANT : apres tout changement du code Rust, lancer .\construire.bat AVANT git push, sinon l'ancien pkg reste en ligne.
- Si l'ecran n'est pas a jour : Ctrl + F5, ou fenetre de navigation privee. Verifier avec Select-String que les fichiers locaux contiennent bien le nouveau code.

## Fait
- Etape 1 : Rust installe, "Bonjour Veriq" compile en WebAssembly et affiche dans le navigateur.
- Etape 2 : projet sur GitHub, site en ligne en HTTPS avec GitHub Pages.
- Etape 3 : creation d'une vraie cle P-256 en Rust, stockee dans le navigateur, empreinte affichee.
- Etape 4 : signer un message (ECDSA P-256) et verifier une signature. Teste : signature valide, puis fausse si une lettre du message change.

## Reste
- Etape 5 : defi et reponse dans un lien (apres le #) partage par WhatsApp. Celui qui verifie recoit un lien sans rien installer ; la personne signe le defi d'un appui ; la reponse revient par un lien.
- Ensuite : appairage des proches par QR en face a face, installation sur le telephone (page installable), test avec 20 a 30 personnes.
- Chiffre a mesurer : part des gens qui recoivent un lien de verification et creent leur Veriq en 24 h (au-dessus de 30 %, ca decolle ; sous 10 %, on change la mecanique).

## Regles de travail
- Etapes courtes : fichiers complets, nom, emplacement, commande exacte, resultat attendu.
- Claude prend les decisions techniques. Je confirme avant de passer a l'etape suivante.
- Erreur : je colle le message complet ; explication en 2 lignes + fichier corrige en entier.
- Versions exactes dans Cargo.toml, documentation recente verifiee avant d'ecrire le code.
- A la fin de chaque seance, Claude met a jour ce fichier, que je recolle au debut de la conversation suivante.