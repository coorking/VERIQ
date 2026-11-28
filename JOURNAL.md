# JOURNAL - Veriq

Derniere mise a jour : 28 novembre 2026

## Le projet
Veriq (ancien nom : Sceau) est le "cadenas des personnes". Avec l'IA, on peut cloner une voix ou un visage. Veriq prouve en un geste que la personne en face est la vraie. La cle secrete reste dans le telephone. Celui qui verifie n'installe rien : il recoit un lien. Gratuit pour les particuliers, payant pour les organisations.

## Decisions techniques
- Rust pour tout ce qui compte (cle, signature, verification, format des liens et codes, QR code), avec RustCrypto (courbe P-256). Jamais de cryptographie maison.
- v0 : coeur Rust compile en WebAssembly (wasm-bindgen). Ecran en HTML/CSS simples, minimum de JavaScript.
- Hebergement statique gratuit en HTTPS, sans carte bancaire (GitHub Pages).
- Les infos echangees (defi, reponse, cle publique) passent dans le lien apres le #, rien ne passe par un serveur.
- Cle secrete stockee en texte dans le navigateur (localStorage), version de test sans protection materielle. Une cle non exportable WebCrypto n'est pas faisable simplement depuis Rust ; la vraie protection viendra avec les passkeys.
- Signature : ECDSA P-256 avec SHA-256. Signature de 64 octets en hexadecimal (128 caracteres). Cle publique : 65 octets, format non compresse (130 caracteres hexadecimaux).
- Interface entierement en francais.
- Plus tard : serveur Axum, app Android reutilisant le coeur Rust, passkeys et Android Keystore.

