# PocketPharma : illustrations Midjourney (2026-12-26)

Mode Relax, v7, --ar 1:1 (header --ar 2:1). Images brutes dans raw/ (nom__job8_index.png). Seed non exposé par l'interface web.
Préfixe commun : "soft flat editorial illustration, gouache paper texture, ..." ; suffixe : "palette of deep teal green, mint, cream and a touch of coral, simple shapes, plain light cream background, no text, no letters, no logo --ar 1:1 --v 7".

## Images retenues (job id : index)
Vignettes empty/onboard : empty-cabinet 85c0478e-2037-4241-9995-16138c7e2d83:1 ; empty-treatments c3dbaca2-d81a-4805-8570-d8a644181dd3:1 ; empty-today 26cf69f3-34b7-4287-8fbd-294bfb414c8f:1 (horloge sans chiffres, 2e essai) ; empty-household 077293b5-0f5b-42b2-bb7a-0a57ec64ce20:2 ; empty-caregivers 335a5184-81bd-4ede-9124-345b9fabea63:3 ; empty-alerts 1a5969d1-3d86-49cc-8479-1c2f72023787:3 ; onboard-welcome 4eb629fb-def1-46b2-98a6-3bc6871a797e:2 ; onboard-household 0a30f090-e6fc-477e-ac63-43cf66afd6bb:1 ; onboard-privacy 5cbd3ff9-6f3e-424a-8d04-42f4d78f517e:1 ; onboard-scan 594fbbaa-a0ec-4b53-a59f-a32059e943ec:1 ; play-header 09e25833-ea62-499b-a1bb-acacfb417527:1 (--ar 2:1, 1536x768 recadré en 1024x500, scène à droite, gauche libre pour le titre).
Formes : tablet 070aa900:1 ; capsule 6eda60b8-a34d-4186-90d4-57cb03471db4:1 ; syrup e21027a4-9d95-4b76-9299-a9a43f2a5846:0 ; drops 432accf6-52e6-4abf-b7e5-f77d6fe6b65c:2 ; sachet f414ef6b-9166-40b1-a992-f9dd2d411dba:0 ; spray 9dacb172-282e-4ff3-9086-0dee4af18287:2 ; cream 6de1e42d-30a5-40f8-8041-cb13cacfe6cf:2 ; ointment 586da1d7-ba43-4cc7-8396-5c49719120f4:2 ; gel 9bed4388-085c-4d2b-b8cf-397d04aa0c19:0 ; lozenge f063e39f-c640-4eac-831b-99accfbcc51f:1 ; patch 73ccf4fa-4b09-4ad8-a110-57c6886e35c5:1 ; eyedrops 0a75076a-befc-445c-a6f1-14379506972c:2 ; suppository 45b6dabc-9dc0-4b48-9da5-8a9dc5113c50:2 ; injection 3e05bb6a-1f03-4312-8fe5-91fc1df758c9:3 ; inhaler 53737936-676f-4f80-9c34-d601a56074cb:1 ; other b0c9009e-8151-4c14-953a-bb5bce0dcb88:0.
(ids 070aa900 et autres abrégés : les ids complets sont dans le nom des fichiers raw/ et dans l'historique Midjourney.)

## Prompts
Forme : "soft flat editorial illustration, gouache paper texture, a single <objet>, unlabeled, centered isolated object, plain (flat) light cream background, generous margin, palette of deep teal green, mint, cream and a touch of coral, simple shapes, no text, no letters, no logo --ar 1:1 --v 7". Objets : round tablet with score line / two-tone capsule / glass syrup bottle + measuring cup / dropper bottle + drop / powder sachet / nasal spray / cream tube / ointment jar / gel pump / lozenge in wax paper / skin patch / eye drop bottle / torpedo suppositories on blister / pen injector with capped needle / asthma inhaler / zipped pouch with leaf (+ --no cross, plus sign).
Scènes : même préfixe/suffixe ; sujets : armoire ouverte vide + plante ; presse-papiers vierge + pilulier ; horloge sans chiffres, assiette vide, verre ; maison + cadre rond vide ; deux silhouettes + chaise vide avec plaid ; bouclier à coche + chat endormi ; personne tenant une boîte avec une pousse ; famille assise dans une armoire-maison ; téléphone + cadenas + maison ; main + téléphone + boîte avec cadres de scan ; bannière 2:1 armoire/plante/calendrier/théière à droite.

## Notes de qualité
- Aucune image ne contient de texte lisible. Retouches : empty-today (2e tour) pour supprimer les chiffres du cadran ; other régénéré sans croix (la croix rouge est un emblème protégé).
- Formes : le détourage automatique laissait des bords parasites (fonds papier texturés) ; on livre donc les 256 px AVEC fond crème uni (pas de transparence). form-injection : aiguille non visible mais le corps ressemble à un stylo/inhalateur, à vérifier à 96 px ; form-inhaler et form-suppository sont des approximations (Midjourney dessine mal ces objets). form-tablet a un fond vert pâle, form-gel/other fonds crème/beige légèrement différents.
- Seed : non exposé par l'interface web.

## Licence
Compte Midjourney : plan Pro (60 $/mois, facturé au mois). Les conditions Midjourney donnent aux abonnés payants la propriété des images générées, usage commercial inclus ; le plan Pro dépasse l'exigence pour les entreprises. À conserver : les images générées en Relax relèvent de la même licence (non revérifié dans le texte des CGU en ligne).

Confirmation du propriétaire (2026-12-26) : l'usage commercial des images Midjourney est autorisé (compte au plan Pro).

## Intégration dans l'app (1.1.0)
- `crates/pp-ui/assets/art/` (WebP, 112 Ko en tout) : formes recadrées automatiquement sur l'objet puis réduites à 192 px ; scènes à 320 px.
- Comparaison à 96 px avec les pictogrammes SVG, forme par forme : l'illustration est gardée pour comprimé, gélule, sirop, gouttes, collyre, sachet, spray, crème, pommade, gel, patch, inhalateur (lisible une fois recadré) et « autre ».
- Pictogramme SVG gardé pour suppositoire et injection (images ambiguës : on dirait des gélules sous blister et un tube), et pour la pastille : l'image ressemble à un bonbon emballé, ce qu'un médicament ne doit jamais évoquer pour un enfant.
- Scènes utilisées : onboard-welcome, onboard-privacy, empty-cabinet, empty-treatments, empty-today, empty-household, empty-caregivers, empty-alerts.
- Écartées : onboard-scan (la main glisse le téléphone dans la boîte comme une carte, le geste du scan n'est pas compris) et onboard-household (foule de neuf personnes, trop chargée à petite taille).
- Thème sombre : les images gardent leur fond crème dans un cadre arrondi, légèrement assombri (`brightness(0.9)`).
