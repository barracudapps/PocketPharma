# PocketPharma : sources en ligne, formats de codes, QR et données ouvertes

Recherche du 2026-12-26 (toutes les consultations datent de ce jour). Recherche seule : aucun dépôt modifié, aucun crawler construit, aucune protection contournée. Destinataire : l'agent Opus qui implémentera.

Conventions de lecture :
- **Ouvert** = page réellement lue avec WebFetch (ou PDF téléchargé par WebFetch puis converti en texte). **Résumé de recherche** = vu seulement dans un résultat de WebSearch, page non ouverte : à revérifier avant usage.
- WebFetch résume la page avec une IA : les citations sont courtes et à revérifier avant tout usage juridique.
- « non trouvé » = absent de ce qui a été lu. « inaccessible » = 403, timeout, 404, anti-bot ou DNS ; rien n'a été contourné.
- Les tableaux de la section 1 viennent de 4 sous-agents de recherche (BE+LU, FR+ES, DE+NL, IT+PT) briefés avec les mêmes règles ; leurs rapports sont repris ici sans autre vérification (voir « Limites »).

## 0. Résumé exécutif

1. **Ne rien embarquer venant des pharmacies en ligne.** Aucune ne donne de licence de réutilisation ; toutes réservent leurs droits ou interdisent la copie sans écrit (Shop Apotheke et Promofarma et les CGU Shopify citent même l'extraction/le scraping). Les codes y sont du reste rares (PZN en Allemagne, CNK chez 2 sites belges, minsan chez 1 site italien, EAN parapharmacie chez 1 site français) et parfois faux (voir Aponeo, section 1). Verdict global : (c) pour la donnée, (b) pour un lien profond « chercher ce code sur… » seulement là où l'URL est vérifiée.
2. **Le parseur actuel rate deux formats réels** : (a) le DataMatrix allemand IFA/ASC `[)>` RS `06` GS `9N…` (renvoyé en `raw_text`), et (b) l'**AI 716** (AIC italien) du DataMatrix italien obligatoire depuis le 2025-02-09, que `apply()` ignore alors que `pharmacy.rs` sait déjà chercher par `national_code`. Il manque aussi AI 715 et 717, et la conversion **Code 32** (base 32) des vieux bollini italiens.
3. **Réponse à la question ouverte de `catalogue.md` (Italie)** : oui, une clé AIC 9 chiffres complétée à 14 par des zéros correspond à la donnée AIFA (l'AIC officiel a 9 chiffres, commence par 0, dernier chiffre = clé de contrôle). Mais le Code 39 du bollino n'est pas toujours lu comme 9 chiffres : le « Code 32 » encode l'AIC en 6 caractères base 32. Le DataMatrix italien donne l'AIC explicitement (AI 716) et le GTIN réel (non présent dans les données AIFA).
4. **Sources ouvertes utilisables à court terme** : fichiers BDPM supplémentaires déjà sous Licence Ouverte (`CIS_CIP_Dispo_Spec` = ruptures, `CIS_MITM`, `CIS_InfoImportantes`) ; AEMPS CIMA `psuministro` (problèmes d'approvisionnement par CN, JSON) ; prix et statut dans SAM v2 (déjà sous licence acceptée). Rien d'ouvert avec PZN (Allemagne), CNP (Portugal) ni ZI/HPK (Pays-Bas).
5. **Hypothèse du brief à corriger pour la Belgique** : d'après une feuille de route GS1 Belgilux d'avril 2017 (ouverte), le CNK ne devait plus figurer en code-barres à partir du 2019-02-09, remplacé par un GS1 DataMatrix avec GTIN. À vérifier avec des boîtes belges récentes avant d'en faire un fait (voir 2.7).

## 1. Pharmacies en ligne (Q1)

Rappel juridique. Directive 96/9/CE : le producteur d'une base de données qui a fait un investissement substantiel pour la constituer, la vérifier ou la présenter a un droit *sui generis* d'interdire l'extraction et/ou la réutilisation de la totalité ou d'une partie **substantielle** (évaluée quantitativement ou qualitativement), ainsi que l'extraction/réutilisation répétée et systématique de parties non substantielles qui, par leur effet cumulé, reviennent à une partie substantielle. Le droit protège l'investissement, pas les faits : un code isolé n'est pas protégé, un catalogue aspiré l'est. Les CGU de plusieurs sites ajoutent une interdiction contractuelle. Cet énoncé de la directive est de la connaissance générale, non vérifié sur une page ouverte pendant cette recherche. Pour un code EAN/PZN que l'utilisateur a lui-même scanné, l'app peut en revanche ouvrir un lien vers le site.

**Conclusion à appliquer : l'app ne doit pas embarquer ni aspirer de données issues de ces sites, sauf autorisation écrite d'un éditeur.** Aucun des sites n'a de flux produits public ni d'API publique ; seuls des programmes d'affiliation (Awin chez Promofarma, Shop Apotheke, Atida) et un programme marketplace pour vendeurs (Farmaline) ont été vus, sans flux public.

Barème des verdicts : **(a)** réutilisation autorisée (aucun site) ; **(b)** lien profond que l'utilisateur ouvre lui-même ; **(c)** à ne pas utiliser (aucune donnée, aucun appel automatique). Pour tous, un humain qui ouvre un lien dans son navigateur n'est pas lié par robots.txt, mais l'app ne doit jamais appeler ces URL elle-même.

### 1.1 Belgique et Luxembourg

| Site | Codes affichés (exemple) | robots.txt | CGU / extraction | API / flux | Recherche par code | Verdict |
|---|---|---|---|---|---|---|
| Medi-Market (medi-market.be, pharmacy-medi-market.be) | **CNK étiqueté** : Dafalgan 500 mg 30 cp = CNK `0039347` ; ni EAN ni SKU | Bloque `/api`, `*?q=*`, `*/search`, login, panier ; 6 bots bloqués ; pas de Crawl-delay | CGV art. 13 : reproduction sur support électronique « formellement interdite sauf autorisation écrite » ; mentions légales art. 5 cite « les droits afférents aux banques de données » ; produits issus de MEDIPIM ; rien sur le scraping | non trouvé | `https://pharmacy-medi-market.be/fr/search?q=0039347` a renvoyé la bonne fiche (1 test, chemin interdit à l'automatisation) | (b) lien profond CNK ; (c) données |
| Viata (viata.be, Peeters Pharma) | **CNK + EAN étiquetés** : Activox Propolis citron 24 pastilles = CNK `4265724`, EAN13 `3578830114664` | `*` bloque `*/account/` et préfixes de langue ; Googlebot `*search*` ; bingbot Crawl-delay 5 | CGV art. 12 : tous droits réservés ; mentions : « Toute reproduction sans accord écrit est interdite » | non trouvé | `search?searchQuery=` : HTTP 405, vraie URL non trouvée | (c) ; lien profond impossible (URL inconnue) |
| Farmaline (farmaline.be) | « Code produit » 7 chiffres de forme CNK, non étiqueté : Dafalgan 500 mg 20 = `2933901` (repris dans l'ID `BE02933901`) ; pas d'EAN | bloque `search.htm`, `search.go`, panier, compte ; Crawl-delay 10 pour Facebot | CGU art. 8.1 : droit personnel, non exclusif ; interdit de copier/distribuer sans accord écrit, mais autorise l'usage « comme source d'information ou pour la collecte de données » (phrase à interpréter avec prudence) | programme partenaire marketplace (Mirakl) pour vendeurs, pas de flux public | `search.htm?q=2933901` : 0 résultat | (c) |
| Multipharma (multipharma.be) | aucun code étiqueté ; identifiant 7 chiffres dans l'URL (`9025763`), rien ne dit que c'est un CNK | bloque `?q=`, `srule=`, filtres, login ; Crawl-delay 30 pour msnbot/bingbot ; 8 bots bloqués | CGV en ligne art. 13.2 : interdit de stocker, reproduire sans écrit préalable ; rien sur scraping ni sui generis | non trouvé | `/fr/search?q=` : HTTP 410 | (c) |
| Newpharma (newpharma.be) | inaccessible | `robots.txt` : 403 | inaccessible | inaccessible | inaccessible | (c) |
| Pharmaglobe (pharmaglobe.lu) | aucun code sur la fiche (Dafalgan 500 mg 20 cp) | bloque `/search/`, `/admin/`, `/user/*` | CGV sans clause d'extraction ; pied de page « tous droits réservés » | non trouvé | sans objet | (c) |
| Farmaline.lu | inaccessible | `robots.txt` : 522 | inaccessible | inaccessible | inaccessible | (c) |

URLs ouvertes (par le sous-agent BE+LU) : https://www.multipharma.be/robots.txt, https://www.multipharma.be/fr, https://www.multipharma.be/fr/search?q=paracetamol (410), https://www.multipharma.be/fr/multipharma-vitamine-c-1000mg-comprime%CC%81s-effervescents-30pc/9025763.html, https://www.multipharma.be/fr/conditions-generales-de-vente/terms-conditions.html, https://www.multipharma.be/fr/conditions-generales-vente-en-ligne/terms-conditions-online.html ; https://www.medi-market.be/robots.txt, https://pharmacy-medi-market.be/robots.txt, https://www.medi-market.be/fr, https://medi-market.be/fr/conditions-generales, https://medi-market.be/fr/mentions-legales, https://pharmacy-medi-market.be/pharmacie/c/dafalgan-500mg-30-comprimes/p/33828, https://pharmacy-medi-market.be/fr/search?q=0039347 ; https://www.farmaline.be/robots.txt, https://www.farmaline.be/, https://www.farmaline.be/nl/juridisch/algemene-gebruiksvoorwaarden/, https://www.farmaline.be/fr/medicaments/BE02933901/dafalgan-500mg.htm, https://www.farmaline.be/fr/search.htm?q=2933901, https://www.farmaline.be/nl/partner/partnerprogramma/ ; https://www.viata.be/robots.txt, https://www.viata.be/fr_BE, https://www.viata.be/conditions-generales, https://www.viata.be/legal/mentions-legales, https://www.viata.be/activox-propolis-citron-pastilles-24-pieces-fr, https://www.viata.be/search?searchQuery=4265724 (405) ; https://www.newpharma.be/robots.txt (403) ; https://www.pharmaglobe.lu/robots.txt, https://www.pharmaglobe.lu/, https://www.pharmaglobe.lu/conditions-generales-vente, https://www.pharmaglobe.lu/propos-du-site, https://www.pharmaglobe.lu/paracetamol/dafalgan-500-mg-20-comprimes-upsa-paracetamol-douleur-fievre ; https://www.farmaline.lu/robots.txt (522). Non ouvert : Medelu (https://www.medelu.lu/), vu en recherche seulement.

### 1.2 France et Espagne

| Site | Codes affichés (exemple) | robots.txt | CGU / extraction | API / flux | Recherche par code | Verdict |
|---|---|---|---|---|---|---|
| Pharmacie Lafayette (pharmacielafayette.com) | EAN en clair en parapharmacie (Nuxe Huile Prodigieuse 100 ml = `3264680009754`) ; Doliprane : aucun code étiqueté, le CIP13 n'apparaît que dans le lien `/notices/3400935955838.pdf` | `Allow: /`, aucun Disallow, pas de Crawl-delay, pas de règle IA | texte des CGU non ressorti (titre seulement) ; aucune clause d'extraction vue, lecture incomplète | non trouvé | 2 URL essayées : 404 ; format réel inconnu | (c) |
| Pharma-GDD (pharma-gdd.com) | CIP13 libellé « Référence » : Doliprane 1000 mg 8 cp = `3400935955838` | bloque `/*?q=*`, panier, compte, etc. ; pas de Crawl-delay | CGV art. 13 : toute reproduction soumise à l'autorisation de Pharma GDD, usage privé seul autorisé ; rien sur scraping/sui generis | non trouvé | non testé (`?q=` interdit) | (c) |
| Santédiscount / Atida FR (santediscount.com redirige vers atida.fr) | aucun code étiqueté sur la page testée | `santediscount.com` : `Content-Signal: search=yes, ai-train=no, use=reference`, ~35 bots IA bloqués, réserve TDM (art. 4 directive 2019/790) ; `atida.fr` bloque `/search`, `/catalogsearch/`, `?q=` | CGV art. 11 : « Toute reproduction, intégrale ou partielle, est strictement interdite » sans accord écrit ; fin de page non lue | non trouvé | `/catalogsearch/result/?q=` (Disallow ; 1 essai du sous-agent, sans résultat exploitable) | (c) |
| Easyparapharmacie (easypara.fr) | inaccessible (403) | `Crawl-delay 10`, bloque `*catalogsearch/`, `*?`, `/api/`, ~40 bots | inaccessible (403) | inaccessible | non testé | (c) |
| Promofarma (promofarma.com) | aucun EAN ni CN ; seul l'id interne `611852` (URL et nom du PDF de notice) | bloque `*/buscar`, `/es/search`, `*?sort=*`, etc. | Condiciones de Uso sect. 6 pt 11 : interdit de « recopilar, extraer o utilizar en modo alguno la información o los contenidos » ; sect. 3 : copie illégale sans autorisation écrite | programme d'affiliation Awin (`/es/afiliados`) ; pas de flux/API mentionné | non testé | (c) |
| Farmaciasdirect (farmaciasdirect.es, Shopify) | SKU interne `729008` ; chaîne non étiquetée `48908220793150` dans le JSON-LD | bloque `/search`, `/cart`, `/account` | Aviso legal sect. 2 : autorisation écrite préalable requise ; rien sur scraping/sui generis | non trouvé | non testé | (c) |
| Dosfarma (dosfarma.com) | aucun code étiqueté (id `40091` dans l'URL) | même robots.txt qu'Atida.fr, bots IA bloqués | CGV sect. 9 : reproduction non autorisée = atteinte aux droits | non trouvé | `/catalogsearch/result/?q=` (Disallow), non testé | (c) |
| Atida Mifarma (mifarma.es), Farmacia Barata | inaccessible (403 sur robots.txt) | 403 | inaccessible | inaccessible | inaccessible | (c) |

URLs ouvertes (sous-agent FR+ES) : https://www.pharmacielafayette.com/robots.txt, /, /cgu.html, /mentions-legales.html, /produit.html?id=20954, /produit.html?id=44990, /recherche.html?q=3264680009754 (404), /recherche?q=3264680009754 (404) ; https://www.easyparapharmacie.com/robots.txt (301), https://www.easypara.fr/robots.txt, https://www.easypara.fr/ (403), https://www.easypara.fr/fr/conditions-generales-de-vente (403) ; https://www.pharma-gdd.com/robots.txt, /, /fr/conditions-generales-de-vente, /fr/mentions-legales, /fr/paracetamol-doliprane-c160-html, /fr/doliprane-1000-mg-8-comprimes ; https://www.santediscount.com/robots.txt, https://www.santediscount.com/ (301), https://www.atida.fr/robots.txt, https://www.atida.fr/, https://www.atida.fr/3-conditions-generales-de-vente, https://www.atida.fr/2-mentions-legales-de-votre-parapharmacie, https://www.atida.fr/catalogsearch/result/?q=doliprane, https://www.atida.fr/upsa-lot-promo-vitamine-c-1000mg-comprimes-effervescents-2-x-20-comprimes.html (404) ; https://www.mifarma.es/robots.txt (403), https://www.mifarma.es/ (403) ; https://www.promofarma.com/robots.txt, /, /es/legal/terms, /es/afiliados, https://www.promofarma.com/es/gelocatil-1-g-10-compr/p-611852 ; https://www.farmaciabarata.es/robots.txt (403), https://www.farmaciabarata.es/ (403) ; https://www.farmaciasdirect.es/robots.txt, /, /pages/aviso-legal, /pages/condiciones-de-compra, /products/dololavi-efg-1-gr-10-comprimidos ; https://www.dosfarma.com/robots.txt, /, /40091-paracetamol-pensavital-efg-1g-10-comprimidos.html, /terminos-y-condiciones-de-uso.

### 1.3 Allemagne et Pays-Bas

| Site | Codes affichés (exemple) | robots.txt | CGU / extraction | API / flux | Recherche par code | Verdict |
|---|---|---|---|---|---|---|
| DocMorris.de | **PZN** seul : `05020875` = Ibuprofen AL akut 400 mg 20 St ; aussi dernier segment de l'URL ; pas d'EAN | bloque checkout, compte, `/campaign/` ; rien sur recherche ni produits | AGB : rien sur scraping/sui generis ; § 10 interdit de bloquer ou altérer les contenus ou de compromettre la sécurité de la plateforme | non trouvé | `/suche?q=` : 404 ; `/search?q=` : 403 ; fiche `/<slug>/<PZN>` fonctionne mais le slug est requis (non vérifié sans slug) | (c) |
| Shop Apotheke (shop-apotheke.com) | PZN seul (`18412996` = Redcare Ibuprofen 400 mg 50 St), aussi dans l'URL `/arzneimittel/<PZN>/<slug>.htm` | bloque `/*search.htm*`, filtres, checkout, compte | « Nutzung und Haftung » § 7 : « Data Mining, Robots, Grabbing, Scraping » interdits sans autorisation écrite ; § 3 : copies pour usage privé non commercial | page `/partner/` : Marktplatz, Partner-Apotheke, affiliation Awin ; pas de flux/API | non testé (`search.htm` interdit) | (c), clause explicite |
| Aponeo (aponeo.de) | PZN / Art.-Nr. (`14190180` = Ibuprofen 400 mg Die Apotheke hilft 20 St) ; **erreur de données constatée** : la fiche liste « Diphenhydraminhydrochlorid » comme principe actif d'un produit nommé Ibuprofen | bloque `/*sort=`, `/*.htm$`, et des bots de comparaison de prix/aspiration (pricebot, wget, webcopy, etc.) | AGB (24.06.2026) : rien sur scraping ; Impressum : « gesamte Inhalt … urheberrechtlich geschützt » | non trouvé | **`/suche/?s=<PZN>`** renvoie la fiche exacte (1 test) | (b) lien profond PZN ; (c) données |
| Sanicare.de | PZN et Art.-Nr. (`08892073` = Ibuprofen Sophien 400 30 Filmtabl.) ; URL `/p/<slug>-<PZN>` | bloque `/search`, `/catalogue`, checkout, compte | AGB : rien sur scraping | non trouvé | non testé (`/search` interdit) | (c) |
| mycare.de | PZN (`05020875`) ; URL se termine par le PZN sans le zéro initial (`…-5020875`) | bloque `/*?q=*`, `/suche` ; 5 bots bloqués | AGB : rien sur scraping ; « Alle Rechte vorbehalten » | non lu | non testé | (c) |
| Drogist.nl | inaccessible (fiche 403) | `Allow /`, bloque `*/?` (toute URL à paramètres) | inaccessible | inaccessible (sitemap 429) | non testé | (c) |
| Drogisterij.net | non vérifié | bloque `/search`, `controller=search` | CGV art. 2.3 et 11.2 : pas de reproduction ni d'usage de la propriété intellectuelle sans autorisation ; rien sur scraping | non trouvé | non testé | (c) |
| Apotheek.nl (site d'information) | non ouvert | `robots.txt` sans aucun Disallow | non lu | non lu | non testé | (c) |
| Kruidvat.nl, Etos.nl, DocMorris.nl, Dokter Drogist, Mijnzorgapotheek, Hollandapotheek | inaccessibles (403, timeouts, domaine détourné, DNS, TLS) | inaccessible | inaccessible | inaccessible | inaccessible | (c) |

Constat : les 5 sites allemands lus affichent le PZN comme seul code visible ; aucun EAN/GTIN en texte (JSON-LD non vérifié). Les données des sites ne sont pas fiables sans recoupement (erreur d'Aponeo ci-dessus ; un conflit de PZN entre un pack 2x50 et son contenu a été vu dans des résultats DocMorris.de).

URLs ouvertes (sous-agent DE+NL) : https://www.docmorris.de/robots.txt, /ueber-uns/agb, /ibuprofen-al-akut-400-mg-filmtabletten/05020875, /, /suche?q=05020875 (404), /search?q=05020875 (403) ; https://www.shop-apotheke.com/robots.txt, /arzneimittel/18412996/ibuprofen-400-mg-filmtabletten.htm, /, /rechtliches/versandapotheke_agb/, /rechtliches/apotheke_haftung/, /partner/, /agb.htm (404) ; https://www.aponeo.de/robots.txt, /14190180-ibuprofen-400-mg-die-apotheke-hilft-filmtabletten.html, /, /informationen/rechtliches/agb/, /informationen/rechtliches/impressum/, /suche/?s=14190180 ; https://www.sanicare.de/robots.txt, /p/ibuprofen-400-sophien-30-filmtabletten-08892073, /, /information/allgemeine-geschaeftsbedingungen-agb.html ; https://www.mycare.de/robots.txt, /online-kaufen/ibuprofen-al-akut400mg-fta-filmtabletten-5020875, /agb ; https://www.drogist.nl/robots.txt, /healthypharm-paracetamol-500mg-50-tabletten.htm (403), / (403), /sitemap.xml (429) ; https://www.kruidvat.nl/robots.txt (403) ; https://www.etos.nl/robots.txt (timeout) ; https://www.docmorris.nl/robots.txt (timeout) ; https://www.dokterdrogist.nl/robots.txt (301 vers un domaine sans rapport, non suivi) ; https://www.drogisterij.net/robots.txt, https://drogisterij.net/content/2-algemene-voorwaarden ; https://www.apotheek.nl/robots.txt ; https://www.mijnzorgapotheek.nl/robots.txt (domaine inexistant) ; https://www.hollandapotheek.nl/robots.txt (erreur TLS).

### 1.4 Italie et Portugal

| Site | Codes affichés (exemple) | robots.txt | CGU / extraction | API / flux | Recherche par code | Verdict |
|---|---|---|---|---|---|---|
| Amicafarmacia (Shopify) | `sku` du JSON produit = `012745168` (9 chiffres, format AIC) pour Tachipirina 500 mg 30 cp ; `barcode` = null ; rien en clair | `Allow /`, bloque panier, compte, filtres | CGU Shopify : scraping, « robot, spider… » interdits (sect. 13.2e), usage personnel non commercial (sect. 6) | non trouvé | **`/search?q=012745168`** renvoie Tachipirina 500 mg 30 cp (1 test) | (b) lien profond AIC ; (c) données (scraping interdit nommément) |
| Dr Farma / Farmacia Forte (drfarma.it, WooCommerce) | « Codice Minsan » **en clair** : `047430018` (Tachiflutask) ; pas d'AIC, EAN ni SKU | bloque `/?s=`, `/search/`, `add-to-cart` | « Condizioni di vendita » : aucune clause sur scraping/réutilisation | non trouvé | non testé (`/?s=` interdit) | (c) |
| Farmae (Shopify) | non vérifié (429) | comme Amica | mêmes CGU Shopify anti-scraping | non trouvé | non testé | (c) |
| Farmacosmo (PrestaShop) | seul « Codice Prodotto » interne `FRCM046857` ; ni minsan ni EAN | bloque `/it/ricerca`, `search_query` | CGU non trouvées (404) | non trouvé | non testé | (c) |
| Topfarmacia, Farmacia Loreto Gallo | inaccessible (403) ; domaine probablement faux (410) | – | – | – | – | (c) |
| Atida PT (ex-Mifarma PT) | aucun code étiqueté ; deux nombres non étiquetés dans le JSON intégré | bloque `/pt-pt/catalogsearch/`, `?q=` ; GPTBot, ClaudeBot, CCBot, Google-Extended, Applebot-Extended, Bytespider… bloqués | sect. 9 : reproduction non autorisée = infraction ; rien sur scraping | affiliation Awin (`/pt-pt/afiliados`), pas de flux mentionné | non testé | (c) |
| Well's (wells.pt) | aucun code étiqueté ; id numérique dans l'URL | bloque la recherche, filtres, panier | non trouvé (410 sur les URL devinées) | non trouvé | non testé | (c) |
| Holon, Dr. Pharma PT, Farmácia Central, Farmácia Saúde | DNS en échec ; site vitrine (Sabugal, 2015) ; site d'information sans produits (liens étrangers suspects) | – | – | – | – | (c) |

Constat : **aucun site portugais lu n'affiche le CNP ni l'EAN en clair.** Seuls Dr Farma (minsan en clair) et Amicafarmacia (AIC dans le JSON Shopify) donnent un code italien exploitable.

URLs ouvertes (sous-agent IT+PT) : https://www.amicafarmacia.com/robots.txt, /search?q=tachipirina, /products/tachipirina-30-compresse-500-mg.json, /search?q=012745168, /policies/terms-of-service ; https://www.farmae.it/robots.txt, /search?q=tachipirina, /policies/terms-of-service ; https://www.farmacosmo.it/robots.txt, /it/ricerca?controller=search&s=tachipirina, /farmaci-e-articoli-sanitari/rinazina-0-1-spray-decongestionante-nasale-15-ml-046857/, / ; https://drfarma.it/robots.txt, /, /condizioni-di-vendita/, /?s=paracetamolo&post_type=product, /prodotto/tachiflutask10bs-600mg10mg/ ; https://www.topfarmacia.it/robots.txt (403) ; https://www.farmacialoreto.it/robots.txt (410) ; https://www.atida.com/pt-pt/robots.txt, /pt-pt/, /pt-pt/condicoes, /pt-pt/afiliados, /pt-pt/catalogsearch/result/?q=ben-u-ron, /pt-pt/pranarom-aromalgic-cepharom-8-comprimidos, /pt-pt/ben-u-ron-500-mg-comprimidos.html (404) ; https://wells.pt/robots.txt, /resultados-pesquisa-wells?q=ben-u-ron, /, /medicamentos/dor, /medicamentos/febre/antipireticos, /modelador-de-caracois-eletrico-8966253.html, /termos-e-condicoes (410), /termos-e-condicoes-de-utilizacao (410) ; https://www.farmaciacentral.pt/ ; https://www.farmaciasaude.pt/robots.txt, https://farmaciasaude.pt/ ; https://www.drpharma.pt/robots.txt (DNS) ; holon.pt / farmaciaholon.pt (DNS).

### 1.5 Synthèse des liens profonds (verdict b) à proposer

Seulement après un scan, sur action explicite de l'utilisateur (ouverture dans son navigateur, jamais d'appel réseau par l'app), avec le code scanné dans l'URL :

| Code | Site | Modèle d'URL vérifié (1 essai chacun) |
|---|---|---|
| CNK (BE) | Medi-Market | `https://pharmacy-medi-market.be/fr/search?q=<CNK 7 chiffres>` |
| PZN (DE) | Aponeo | `https://www.aponeo.de/suche/?s=<PZN 8 chiffres>` |
| AIC (IT) | Amicafarmacia | `https://www.amicafarmacia.com/search?q=<AIC 9 chiffres>` |

Aucun lien profond fiable n'a été trouvé pour FR, ES, NL, PT, LU. Pour la France et l'Espagne, les liens officiels (BDPM, CIMA) sont meilleurs que ceux des pharmacies. Un lien vers un site commercial doit être présenté comme tel (« ouvrir dans le navigateur »), sans affiliation, sans envoyer d'autre donnée que le code.

## 2. Formats réels des codes sur les boîtes (Q2)

### 2.1 Allemagne : PZN, PPN, NTIN (le parseur actuel les rate en partie)

Faits ouverts :
- PZN : 8 chiffres (7 + clé de contrôle), préfixés d'un signe moins, en **Code 39** (ISO/IEC 16388) ; le « PZN » en clair n'est pas dans le code. Depuis 2013, les anciens PZN à 7 chiffres sont complétés d'un zéro. (de.wikipedia, Pharmazentralnummer)
- Depuis le 2019-02-09, la PZN peut figurer **uniquement dans le DataMatrix** ; le Code 39 devient facultatif, mais la PZN reste imprimée avec le préfixe « PZN: ». (ABDA, FAQ securPharmCD V5, 2024-09-13, questions 3.3 et 3.4)
- Le « code produit » du DataMatrix est soit une **PPN**, soit un **NTIN** au choix de l'industriel. PPN = `11` + PZN8 + 2 chiffres de contrôle (12 chiffres, exemple de la FAQ : `11` `12345678` `42`). NTIN = GTIN-14 `0` `4150` + PZN8 + 1 chiffre de contrôle (exemple de la FAQ : `0 4150 12345678 2`). (ABDA FAQ, question 3.6)
- Format **GS1** (NTIN) : `(01)04150123456782(17)150101(10)ABC1234567(21)123456789012`, FNC1 après les champs variables. (GS1 Germany, NTIN Guideline v1.2, 2012)
- Format **IFA/ASC** (PPN) : syntaxe ISO/IEC 15434 format 06, identifiants de données (DI) ANSI MH10.8.2 : `9N` = produit (PPN), `1T` = lot, `D` = péremption AAMMJJ (JJ = 00 possible), `S` = série (1 à 20 car.), `16D` = fabrication AAAAMMJJ. (Neodynamic, page PPN ; Zebra, « securPharm Output Formatting »)
- Enveloppe ISO/IEC 15434 : `[)>` RS `06` GS *données* RS EOT, avec un GS avant chaque champ ultérieur (HIBCC, ANSI/HIBC 5.0, section 2 et exemples avec `Gs` entre les DI). (RS = 0x1E, GS = 0x1D, EOT = 0x04 : valeurs ASCII standard, non citées par la page.)
- Exemple brut de Zebra (caractères de contrôle supprimés dans la page) : `[)>069N1112345678421T1A234B5S1234567890123456` pour PPN `111234567842`, lot `1A234B5`, série `1234567890123456` ; le même produit en GS1 : `0104150123456782101A234B517151231211234567890123456`.

**Structure exacte à implémenter (reconstituée, à valider sur de vraies boîtes)** :

```
[)>  RS  06  GS  9N<PPN 12 chiffres>  GS  1T<lot>  GS  D<AAMMJJ>  GS  S<série>  RS  EOT
```
Exemple : `[)>\x1e06\x1d9N111234567842\x1d1T1A234B5\x1dD261231\x1dS1234567890123456\x1e\x04`. L'ordre des champs n'est pas fixé par les sources lues, et le GS entre champs est déduit de ISO 15434 (la page Zebra a supprimé les contrôles). Le préfixe AIM éventuel du lecteur (probablement `]d1` pour un Data Matrix non GS1 ; connaissance générale, non vérifiée ici) peut précéder. Dérivation : PZN = PPN[2..10] (12 chiffres, retirer `11` en tête et les 2 chiffres de contrôle en fin) ; depuis un NTIN GTIN-14 `04150` + 8 chiffres + clé : PZN = GTIN14[5..13].

**Le parseur actuel les rate-t-il ?** D'après la lecture de `crates/pp-core/src/gs1.rs` (aucun test lancé) :
- IFA/ASC : le texte commence par `[)>`, ne commence ni par `(`, ni par un chiffre, et n'est pas purement numérique : il tombe dans `raw_text` (le formulaire n'est pas rempli). **Raté.**
- NTIN GS1 : `(01)04150…` est lu comme un GTIN-14 normal ; lot, péremption, série sont remplis ; la PZN n'est pas extraite (pas de `national_code`). **Partiellement géré** (utile uniquement si une PZN est ensuite cherchée).
- PZN Code 39 : si le lecteur renvoie `-12345678` (le moins est une donnée du code), le texte n'est pas purement numérique : `raw_text`. À tester avec un vrai lecteur ; si le lecteur le retire, `12345678` est traité comme un code numérique de 8 chiffres complété à 14 par des zéros.
- Attention aux collisions de clés : `to_gtin14` complète tout code numérique par des zéros, donc le CNK `3104965`, le PZN `03104965` et l'AIC `003104965` donneraient la même clé `00000003104965`. Sans conséquence tant que les catalogues sont par pays, mais pas pour les produits mémorisés (« learned ») qui traversent les pays.

### 2.2 Italie : bollino, AIC, Code 32, DataMatrix AI 716 (réponse à la question ouverte)

Faits ouverts :
- Code AIC : numéro attribué par l'AIFA, **9 chiffres dont le premier est 0 et le dernier une clé de contrôle**. (Gazzetta Ufficiale n. 84 du 2025-04-10, décret du 2025-03-06, allégé A, point 4.c)
- Bollino (IPZS, guide « bollini ») : code AIC en clair et en Code 39 ; combinaison UID + AIC en « Code 32 ». L'AIFA évoque aussi le code AIC « en notation 32 » dans son communiqué sur la suppression du symbole `\M` après les 9 chiffres. (guide bollini hébergé gov.uk ; AIFA, communiqué `codiceaic_comunicato.pdf`)
- **Code 32** (python-stdnum, `stdnum/it/aic.py`, LGPL 2.1+) : l'AIC 9 chiffres est converti en base 32 sur 6 caractères, alphabet `0123456789BCDFGHJKLMNPQRSTUVWXYZ` (sans A, E, I, O), imprimé en Code 39. Exemples de la doc : `000307052` <-> `009CVD`. Clé de contrôle (8 premiers chiffres, poids 1,2,1,2,1,2,1,2, somme des chiffres de chaque produit, modulo 10) ; contrôles faits à la main sur `000307052` (clé 2) et `000307037` (clé 7) : cohérents. Ne pas copier le code LGPL : réécrire l'algorithme (10 lignes).
- **DataMatrix italien obligatoire depuis le 2025-02-09** pour les médicaments sur ordonnance (sauf annexe I du règlement) et l'oméprazole 20/40 mg ; transition jusqu'au 2027-02-08 pendant laquelle le bollino peut remplacer l'identifiant unique. (AIFA, « Chiarimenti » du 2025-09-30)
- Contenu (Gazzetta, annexe A) : GS1 DataMatrix, GTIN-14 (AI 01), série (AI 21), lot (AI 10), péremption AAMMJJ (AI 17) et **AIC en AI 716** (« NHRN - Italy AIC », n3+an..20, 9 chiffres). Exemple officiel : `]d2` `01` `08032089001236` `21` `01234567890` GS `17` `271030` `10` `112345678` GS `716` `098765432`. HRI : PC, SN, LOTTO, SCAD, AIC. La table GS1 (miroir tiers cli.im des GS1 General Specifications) confirme 716 = Italy AIC, 710 = DE PZN, 711 = FR CIP, 712 = ES CN, 713 = BR DRN, 714 = PT AIM, 715 = US NDC, 717 = Costa Rica.
- EAN-13 « classique » sur les boîtes italiennes : **non trouvé** (aucune page lue n'en parle). L'hypothèse d'un EAN `80…` dérivé de l'AIC n'est pas confirmée.

**Réponse à `catalogue.md`** : les données AIFA contiennent l'AIC et pas d'EAN ; la clé « AIC 9 chiffres complétée de zéros à 14 » est donc la bonne pour toute lecture qui donne l'AIC (AI 716 du DataMatrix, Code 39 en 9 chiffres, saisie manuelle). Deux écarts à gérer : le Code 39/Code 32 peut sortir en 6 caractères base 32 (à convertir), et un DataMatrix donne un GTIN réel absent des données AIFA, d'où l'importance de l'AI 716. Le parseur actuel **ignore AI 716** : `apply()` ne traite que 710 à 714 (`gs1.rs` ligne 190), alors que `ai_len` lit déjà les AI `71x` sur 3 chiffres et que `pharmacy.rs` (lignes 342-343) fait `by_code(&data.national_code)` : l'ajout de `"716"` (et 715, 717) rend la recherche AIC immédiate.

### 2.3 Portugal : CNP/AIM et AI 714

- L'Infarmed impose le **numéro d'enregistrement d'AIM** dans l'identifiant unique, en **5e position** (après produit, série, lot, péremption), notamment parce qu'un GTIN ne peut pas le contenir. Le numéro en clair peut rester imprimé comme avant. (Infarmed, document M-ATEND-008/4 « Implementação dos dispositivos de segurança nos medicamentos de uso humano »)
- GS1 : **AI 714** = NHRN « Portugal AIM » (table miroir cli.im). Le parseur gère déjà 714 vers `national_code`.
- Nombre de chiffres du CNP/AIM, symbologie du code linéaire (Code 39, Pharmacode…) : **non trouvé** dans les pages ouvertes. Une liste Infarmed de lots avec non-conformités (résumé de recherche, non ouverte) mentionne des cas de 713 au lieu de 714 sur des DataMatrix : à tolérer dans le parseur (traiter 713 et 714 de façon équivalente seulement si le catalogue PT existe un jour).
- Aucun catalogue ouvert : voir 4.

### 2.4 Pays-Bas

- ZI-nummer = code article incluant le conditionnement, HPK = code du produit commercial tel qu'enregistré par le fabricant, GTIN lié par emballage ; la G-Standaard est tenue par Z-Index sous direction de la KNMP. Ces énoncés viennent d'un **résumé de recherche** de documents Z-Index (non ouverts). Seule la page d'accueil G-Standaard (https://www.z-index.nl/g-standaard) a été ouverte : elle parle d'un téléchargement mensuel et de « conditions générales de licence », sans prix ni contenu des conditions.
- Un code-barres néerlandais de boîte est donc en pratique un EAN/GTIN (sinon un code interne de pharmacie). Pas de code national imprimé vérifié. Pas de DataMatrix spécifique vérifié.

### 2.5 Luxembourg

Aucune source lue ne décrit les codes imprimés sur les boîtes luxembourgeoises. La page de la Direction de la santé (liste Excel des médicaments avec AMM, 2,87 Mo, page mise à jour le 2026-12-14) ne dit pas quels identifiants la liste contient. Le résumé de recherche indique que la CNS publie une liste des médicaments commercialisés, de la compétence de la Division de la pharmacie. Verdict : **non trouvé**, rester sur les produits mémorisés.

### 2.6 Belgique : CNK, GTIN

- CNK : numéro de 7 chiffres identifiant chaque conditionnement délivré en officine ; l'APB tient la base (cnk.apb.be, page ouverte : « © APB 2026 », pas de licence indiquée).
- Feuille de route « Du CNK au GTIN » de GS1 Belgilux, **version avril 2017** (ouverte) : la plupart des médicaments en vente libre et tous ceux sur ordonnance sont identifiés par un CNK « encodé dans un code à barres linéaire » (type non précisé) ; à partir du 2019-02-09, « le code CNK ne sera plus présent sur l'emballage sous la forme d'un code à barres », remplacé par un GTIN dans un GS1 DataMatrix, et l'APB relie le GTIN au CNK. Un résumé de recherche signale un guide GS1 « CNK au GTIN » de mai 2025 (non ouvert).
- La clé de contrôle modulo 10 du CNK vient d'un commentaire de forum et d'un résumé de recherche INAMI : non vérifiée.
- Implication : le parseur belge doit continuer à accepter le CNK (anciennes boîtes, vente libre) et le GTIN FMD du DataMatrix. À confirmer sur des boîtes belges récentes si les produits sans ordonnance portent encore un CNK linéaire ou un EAN.

### 2.7 Parapharmacie belge

CNK + EAN : Viata affiche les deux (CNK `4265724`, EAN13 `3578830114664`). Aucune source ouverte de ce couple trouvée (le CNK de la parapharmacie n'est pas dans SAM v2 sauf produits de santé enregistrés). Open Beauty/Food/Products Facts restent les seules sources ouvertes (voir 4.6).

### 2.8 Autres formats utiles

- France : CIP13 = EAN-13 `3400…` ; DataMatrix GS1 (AI 01 `0340…`) ; AI 711 possible. Déjà géré.
- Espagne : CN 6 chiffres, EAN `847000` + CN + clé ; AI 712. Déjà géré. Les DataMatrix des produits hospitaliers pointent vers CIMA (voir 3.1).

## 3. QR codes sur boîtes et notices (Q3)

### 3.1 Domaines officiels reconnaissables

| Pays | Domaine | Ce que l'AEMPS/ANSM publie | Source ouverte |
|---|---|---|---|
| Espagne | `cima.aemps.es` | les QR sur boîte et notice doivent renvoyer **uniquement** à CIMA (icônes FT et Prospecto) ; vidéos : `https://cima.aemps.es/info/<nregistro>` (le `/` du numéro devient `@`, ex. `753@12`) ; produits hospitaliers sans notice papier : DataMatrix GS1 dont le GTIN mène à `https://cima.aemps.es/cima/gtin/{GTIN}` (projet publié le 2026-07-30, mis à jour le 2026-08-14 ; 656 CN, 17 % des présentations hospitalières) | AEMPS, note MUH 27/2015 ; AEMPS, page du projet de suppression du prospectus papier |
| France | `base-donnees-publique.medicaments.gouv.fr` | phase pilote « e-notice » : QR sur la boîte vers la fiche BDPM du médicament, la notice papier reste ; environ 170 spécialités (résumé de recherche) ; format d'URL de la fiche non précisé par la page ouverte (le projet utilise déjà `/medicament/<CIS>/extrait#tab-notice`) | ANSM, « Nos réponses à vos questions sur la e-notice » |
| Belgique | `app.fagg-afmps.be` (déjà utilisé pour les PDF de notices) ; pilote e-PIL hospitalier BE-LU depuis 2018 (résumé de recherche) | l'AFMPS suit les recommandations CMDh sur les QR (résumé de recherche) | non ouvert |
| UE | `ema.europa.eu` | ePI centralisé : pilote 2023-2024, standard FHIR ; soumission volontaire ouverte pour les vaccins centralisés (ATC J07), oncologie à partir de 2027 ; projet de document de réflexion sur les liens ePI/2D sur boîte consulté du 2025-03-31 au 2025-06-30 ; le papier reste dans les boîtes | EMA, page ePI (feuille de route mise à jour le 2026-12-14) |
| Allemagne | non trouvé | Pas de QR officiel vérifié ; la presse (résumé de recherche) évoque la mise en place de l'ePI à partir du second semestre 2027 | – |
| Italie, Portugal, Pays-Bas, Luxembourg | non trouvé | – | – |

### 3.2 Proposition d'implémentation

Liste blanche d'hôtes exacts (comparaison sur l'hôte après analyse de l'URL, schéma `https` obligatoire, pas de redirection suivie par l'app) : `cima.aemps.es`, `base-donnees-publique.medicaments.gouv.fr`, `app.fagg-afmps.be`, `www.ema.europa.eu`, `api.aifa.gov.it`. Si le QR contient une de ces URL : bouton « Ouvrir la notice officielle » qui ouvre le navigateur, avec le nom de domaine affiché ; sinon continuer le routage actuel (`share::decode`, puis `raw_text`). Ne pas ouvrir automatiquement. Ne jamais traiter un QR inconnu comme une notice.

## 4. Sources ouvertes encore inexploitées (Q4)

| Source | Contenu utile | Licence / conditions (page ouverte) | Verdict |
|---|---|---|---|
| **BDPM, fichiers supplémentaires** (déjà source du projet) : `CIS_CIP_Dispo_Spec.txt` (ruptures, mis à jour le 2026-12-24), `CIS_MITM.txt`, `CIS_InfoImportantes.txt` (généré à la volée), `CIS_GENER_bdpm.txt`, `CIS_HAS_SMR/ASMR` | ruptures et tensions par présentation, MITM, informations de sécurité importantes | Licence Ouverte (art. L. 161-40-1 CSS) : reproduire, diffuser, exploiter ; ne pas altérer, citer la BDPM et la date de mise à jour, ne pas suggérer l'aval de l'ANSM/HAS/UNCAM | **(a) autorisé**, déjà sous la même licence que le catalogue FR |
| **AEMPS CIMA `rest/psuministro`** (problèmes de suministro) | 965 enregistrements, 200 par page : `cn`, `nombre`, `tipoProblemaSuministro`, `fini`, `ffin`, `activo`, `observ` | mention légale AEMPS déjà acceptée dans le projet pour les données CIMA (avec attribution) ; page de l'aviso legal de CIMA : 404 pendant cette recherche, à revérifier | (a) probable ; appel en ligne optionnel opt-in comme les photos (le paramètre `cn=` n'a pas filtré la réponse lors du test, filtrer côté client) |
| **SAM v2** (déjà source BE) : statut de commercialisation, prix publics (DMPP), remboursement | utile pour prix et indisponibilités | licence SAM déjà acceptée (attribution, etc.) | (a) ; **contenu exact des prix et des problèmes d'approvisionnement dans XSD 5 non vérifié** |
| AFMPS PharmaStatut (pharmastatus.be) | disponibilité belge | © FAMHP, aucune API/téléchargement/réutilisation mentionnés | (c) ; lien profond (b) seulement |
| INAMI, fichier de référence des spécialités remboursables (Excel/Access, dernier : 2026-12-01) | prix publics (champ `SPB_PUBLIC` d'après un résumé de recherche) | aucune mention de licence | (c) tant qu'un écrit manque ; SAM suffit |
| **AIFA open data** | listes de médicaments (AIC), pharmacovigilance, etc., XML/CSV/PDF | « CC-BY 4.0 » (page ouverte) | (a) pour les jeux listés ; EAN/GTIN non mentionné ; déjà utilisé (confezioni) |
| AIFA farmaci carenti (liste complète CSV/ODS, 2026-12-23, archives 2018-2025) | ruptures italiennes : nom, principe actif, forme, conditionnement, titulaire, dates, causes | la page ne donne **aucune** licence ; champ AIC non confirmé | (c) tant que la licence n'est pas confirmée par écrit (la page d'open data ne liste pas ce jeu) |
| BfArM AMIce (partie publique, gratuite) | AMM, composition, forme, « packages » | copyright BfArM, aucun téléchargement, PZN non mentionné | (c) |
| BfArM Lieferengpässe | liste des pénuries (hors vaccins) | pas de champs (PZN ?), pas de format ni de licence indiqués ; flux RSS d'actualités | (c) ; lien profond (b) |
| IFA / ABDA (ABDA-Artikelstamm) | PZN complets | produits commerciaux sous licence (résumés de recherche de vendeurs ; non vérifié sur une page IFA/ABDA) | (c) ; **confirmé commercial indirectement, pas d'offre gratuite trouvée** |
| Infarmed **Infomed** | base nationale PT : 10 481 médicaments, 12 691 présentations (page du 2026-12-26) | consultation libre, mais « sans autorisation écrite de l'Infarmed » toute exploitation, publication, reproduction, distribution est interdite ; base protégée par le droit d'auteur ; demande à `cimi@infarmed.pt` | (c) |
| CBG **Geneesmiddeleninformatiebank** | fichier de données `metadata.csv` (RVG, nom, ATC, substance) ; miroir « Index 2017 » CC0 chez Open State | aucune licence sur le site CBG ; miroir 2017 en CC0 (modifié 2019-12-06) ; pas de HPK/ZI/EAN | (c) pour le fichier CBG sans licence ; le miroir CC0 est périmé et sans code-barres : aucun intérêt pour le scan |
| Z-Index G-Standaard | ZI, HPK, GTIN NL | téléchargement mensuel sous « licentievoorwaarden » (non lues) | (c) |
| Luxembourg : liste des médicaments avec AMM (Direction de la santé, Excel) | liste de l'AMM | « informative, non contraignante », aucune licence ; identifiants non précisés | (c) tant que la licence n'est pas confirmée |
| Open Products Facts | ~52 525 produits « généraux (PAS alimentation, cosmétiques, nourriture animale) » | « anyone can re-use it for any purpose » (ODbL non confirmée) | peu utile pour la pharmacie ; pas de médicaments mentionnés |
| Wikidata | recherche d'une propriété PZN : aucune ; CIP : aucune (seul P3962 GTIN) | CC0 (connaissance générale) | pas d'intérêt |
| EMA ePI / PMS public API | PMS : FHIR R5, médicaments humains publics ; inscription et jetons obligatoires, version bêta (résumés de recherche, non ouverts) ; ePI : voir 3.1 | EMA : réutilisation commerciale ou non en citant l'EMA, hors contenu tiers (mentions légales EMA, ouvertes) | surveiller ; nécessite un compte EMA, donc pas sans compte |

## 5. Autres informations utiles (Q5)

- **Ruptures** : France (BDPM `CIS_CIP_Dispo_Spec`, ouvert), Espagne (CIMA `psuministro`, ouvert), Belgique (PharmaStatut : pas de flux ouvert trouvé ; SAM à examiner), Italie (liste AIFA CSV : licence absente), Allemagne (BfArM : pas de licence ni de PZN trouvés). L'ANSM publie aussi des listes annuelles XLSX et la plateforme data.ansm (mise à jour annuelle, résumé de recherche, non ouvert).
- **Rappels de lots** : seulement `CIS_InfoImportantes` (BDPM) est confirmé. Les pages de rappels de l'AFMPS, de l'AEMPS, de l'AIFA, du BfArM et de l'ANSM n'ont pas été examinées : **non étudié**.
- **Prix officiels** : fichier de référence INAMI (champ prix public, dernier 2026-12-01) sans licence indiquée ; SAM v2 reste la voie propre pour la Belgique.

## 6. Liste priorisée pour l'implémentation

Effort : S = moins d'une demi-journée, M = 1 à 2 jours, L = plus de 2 jours. Chaque ligne doit rester conforme à la règle du projet (licence non confirmée par écrit = non autorisée).

| # | Action | Effort | Pourquoi / notes |
|---|---|---|---|
| 1 | `gs1::apply` : ajouter AI 715, 716, 717 (716 = AIC italien) ; test avec l'exemple officiel `]d201080320890012362101234567890<GS>17271030101123 45678<GS>716098765432` (reformater sans espace) ; vérifier que la recherche IT par `national_code` remplit la fiche | S | débloque tout le DataMatrix italien (obligatoire depuis 2025-02-09) ; mise à jour de `catalogue.md` (question ouverte résolue) |
| 2 | Parseur IFA/ASC : reconnaître `[)>` RS `06` GS puis les DI `9N`, `1T`, `D`, `S` (et `16D`, `8P` : GTIN) ; en tirer PPN vers PZN (retirer `11` et 2 chiffres de contrôle), lot, péremption, série ; accepter `]d1` ; tests avec `[)>\x1e06\x1d9N111234567842\x1d1T1A234B5\x1dD261231\x1dS1234567890123456\x1e\x04` | M | l'Allemagne n'a pas de catalogue, mais lot/péremption/série se remplissent et le produit mémorisé se retrouve par PZN |
| 3 | Dériver la PZN d'un NTIN `04150…` et d'un code Code 39 `-XXXXXXXX` (accepter le `-` initial) ; stocker la PZN comme code de référence du produit mémorisé | S | le NTIN est déjà lu comme GTIN ; il manque la clé stable pour la mémoire des produits allemands |
| 4 | Italie : accepter le Code 32 (6 caractères base 32) et « A » + 9 chiffres ; valider la clé de l'AIC ; réécrire l'algorithme (le code de stdnum est sous LGPL) | S | correspond à la lecture du Code 39 des bollini actuels |
| 5 | Séparer les espaces de noms de clés (CNK/PZN/AIC/GTIN) dans les produits mémorisés pour éviter les collisions dues au remplissage à 14 chiffres | M | risque réel entre pays ; ne pas toucher aux catalogues par pays |
| 6 | Liste blanche de QR officiels (`cima.aemps.es`, `base-donnees-publique.medicaments.gouv.fr`, `app.fagg-afmps.be`, `www.ema.europa.eu`) et bouton « Ouvrir la notice officielle » | S | voir 3.2 ; pas d'ouverture automatique |
| 7 | Constructeur de catalogue : ajouter `CIS_CIP_Dispo_Spec`, `CIS_MITM`, `CIS_InfoImportantes` (BDPM) pour afficher « en rupture / tension » et « information importante » | M | même licence que le catalogue FR ; attribution et date obligatoires |
| 8 | Espagne : lecture facultative (opt-in, service en ligne) de `psuministro` par CN, comme les photos | M | licence AEMPS déjà acceptée ; filtrer côté client ; afficher la date des données |
| 9 | Belgique : vérifier dans SAM v2 (XSD 5) la présence des prix et des problèmes d'approvisionnement ; si oui, les ajouter | M | licence SAM déjà acceptée ; ne pas utiliser les fichiers INAMI sans licence |
| 10 | Liens profonds « chercher ce code sur… » (section 1.5) avec confirmation et ouverture dans le navigateur | S | seulement 3 sites vérifiés ; aucun appel réseau par l'app |
| 11 | Tester sur de vraies boîtes belges (CNK linéaire ou GTIN seulement), néerlandaises et portugaises, puis compléter la section 2 | S | les points « non trouvé » de cette étude viennent du manque de photos de boîtes |
| 12 | Écrire (si le propriétaire le décide) à `cimi@infarmed.pt`, à l'AIFA (licence « farmaci carenti »), au BfArM, à IFA pour une autorisation écrite | S | seule voie vers PT, IT-carenti, DE ; sans réponse écrite, rien n'est utilisable |
| 13 | Surveiller l'ePI EMA et l'API publique PMS (FHIR R5, compte requis) | – | rien à faire avant l'ouverture sans compte |

Ce qui ne doit **pas** être fait : aspirer des pharmacies en ligne ; utiliser Infomed, AMIce, IFA/ABDA, G-Standaard, INAMI-prix, AFMPS PharmaStatut ou la liste AIFA des carenti sans écrit ; appeler un site tiers depuis l'app pour chercher un code ; ouvrir une URL de QR inconnue.

## 7. Limites de cette étude

- Moteur de recherche et lecteur de pages : résumés produits par IA ; les citations courtes sont à revérifier dans la source avant de s'en servir devant un juriste.
- PDF officiels (Gazzetta, AIFA, Infarmed, GS1, vfa, ABDA, HIBCC) : le contenu a été lu après conversion locale en texte par `pdftotext` (fichiers enregistrés par WebFetch ; aucun téléchargement volontaire de gros fichier).
- Pages inaccessibles, non contournées : salute.gov.it (écran anti-bot), gs1.org et son PDF GSCN-24-157 (403), git.disroot.org (écran Anubis), ordemfarmaceuticos.pt (403), agi.it (403), plusieurs pages à 404 (mdcpp, BfArM EN, dados.gov.pt, EMA PMS, HL7 PZN, Wikipedia Code 32), timeouts (Seagull PPN).
- **Écarts à robots.txt par des sous-agents** : le brief demandait de tester une recherche par code ; une requête unique a été faite sur des chemins que le robots.txt interdit chez Atida.fr (`/catalogsearch/result/?q=doliprane`), Atida PT, Dr Farma (`/?s=`), Farmacosmo, Well's, Medi-Market (`/search?q=`), Farmaline (`search.htm`), Multipharma et DocMorris.de (`/search?q=`). Aucune de ces recherches n'a été répétée ni automatisée ; l'app ne doit jamais le faire.
- Contenu injecté : les `robots.txt` d'Amicafarmacia et de Farmae contiennent, d'après le sous-agent IT+PT, des commentaires demandant à des assistants IA d'installer une « skill » tierce ; ignoré, sans intérêt pour le projet.
- Non étudié ou non trouvé : formats de boîtes NL/LU/PT (symbologie du CNP), EAN sur les boîtes italiennes, source ouverte parapharmacie belge, rappels de lots, XSD SAM v2 (prix, indisponibilités), licence du fichier CBG, format d'URL des fiches de la e-notice BDPM.

## 8. URLs ouvertes par moi (hors sous-agents), avec date 2026-12-26

Allemagne : https://www.neodynamic.com/barcodes/IFA-PPN-securPharm-Barcode.aspx ; https://www.vfa.de/download/ht-codierung-datamatrix-code-final.pdf ; https://abda.de/fileadmin/user_upload/assets/securpharm/FAQ_securPharmCD_V5_20240913.pdf ; https://www.apotheke-adhoc.de/nachrichten/detail/apothekenpraxis/securpharm-pzn-scannen-genuegt-nicht/ ; https://docs.zebra.com/us/en/scanners/general/sm72-ig/user-preferences-and-miscellaneous-options/user-preferences/securpharm-output-formatting.html ; https://www.gs1-germany.de/common/downloads/branchen/5039_ntin_guideline_for_use_in_the_securpharm_pilot_project.pdf ; https://www.hibcc.org/wp-content/uploads/ANSI-HIBC-5.0-SYNTAX-STANDARD-FINAL.pdf ; https://de.wikipedia.org/wiki/Pharmazentralnummer ; https://bfarm.de/EN/Medicinal-products/Information-on-medicinal-products/Research-medicinal-products/AMIce/Database-description-medicinal-products/_node.html ; https://www.pharmazeutische-zeitung.de/kostenlose-info-zu-arzneimitteln-wird-erweitert-152826/ ; https://go.pharmazie.com/blog/german-drug-data-licence-vs-api ; https://www.bfarm.de/EN/Medicinal-products/Information-on-medicinal-products/Supply-shortages/_node.html.

Italie : https://www.aifa.gov.it/documents/20142/241044/codiceaic_comunicato.pdf ; https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/929226/NEW_bollini_guide-16x16-25-sett-20.pdf ; https://www.aifa.gov.it/documents/20142/1099847/Chiarimenti_caratteristiche_sicurezza_imballaggio_medicinali_30.09.2025.pdf ; https://www.aifa.gov.it/-/caratteristiche-sicurezza-imballaggio-medicinali ; https://www.aifa.gov.it/documents/20142/1099847/All-1_alla_Determina_DTS-56-2025.pdf ; https://www.gazzettaufficiale.it/eli/gu/2025/04/10/84/sg/pdf ; https://sources.debian.org/data/main/p/python-stdnum/2.2-1/stdnum/it/aic.py ; https://www.aifa.gov.it/en/farmaci-carenti ; https://www.aifa.gov.it/it/open-data ; https://regione.lazio.it/sites/default/files/documentazione-farmaci/DM_2_agosto_2001.1220346015.pdf (ouvert, texte non exploitable : non cité comme source).

GS1 : https://cli.im/knowledge/compliance-labels/coding-systems/coding-systems/standards/group/gs1-general-specifications-standard-release26-chapter-03 (miroir tiers des GS1 General Specifications, AI 710-717) ; https://gs1belu.org/fr/media/754/download (feuille de route avril 2017).

Portugal : https://extranet.infarmed.pt/INFOMED-fo/ ; https://extranet.infarmed.pt/INFOMED-fo/guia-condicoes-utilizacao.xhtml ; https://www.infarmed.pt/documents/15786/1878988/Implementa%C3%A7%C3%A3o+dos+dispositivos+de+seguran%C3%A7a+nos+medicamentos+de+uso+humano/9d6c3f32-2676-4151-8eb8-d5299eb42749.

Espagne : https://cima.aemps.es/cima/publico/home.html ; https://www.aemps.gob.es/informa/ni-muh_27-2015-codigos-quick-response/ ; https://www.aemps.gob.es/industria-farmaceutica/etiquetado-y%20prospectos/proyecto-para-la-supresion-del-prospecto-en-papel-en-los%20medicamentos-de-uso-humano-de-ambito-hospitalario/ ; https://cima.aemps.es/cima/rest/psuministro?cn=654323.

France : https://ansm.sante.fr/dossiers-thematiques/e-notice-phase-pilote/nos-reponses-a-vos-questions-sur-la-e-notice ; https://base-donnees-publique.medicaments.gouv.fr/telechargement.

Belgique : https://cnk.apb.be/ ; https://www.famhp.be/en/human_use/medicines/medicines/information_about_medicines/pharmastatus ; https://www.inami.fgov.be/fr/themes/soins-de-sante-cout-et-remboursement/les-prestations-de-sante-que-vous-rembourse-votre-mutualite/medicaments/remboursement-d-un-medicament/specialites-pharmaceutiques-remboursables/specialites-pharmaceutiques-remboursables-listes-et-fichiers-de-reference.

Pays-Bas : https://data.openstate.eu/dataset/geneesmiddeleninformatiebank ; http://www.geneesmiddeleninformatiebank.nl/ords/f?p=111:1:0::NO:RP,1:P0_DOMAIN,P0_LANG:H,NL ; https://www.z-index.nl/g-standaard.

Luxembourg : https://santesecu.public.lu/en/espace-professionnel/departement-sante/pharmacies-et-medicaments/medicaments-humains.html.

UE et autres : https://www.ema.europa.eu/en/human-regulatory-overview/marketing-authorisation/product-information-requirements/electronic-product-information-epi ; https://www.ema.europa.eu/en/about-us/about-website/legal-notice ; https://world.openproductsfacts.org/ ; https://www.wikidata.org/w/api.php?action=wbsearchentities (recherches « Pharmazentralnummer », « GTIN », « PZN », « CIP code »).

Vus seulement dans des résultats de recherche (non ouverts) : https://www.mdcpp.com/doc/materialDownload/IRC072-IFA%20UDI%20HRI%20&%20AIDC%20formats.pdf, https://barkoder.com/barcode-types/code-32, https://www.ema.europa.eu/system/files/documents/other/pms-public-api-faq_en.pdf, https://www.ema.europa.eu/en/documents/presentation/presentation-e-pil-belgium-luxembourg-pioneer-pilot-project-n-lambot_en.pdf, pages Z-Index sur la structure G-Standaard, https://ansm.sante.fr/page/medicaments-ayant-fait-lobjet-dun-signalement-de-rupture-ou-de-risque-de-rupture-de-stock, https://www.aifa.gov.it/en/copyright.