## Protocole defi / reponse (etape 5)
- Defi : 16 octets aleatoires (32 caracteres hexadecimaux). Lien de demande : https://coorking.github.io/VERIQ/#d=<defi>
- Texte signe : "veriq-defi-v1:" suivi du defi en minuscules (le prefixe empeche qu'une signature serve ailleurs).
- Code de reponse : defi-clepublique-signature (trois blocs en hexadecimal separes par des tirets). Lien de reponse : .../#r=<code>
- Verification en Rust (verifier_reponse) : format, cle publique valide, signature valide.
- Cote JavaScript : une demande n'est valable qu'une seule fois. Duree de validite : 24 heures (etait 1 heure jusqu'a l'etape 7, passee a 24 h a l'etape 8 pour correspondre a la mesure). Les demandes sont memorisees dans le navigateur de celui qui verifie (localStorage, cle veriq_defis). Une reponse ouverte dans un autre navigateur donne un avertissement (signature correcte mais demande inconnue, perimee ou deja utilisee).

## Appairage des proches (etape 6)
- Lien d'appairage : https://coorking.github.io/VERIQ/#a=<cle publique en hexadecimal, 130 caracteres>. Le QR code contient ce lien ; on le scanne avec l'appareil photo normal du telephone (pas de lecture camera dans la page, ca marche sur Android et iPhone).
- Le QR est fabrique en Rust (bibliotheque qrcode 0.14.1, sortie SVG, niveau de correction M) et affiche dans la page comme une image.
- valider_cle_publique (Rust) verifie que la cle est un vrai point de la courbe P-256 (65 octets, format non compresse).
- Ecran "Ajouter un proche" : montre l'empreinte de la cle scannee. La personne en face doit lire la meme empreinte sur son telephone (protection contre un QR remplace). On saisit son prenom, puis Ajouter.
- Proches memorises dans le navigateur (localStorage, cle veriq_proches) : cle publique vers {nom, date}. Refus si c'est sa propre cle, avertissement si deja present, erreur si le lien est abime.
- Resultat d'une verification : si la cle de la reponse est dans les proches, l'ecran affiche "C'est bien <prenom>" ; sinon "Preuve recue" avec l'empreinte et l'avertissement que la cle n'est pas dans les proches.
- Bouton "Copier mon lien d'appairage" : sert aux tests sur PC et a l'envoi a distance (moins sur que le face a face ; l'empreinte a comparer a voix haute compense).
- L'appairage est a sens unique par scan. Pour que deux personnes se reconnaissent, chacune scanne le QR de l'autre.

## Suivi du test (etape 8)
- Etape 7 (page installable sur le telephone, icone) volontairement sautee : pas necessaire pour tester des liens. A faire apres les resultats.
- Champ "Pour qui ?" avant chaque demande (prenom du testeur, pense-bete, reste sur l'appareil). Chaque demande est enregistree dans le suivi (localStorage, cle veriq_suivi) avec : id (le defi), prenom, heure d'envoi, heure de reponse.
- Quand une reponse valide est ouverte dans le navigateur qui a cree la demande, l'heure de reponse est enregistree.
- Section "Suivi du test" (repliable sous "Verifier quelqu'un") : liste (en attente / repondu en X min / pas de reponse en 24 h), resume (envoyees, comptees, reponses en 24 h, en cours, taux), verdict (au-dessus de 30 % : ca decolle ; sous 10 % : changer la mecanique ; entre les deux : zone grise ; "resultat provisoire" sous 20 demandes comptees), boutons Copier le resume et Effacer le suivi.
- Taux = reponses recues en 24 h / demandes comptees (celles qui ont recu une reponse en 24 h ou dont les 24 h sont ecoulees). Les demandes encore en cours ne sont pas comptees.
- Message WhatsApp type integre : presente Veriq en une phrase (gratuit, 20 secondes, rien a installer) et explique les trois gestes (ouvrir le lien, creer son Veriq, appuyer sur "Je prouve que c'est moi", renvoyer la reponse).
- Limite de la mesure : on compte les gens qui renvoient une reponse. Quelqu'un qui cree un Veriq sans repondre n'est pas compte, donc le taux peut etre un peu sous-estime. A completer en interrogeant les non-repondants.

## Protocole du test (20 a 30 personnes)
- Un seul appareil et un seul navigateur du debut a la fin : creer les demandes et ouvrir les reponses au meme endroit (de preference le PC avec WhatsApp Web, ou tout sur le telephone dans le meme navigateur).
- Choisir 20 a 30 personnes qui ne connaissent pas Veriq (amis, famille eloignee, collegues, voisins). Envoyer a chacun individuellement, pas dans un groupe.
- Noter le prenom dans "Pour qui ?" avant chaque envoi.
- Ne pas aider les testeurs, sinon on mesure l'aide et pas Veriq. Noter les questions qu'ils posent.
- Ouvrir chaque reponse recue pour qu'elle soit comptee.
- A la fin des 24 h : lire le suivi (30 % ou plus : ca decolle ; moins de 10 % : changer la mecanique).
- Ecrire a 5 non-repondants : "Tu as ouvert le lien ? Qu'est-ce qui t'a arrete ?" et noter les raisons.
- Envoyer le resume copie et les raisons dans la conversation suivante pour decider de la suite.

## Versions figees (Cargo.toml)
wasm-bindgen =0.2.125, p256 =0.13.2 (features ecdsa, std), sha2 =0.10.8, rand_core =0.6.4 (getrandom), getrandom =0.2.17 (js), qrcode =0.14.1 (sans les fonctions par defaut, feature svg).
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
- src\lib.rs : coeur Rust. Fonctions exposees : creer_cle, cle_publique, valider_cle_publique, empreinte, qr_svg, signer, verifier, nouveau_defi, repondre_defi, verifier_reponse (renvoie un objet ReponseVerifiee : nonce, empreinte, cle_publique)
- index.html : quatre ecrans selon le lien. Accueil (creer mon Veriq, empreinte, Mes proches avec QR et liste, Verifier quelqu'un avec "Pour qui ?", Suivi du test, atelier de signature repliable, supprimer), ecran "On te demande une preuve" (#d=), ecran "Reponse recue" (#r=), ecran "Ajouter un proche" (#a=). Les accents sont ecrits en entites HTML ou en \u pour eviter les problemes de collage dans PowerShell.
- construire.bat : compile Rust en WebAssembly dans le dossier pkg
- JOURNAL.md, .gitignore (ignore target/)
- Le dossier pkg est envoye en ligne : c'est lui que le site utilise.
- L'etape 8 n'a modifie que index.html (pas de compilation necessaire).

## Commandes
- Compiler : .\construire.bat
- Tester en local : miniserve . --index index.html -p 8080 puis http://localhost:8080 (Ctrl + C pour arreter). Les lignes "favicon.ico could not be found" sont sans gravite (pas encore d'icone).
- Mettre en ligne : git add . puis git commit -m "message" puis git push (site a jour en 1 a 2 minutes)
- IMPORTANT : apres tout changement du code Rust, lancer .\construire.bat AVANT git push, sinon l'ancien pkg reste en ligne.
- Si l'ecran reste vide (titre sans bouton) : le dossier pkg ne contient pas les nouvelles fonctions. Verifier avec Select-String -Path src\lib.rs -Pattern "pub fn nom_de_la_fonction" puis Select-String -Path pkg\veriq.js -Pattern "export function nom_de_la_fonction". Si le premier est vide, recoller src\lib.rs en entier. Ensuite compiler, et recharger avec Ctrl + F5 ou en fenetre privee.
- Pour coller un gros bloc dans PowerShell : attendre que l'invite revienne sans ">>" au debut des lignes.
- Pour tester avec deux "personnes" sur le PC : une fenetre normale (F1) et une fenetre de navigation privee (F2), qui ont chacune leur stockage.

## Fait
- Etape 1 : Rust installe, "Bonjour Veriq" compile en WebAssembly et affiche dans le navigateur.
- Etape 2 : projet sur GitHub, site en ligne en HTTPS avec GitHub Pages.
- Etape 3 : creation d'une vraie cle P-256 en Rust, stockee dans le navigateur, empreinte affichee.
- Etape 4 : signer un message (ECDSA P-256) et verifier une signature.
- Etape 5 : demande de preuve par lien, reponse signee par lien, verification en Rust, usage unique, partage par WhatsApp.
- Etape 6 : appairage par QR, liste des proches avec prenoms, "C'est bien <prenom>" dans le resultat d'une verification. Teste : ajout, doublon, lien abime, propre cle, retrait, avec deux fenetres sur PC puis QR scanne avec un telephone.
- Etape 8 (code livre, a confirmer) : index.html mis a jour avec le suivi du test, l'expiration a 24 h et le message WhatsApp type. A CONFIRMER : test local du suivi (demande, reponse, taux, copier le resume, effacer) et mise en ligne (git push, "Suivi du test" visible sur le site).

## Reste
- Confirmer l'etape 8 (test local puis mise en ligne), effacer le suivi, puis lancer le vrai test avec 20 a 30 personnes selon le protocole ci-dessus. Revenir avec le resume copie et les raisons des non-repondants.
- Etape 7 (apres les resultats) : page installable sur le telephone (manifeste, icone, ajout a l'ecran d'accueil), vraie icone (supprime l'erreur favicon), ecran d'accueil plus simple pour les nouveaux.
- Selon les resultats : si 30 % ou plus, app Android (meme coeur Rust), cercle de proches, recuperation de cle par 3 proches sur 5, approbation a deux, signature de publications, mode hors ligne, organisations et agents IA. Si moins de 10 %, changer la mecanique (comprendre les blocages avant de coder).
- Chiffre a mesurer : part des gens qui recoivent un lien de verification et creent leur Veriq (et repondent) en 24 h (au-dessus de 30 %, ca decolle ; sous 10 %, on change la mecanique).
- Limites connues de la v0 : cle secrete en texte dans le navigateur ; si le navigateur est vide, le Veriq est perdu ; la reponse doit s'ouvrir dans le meme navigateur que celui qui a cree la demande ; le navigateur ouvert par l'appareil photo ou par WhatsApp peut ne pas etre celui ou le Veriq a ete cree : utiliser le meme navigateur partout ; la mesure du test sous-estime un peu le taux (creation sans reponse non comptee).

## Regles de travail
- Etapes courtes : fichiers complets, nom, emplacement, commande exacte, resultat attendu.
- Claude prend les decisions techniques. Je confirme avant de passer a l'etape suivante.
- Erreur : je colle le message complet ; explication en 2 lignes + fichier corrige en entier.
- Versions exactes dans Cargo.toml, documentation recente verifiee avant d'ecrire le code.
- A la fin de chaque seance, Claude met a jour ce fichier, que je recolle au debut de la conversation suivante.