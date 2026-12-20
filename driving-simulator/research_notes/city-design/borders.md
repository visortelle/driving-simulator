# Road borders for the training city: kerbs, edges and barriers, with sourced figures

Research notes, read on 2026-12-08. Part A gives real borders: their kinds, heights, widths and
transitions, where design guidance puts them, and what driving tests and highway codes say about
them. Part B says how the game's vehicle physics would feel a border, and how other engines do it.
Use the values as ranges for the city generator, not as one country's design.

## In short

Real borders fall into height bands that line up with the sedan's limits: 0.08 m of bump travel,
0.15 m of ground clearance and a 0.32 m wheel radius (section A6).

- **Flush edges, 0–30 mm**: crossings and driveways. UK 6 mm, US 6.4 mm, JP 2 cm, DE 2–3 cm.
- **Mountable edges, 30–130 mm**: JP 5 cm vehicle entrances, DE Rundbord driven over at 6–8 cm,
  armadillos 50–130 mm.
- **Full kerbs, 100–150 mm**: UK 100–125 mm, DE Hochbord 12–14 cm, NL 12 cm, US 152 mm (6 in) and up,
  JP 15–25 cm. Car-park wheel stops (75–150 mm) stop a wheel at the same heights.
- **Barriers, parapets and bollards, 0.75–1.8 m**: EN 1317 classes them by containment, severity and
  working width.

Grade-A figures come from these official texts:
- standards: DMRB CD 377, the EN 1317-2 and -3 previews, the MLIT sidewalk standard, the Texas and
  California design manuals, MUTCD, the ADA standards and France's IISR;
- traffic law: StVO with VwV-StVO, RVV 1990, the Polish regulations and Japan's Road Traffic Act.

Kerb units, wheel stops and tyre advice are manufacturer data (grade B). US design figures are state
ones (Texas, California, New York): the AASHTO books and FHWA's barrier memos were paywalled or
refused.

**What this means for the physics:**
- The game's ray wheel climbs any kerb at once. It gets at most 2.4 kN more spring force, and no force
  acts against the motion.
- Nothing resists the tyre's side.
- Bullet, Rapier, Unity and CARLA's default work the same way. PhysX and CARLA can instead sweep the
  wheel's shape, which costs more. Unreal's Chaos is said to offer the same, but that was seen only
  in a search snippet.

**Main gaps:**
- paywalled standards: EN 1340, DIN 483, NF P 98-340, RASt 06, CROW, AASHTO;
- roundabout truck aprons, the kerb height of tunnel walkways, and guards for car-park columns;
- real kerb-strike speeds. Beyond one tyre patent (punctures at 20–30 km/h at 30°) and one crash-test
  report, none were found.

## How to read the tables

- **Columns**: Item | Value | Country | Source | Licence | Date read | Grade.
- **Grade A**: an official standard or regulation, read.
- **Grade B**: official guidance, a handbook or manufacturer data, read. Research reports and patents
  read in the original also count as B.
- **Grade C**: a secondary source (a wiki, a trade or news page), read.
- **Grade S**: the value was seen only in a search snippet and is unconfirmed. The value says
  "(S, not read)".
- **Code rows** (Part B) were read in place, not run: the game's code and the Rapier crate its
  `Cargo.lock` pins. They count as B, the maker's own data.
- **Numbers I derived** are marked "calc." and are not sourced facts.
- **Licence**: what the page or document states. "none stated": I looked and found none. "not
  checked": I did not look.
- **Units**: m and mm; the source's own units in brackets. Quotes are at most 15 words.
- **geometry.md** rows are cited as "geometry.md group N" and not repeated here. Test criteria
  already in situations.md are not repeated either.
- **Summaries**: A4 and A6 sum up the rows above them and carry no grade.

## Sources

| Id | Document | URL | Licence as stated |
|---|---|---|---|
| MARSHALLS | Marshalls, kerb guide (UK precast kerbs to BS EN 1340) | https://www.marshalls.co.uk/media/el2fqqba/mlp-com-kerb-guide.pdf | not checked |
| IM | DfT, Inclusive Mobility (2021/2022), §§ 4.4, 4.7, 4.10, 6.1 | https://assets.publishing.service.gov.uk/media/61d32bb7d3bf7f1f72b5ffd2/inclusive-mobility-a-guide-to-best-practice-on-access-to-pedestrian-and-transport-infrastructure.pdf | OGL v3.0 (gov.uk page; as in geometry.md) |
| CD 377 | DMRB CD 377 Requirements for road restraint systems, Revision 0, March 2020. Version 5.0.1 is current and was not read. | https://www.standardsforhighways.co.uk/tses/attachments/2030d8e5-9917-45fc-aad3-8ed7fbf73201 | OGL v3.0 |
| CD 352 | DMRB CD 352 Design of road tunnels, Revision 0, 2020 (copy marked superseded; same copy as geometry.md) | https://www.standardsforhighways.co.uk/tses/attachments/987a669b-13a1-40b9-94da-1ea4e4604fdd | not checked |
| UK-HC | The Highway Code, rules 130, 145, 244, 269, 271 | https://www.gov.uk/guidance/the-highway-code/general-rules-techniques-and-advice-for-all-drivers-and-riders-103-to-158 ; …/waiting-and-parking-238-to-252 ; …/motorways-253-to-273 | OGL v3.0 |
| TFL-WAND | TfL Engineering, Guidance for the use of traffic wands with cycle infrastructure | https://content.tfl.gov.uk/guidance-for-the-use-of-traffic-wand-with-cycle-infrastructure.pdf | not checked |
| WF-GUIDE | London Borough of Waltham Forest, Mini-Holland Design Guide, p. 36 | https://www.walthamforest.gov.uk/sites/default/files/2024-02/Waltham%20Forest%20Mini%20Holland%20Design%20Guide.pdf | not checked |
| WS-1 | Vigil rubber wheel stop data sheet | https://fireprotectiononline.co.uk/files/attachments/18835/Vigil%20Data%20Sheet_Rubber%20Wheel%20Stop_V2_24_09.pdf | not checked |
| WS-2 | Start Safety heavy-duty wheel stop data sheet | https://startsafety.uk/cdn/shop/files/heavy-duty-wheel-stop-data-sheet.pdf | not checked |
| EN1317-2 | EN 1317-2:2010 (SIST copy), free preview: Tables 1–3 only | https://cdn.standards.iteh.ai/samples/25811/830eb6bf492440889c0bc34aad01c7a4/SIST-EN-1317-2-2010.pdf | © CEN, preview |
| EN1317-3 | EN 1317-3:2010 (SIST copy), free preview: Tables 1–3 | https://cdn.standards.iteh.ai/samples/29101/f5264c2ca5f94cf18d25fff71366f8c1/SIST-EN-1317-3-2010.pdf | © CEN, preview |
| DE-HB | Hochbordsteine data sheet (manufacturer, on the Heinze product platform), to DIN 483 (2005-10) | https://heinze.de/m2/97/64697/etc/02/43395002.pdf | not checked |
| DE-TB | KANN, Tiefbordsteine und Randsteine data sheet, 2023 | https://www.kann.de/fileadmin/user_upload/PDF-Dokumente/Produktdatenblaetter/Datenblatt_Randsteine_2023.pdf | not checked |
| UDV83 | Unfallforschung der Versicherer, Forschungsbericht Nr. 83, Anforderungen an Schutzeinrichtungen neben der Fahrbahn (2022) | https://edocs.tib.eu/files/e01fn22/1819373185.pdf | not checked |
| STVO | Straßenverkehrs-Ordnung 2013: §§ 2, 12, 18; Anlage 2; Anlage 4 | https://www.gesetze-im-internet.de/stvo_2013/ | none stated |
| VWV-STVO | Allgemeine Verwaltungsvorschrift zur StVO | https://www.verwaltungsvorschriften-im-internet.de/bsvwvbund_26012001_S3236420014.htm | none stated |
| PL-2022 | Road technical regulation, Dz.U. 2022 poz. 1518 (as in geometry.md) | https://api.sejm.gov.pl/eli/acts/DU/2022/1518/text.html | none stated |
| PL-SIGNS | Signs and markings regulation, Dz.U. 2019 poz. 2310 | https://api.sejm.gov.pl/eli/acts/DU/2019/2310/text.html | none stated |
| PL-PORD | Prawo o ruchu drogowym, consolidated text Dz.U. 2023 poz. 1047 (the 2024 text, poz. 1251, refused automated requests) | https://api.sejm.gov.pl/eli/acts/DU/2023/1047/text.html | none stated |
| IISR7 | Instruction interministérielle sur la signalisation routière, 7e partie, version of 4 Apr 2025: art. 113, 114-4, 117-2 | https://equipementsdelaroute.cerema.fr/IMG/pdf/iisr_7epartie_vc_20250404.pdf | not checked |
| ANGERS | City of Angers, public-space product sheet "Bordures béton préfabriquées" (2018) | https://cpu.angers.fr/product/bordures-en-beton-prefabriquees?pdf=801 | not checked |
| NL-RVV | Reglement verkeersregels en verkeerstekens 1990, version of 1 Jul 2026 | https://repository.officiele-overheidspublicaties.nl/bwb/BWBR0004825/2026-07-01_0/xml/BWBR0004825_2026-07-01_0.xml | none stated |
| NL-BAND | Struyk Verwo Infra, product sheet trottoirbanden RWS 11/22×25 | https://struykverwoinfra.nl/productselector-data/productlijnblad/40/productlijnblad_eindbanden-11-22x25.pdf | not checked |
| TXDOT-4 | TxDOT Roadway Design Manual, 4.10.12 curbs, 4.10.13 side slopes, 4.12.7 side ditches | https://www.txdot.gov/manuals/des/rdw/chapter-4--basic-design-criteria/4-10-cross-sectional-elements/4-10-12-curbs-and-curb-gutter.html ; …/4-10-13-side-slopes.html ; …/4-12-drainage-facilities/4-12-7-side-ditches.html | not checked |
| TXDOT-17 | TxDOT Roadway Design Manual, 17.3.1 types of barriers, 17.5.2 guard fence | https://www.txdot.gov/manuals/des/rdw/chapter-17-roadside-safety-design-and-roadside-saf/17-3-longitudinal-barriers/17-3-1-types-of-barriers.html ; …/17-5-guard-fence/17-5-2-structural-considerations-of-guard-fence.html | not checked |
| CALTRANS | Caltrans Highway Design Manual, chapter 300 (March 2020 file; the curb pages are dated 30 Dec 2015), Topic 303 | https://dot.ca.gov/-/media/dot-media/programs/design/documents/chp0300-032020.pdf | not checked |
| MUTCD | FHWA, Manual on Uniform Traffic Control Devices, 11th edition (2023), Part 3: 3A.04, 3G.04 | https://mutcd.fhwa.dot.gov/pdfs/11th_Edition/part3.pdf | not checked |
| ADA | 2010 ADA Standards for Accessible Design, §§ 303, 406 | https://www.access-board.gov/ada/ | not checked |
| NYC-SPEC | NYC standard specification 4.08, Curb, Concrete | https://www.nycstreetdesign.info/sites/default/files/specs/4.08-Curb%20Concrete.pdf | not checked |
| FHWA-SE | FHWA pages on pavement-edge drop-offs and the Safety Edge: EDC-1 page; FHWA-HRT-11-024 ch. 1; Focus, June 2011 | https://www.fhwa.dot.gov/innovation/everydaycounts/edc-1/safetyedge.cfm ; https://www.fhwa.dot.gov/publications/research/safety/11024/001.cfm ; https://www.fhwa.dot.gov/publications/focus/11jun/11jun01.cfm | not checked |
| FHWA-RS | FHWA-HRT-17-026, rumble strips state of practice, Table 1 and survey text | https://www.fhwa.dot.gov/publications/research/safety/17026/003.cfm | not checked |
| MWRSF | Midwest Roadside Safety Facility, report TRP-03-83-99, Guardrail and guardrail terminals installed over curbs (1999) | https://mwrsf.unl.edu/researchhub/files/Report159/TRP-03-83-99.pdf | not checked |
| MLIT-2005 | MLIT, 歩道の一般的構造に関する基準 (general structure of sidewalks), 2005 | https://www.mlit.go.jp/kisha/kisha05/06/060203/03.pdf | not checked |
| JP-RTA | 道路交通法 (Road Traffic Act, Act No. 105 of 1960), arts. 17 and 47, e-Gov law API | https://laws.e-gov.go.jp/api/1/lawdata/335AC0000000105 | not checked |
| situations.md | UK-DT1, UK-SHEET, CA-DPE, NY-SCORE, FR-GUIDE, PL-EXAM, JP-NPA-2026, as listed in situations.md (same folder) | see situations.md | see situations.md |
| geometry.md | Dir. 2004/54/EC Annex I and the rows cited by group, as listed in geometry.md (same folder) | see geometry.md | see geometry.md |
| BULLET | Bullet Physics, `btRaycastVehicle.cpp` (bullet3, master) | https://raw.githubusercontent.com/bulletphysics/bullet3/master/src/BulletDynamics/Vehicle/btRaycastVehicle.cpp | not checked |
| RAPIER | rapier3d 0.36.1 `ray_cast_vehicle_controller.rs` (B1) | https://docs.rs/rapier3d/0.36.1/src/rapier3d/control/ray_cast_vehicle_controller.rs.html | Apache-2.0 |
| PHYSX | NVIDIA PhysX 5.4.1 documentation, Vehicles | https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/Vehicles.html | not checked |
| UNITY | Unity Manual 2019.4, Wheel collider (and the Unity 6.6 page, which names no method) | https://docs.unity3d.com/2019.4/Documentation/Manual/class-WheelCollider.html | not checked |
| CARLA | CARLA Python API reference (latest), carla.VehiclePhysicsControl | https://carla.readthedocs.io/en/latest/python_api/ | not checked |
| UE-CHAOS | Epic, Chaos Vehicles API, ESweepShape and ESweepType (served no text; snippet only) | https://dev.epicgames.com/documentation/en-us/unreal-engine/API/Plugins/ChaosVehicles/ESweepShape | – |
| BEAMNG | BeamNG documentation, JBeam nodes; BeamNG physics page | https://documentation.beamng.com/modding/vehicle/sections/nodes/ ; https://beamng.com/game/about/physics | not checked |
| CONTI | Continental tyres, tyre damages (Australian site) | https://www.continental-tires.com/au/en/b2c/tire-knowledge/tire-damages.html | not checked |
| MICHELIN | Michelin UK, damaged tyre sidewall advice | https://www.michelin.co.uk/auto/advice/change-tyres/damaged-sidewall | not checked |
| PAT | US 10,369,849 B2, adapter for a rolling assembly (assignee: a tyre maker, Michelin), example "kerb impact tests" | https://patents.google.com/patent/US10369849B2/en | none stated |
| RAA | RAA (South Australia motoring club), "A simple parking error that could ruin your car", 2022 | https://samove.raa.com.au/?p=4669 | not checked |

## Part A. Real road borders

### A1. Kerbs

Kerb height means the step from the channel to the kerb top: the upstand (UK), Bordhöhe (DE), vue
(FR) or reveal (US). Already in geometry.md and not repeated here:
- group 12: the urban upstand of at least 100 mm, rural half-battered 100 mm and full-battered 75 mm
  kerbs, lowered kerbs flush or at most 6 mm, dropped-kerb widths and 1:12 ramps, the Polish
  crossing ramps and 0.01 m cycle step, and the 15 cm exam-yard kerb;
- group 9: bus kerbs, 125–140 mm and up to 220 mm;
- group 5: island kerbs of mini roundabouts;
- group 11: humps, cushions and rumble devices.

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Kerb units | half-battered HB1 150 × 305 mm, HB2 125 × 255, HB3 125 × 150 (width × height); bullnosed BN in the same three sizes; 45° splayed 125 × 255 and 125 × 150; channel CS1 255 × 125; units about 915 mm long, also 600 mm units and 780 mm radius units | UK | MARSHALLS | not checked | 2026-12-08 | B |
| Laid upstand | one standard range is laid with a 100–125 mm upstand; a low product is meant for a 25–50 mm upstand | UK | MARSHALLS | not checked | 2026-12-08 | B |
| Transition (dropper) kerbs | "125 × 255/150" droppers fall about 105 mm over one unit (about 1:9); "125 × 255/178" about 77 mm (1:12) (falls calc. from the sizes); other units join half-battered to bullnosed | UK | MARSHALLS | not checked | 2026-12-08 | B |
| Half-battered face | face at 81° (S, not read) | UK | manufacturer data-sheet snippet | – | 2026-12-08 | S |
| Low kerbs at crossings | blister paving is needed where no kerb upstand greater than 25 mm warns blind users | UK | IM 6.1 | OGL v3.0 | 2026-12-08 | B |
| Vehicle crossover | 25 mm upstand recommended in DfT tactile guidance, as a charity quotes it; a council drawing shows 25 mm; three dropped kerbs plus two sloping kerbs, about 4.6 m (S, not read) | UK | charity and council snippets | – | 2026-12-08 | S |
| Refuge island | at least 1500 mm wide, preferably 2000 mm; staggered crossings 2000 mm clear between guardrails | UK | IM 4.10 | OGL v3.0 | 2026-12-08 | B |
| Hochbord (high kerb) units | HB 150 × 250, 150 × 300 and 180 × 300 (width × height, mm), 1.0 m long plus ½ and ¼ m pieces, to DIN 483 (2005-10) and EN 1340; curve, corner and transition (Übergang) units | DE | DE-HB | not checked | 2026-12-08 | B |
| Hochbord as laid | carriageway to footway: Bordhöhe 12–14 cm; parking strip to verge: 8–10 cm. It should hinder or prevent driving over; at entrances, transition units step down to a Rundbord | DE | DE-HB, installation examples and uses | not checked | 2026-12-08 | B |
| Tiefbord (flush kerb) | TB 80 × 200, 80 × 250, 100 × 250; between areas with up to about 3 cm height difference; example: carriageway to parking strip at Bordhöhe 2–3 cm; common in residential streets, car parks and drives | DE | DE-TB | not checked | 2026-12-08 | B |
| Rundbord (rounded kerb) | where a kerb is to be driven over at 6–8 cm, a Rundbord (or a Hochbord) is preferred to a Tiefbord | DE | DE-TB | not checked | 2026-12-08 | B |
| Rundbord size | 15 × 22 cm (S, not read) | DE | manufacturer snippet | – | 2026-12-08 | S |
| Kerbs at crossings and drives | 3 cm Bordhöhe at crossings for blind users, 6 cm at separated crossings; driveways lowered to a 2–3 cm upstand (S, not read) | DE | regional guides, DIN 32984 and advice-page snippets | – | 2026-12-08 | S |
| Kerbs where pavement parking is allowed | only where the kerbs are "ausreichend abgeschrägt und niedrig" (bevelled and low enough) | DE | VWV-STVO zu Anlage 2 lfd. Nr. 74 (Parkflächenmarkierungen), Rn. 2; the note on Zeichen 315 points to it | none stated | 2026-12-08 | A |
| Trottoirband (footway kerb) | RWS 11/22 × 25 cm (top, base, height), 1 m units, set "ca. 12 cm boven maaiveld" (about 12 cm up); driveway (inrit) transition units 19/22 × 16 cm; end units run down to flush over 1 m | NL | NL-BAND | not checked | 2026-12-08 | B |
| Visible kerb in municipal drawings | 8 cm at the kerb, 12 cm at a gully (S, not read) | NL | municipal drawing snippets | – | 2026-12-08 | S |
| Kerbs and edge marking | painted kerbs are marked white, except in the cases of art. 118-2; town road edges are usually footway kerbs, painted or with a T2 edge line 3u wide | FR | IISR7 art. 114-4 | not checked | 2026-12-08 | A |
| Island kerbs | islands preferably raised with "bordures basses franchissables" (low mountable kerbs), white retroreflective at night | FR | IISR7 art. 117-2 | not checked | 2026-12-08 | A |
| Mini-roundabout island | mountable central island, edged by a broken T'2 line 3u wide | FR | IISR7 art. 117-2 (îlots circulaires) | not checked | 2026-12-08 | A |
| Kerb types in one city's standard | T2, T3, lowered T2 ("surbaissée"), A2, AC2, P1 | FR | ANGERS | not checked | 2026-12-08 | B |
| Kerb sizes | T2 15 × 25 cm, 1 m, about 84 kg; A2 15 × 20 cm; CS1 gutter 20 × 12 cm; NF EN 1340 with NF P 98-340/CN (S, not read) | FR | supplier snippets | – | 2026-12-08 | S |
| Kerb heights in the road regulation | no general height: heights appear only as thresholds (rows below; § 89 in geometry.md group 12) | PL | PL-2022, whole text searched | none stated | 2026-12-08 | A |
| Raised kerb instead of shoulders | streets may do without shoulders if the carriageway has a raised kerb ("wyniesionym krawężnikiem") | PL | PL-2022 § 23 ust. 4 | none stated | 2026-12-08 | A |
| Kerb ramps at crossings | "rampy krawężnikowe" across the whole crossing width; no steps except a kerb step for blind users | PL | PL-2022 § 36 ust. 2–3 | none stated | 2026-12-08 | A |
| Cycle lanes beside low kerbs | lane at least 1.25 m with no kerb or a kerb of at most 0.05 m; cycle-path widths may shrink where raised surroundings stand at most 0.05 m higher | PL | PL-2022 § 42 | none stated | 2026-12-08 | A |
| Cycle-path clearance | 0.50 m safety strips each side; 0.25 m where an adjoining raised element is over 0.05 m higher, in difficult conditions or on a bridge | PL | PL-2022 § 79 ust. 3 | none stated | 2026-12-08 | A |
| Mini roundabout | a traversable central island ("przejezdną wyspą środkową") | PL | PL-2022 § 58 | none stated | 2026-12-08 | A |
| Vertical and mountable curbs | vertical: face 152 mm (6 in) or higher; mountable: under 6 in, preferably 102 mm (4 in) or less, as higher ones can drag vehicles' undersides | US (TX) | TXDOT-4 4.10.12 | not checked | 2026-12-08 | A |
| Where curbs go | generally not on high-speed roads, except mountable curbs at the outer shoulder edge; rural: mountable only; suburban at 80 km/h (50 mph) or more: mountable | US (TX) | TXDOT-4 4.10.12, 4.10.12.1–2 | not checked | 2026-12-08 | A |
| Curb offset | 0.3–0.6 m (1–2 ft) from the lane edge | US (TX) | TXDOT-4 4.10.12.4 | not checked | 2026-12-08 | A |
| Curb classes | vertical: batter about 1:4, 102–203 mm (4–8 in) high; sloped: batter 2:3 or flatter, 76–152 mm (3–6 in), more easily mounted; curbs do not stop an errant vehicle, so a barrier is used where redirection is needed | US (CA) | CALTRANS Index 303.2 | not checked | 2026-12-08 | A |
| Curb types | vertical A1/A2/A3-6: 152 mm (6 in), to separate walkers, control parking and guard signal poles; sloped B1–B3: 152 or 102 mm (6 or 4 in), face 1:1½ or flatter, for islands and medians; B4: 76 mm (3 in), at ramp gores; D: 102 or 152 mm, islands at 72 km/h (45 mph) or more; E: a rolled gutter | US (CA) | CALTRANS Index 303.2 (1)–(7) | not checked | 2026-12-08 | A |
| Curb choice by speed | 56 km/h (35 mph) or less: A or B-6; 64 km/h (40 mph): B-6; 72 km/h (45 mph) or more: B-4 (islands also D); beside sidewalks A, A-6 and B-6 in the same speed steps; curb extensions A; bridges H, A3 or B3 | US (CA) | CALTRANS Table 303.1 | not checked | 2026-12-08 | A |
| Concrete curb section | 152 mm (6 in) wide at the top, 203 mm (8 in) at the base, 457 mm (18 in) deep; top front edge rounded to 25 mm (1 in); top falls 6 mm (1/4 in) to the front | US (NY) | NYC-SPEC 4.08.2 and following | not checked | 2026-12-08 | A |
| Curb reveal | 178 mm (7 in); 3–7 in for new buildings; lowered to 38 mm (1.5 in) at a curb cut (S, not read) | US (NY) | city web-page snippets | – | 2026-12-08 | S |
| Curb ramps | running slope at most 1:12; gutter and road counter slope at most 1:20; flares at most 1:10; top landing at least 915 mm (36 in); ramp, gutter and street meet at the same level | US | ADA 406.1–406.4 | not checked | 2026-12-08 | A |
| Level changes | up to 6.4 mm (1/4 in) may be vertical; 6.4–13 mm (1/4–1/2 in) bevelled at 1:2 or flatter | US | ADA 303.2–303.3 | not checked | 2026-12-08 | A |
| Sidewalk form | semi-flat is the rule: sidewalk 5 cm above the carriageway, kerb at least 15 cm; up to 25 cm for safety, on bridges and in tunnels; down to 5 cm behind planting strips | JP | MLIT-2005 Ⅰ-2(1)①–③ | not checked | 2026-12-08 | A |
| Median kerb | at most 25 cm | JP | MLIT-2005 Ⅰ-2(2) | not checked | 2026-12-08 | A |
| At crossings | level part about 1.5 m; 2 cm step to the carriageway; medians at crossings at road level or with a 2 cm step | JP | MLIT-2005 Ⅰ-3(1)–(2) | not checked | 2026-12-08 | A |
| Vehicle entrance (車両乗入れ部) | 5 cm step | JP | MLIT-2005 Ⅰ-4(1) | not checked | 2026-12-08 | A |
| Existing mount-up sidewalks | entrance ramp (すりつけ部) 75 cm deep for a 15 cm sidewalk; ramp slope at most 15% (10% with special kerbs); 5 cm step | JP | MLIT-2005 Ⅱ | not checked | 2026-12-08 | A |

National names, from the sources above:

| Country | Names |
|---|---|
| UK | kerb, upstand; half-battered (HB), bullnosed (BN), splayed (SP); dropper (transition); dropped or flush kerb; vehicle crossover; channel |
| DE | Bordstein; Hochbord (HB), Rundbord, Tiefbord (TB), Übergangsstein; Bordhöhe; Bordsteinabsenkung (StVO § 12). "Flachbord" was not met in the texts read |
| PL | krawężnik; wyniesiony krawężnik (raised); rampa krawężnikowa (kerb ramp). The lowered form (krawężnik obniżony) was not met in the texts read |
| FR | bordure de trottoir: types T (T2, T3), A (A2), AC, P; CS gutters (caniveaux); bordure basse franchissable; surbaissée (lowered) |
| NL | band, trottoirband, inritband or inritverloopband, verloopband; maaiveld (ground level) |
| US | curb; vertical (barrier) curb; mountable curb; reveal; curb cut; curb ramp; gutter |
| JP | 縁石 (kerb); マウントアップ (mount-up), セミフラット (semi-flat) and フラット (flat) sidewalks; 車両乗入れ部 (vehicle entrance); すりつけ部 (ramp) |

### A2. Edges without kerbs

Verges, hard strips, hard shoulders and unpaved shoulders are in geometry.md groups 2 and 12.

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Edge line | ordinary roads: broken T2 line, 3u wide; motorways without a hard shoulder: continuous, 3u; hard-shoulder line T4, 3u. u = 7.5 cm (motorways), 6 cm (main roads), 5 cm (others), so 15–22.5 cm (calc.) | FR | IISR7 art. 113, 114-4, line table | not checked | 2026-12-08 | A |
| Edge line | normal line 100–150 mm (4–6 in) wide; widening edge lines from 4 to 6 in helps safety | US | MUTCD 3A.04 and support text | not checked | 2026-12-08 | A |
| Edge drop-off | maintenance usually due once the drop exceeds 38–51 mm (1.5–2 in); drops from under 25 mm to 152 mm (1–6 in) or more occur | US | FHWA-SE, HRT-11-024 ch. 1 | not checked | 2026-12-08 | B |
| Drop-off at speed | a vertical drop of 64 mm (2.5 in) or more is a problem at 89–97 km/h (55–60 mph); with a 30° Safety Edge, drops up to 127 mm (5 in) can be crossed there | US | FHWA-SE, EDC-1 page | not checked | 2026-12-08 | B |
| Safety Edge | pavement edge shaped at about 30° instead of near vertical | US | FHWA-SE, Focus June 2011 | not checked | 2026-12-08 | B |
| Side slopes | front slope ideally 1V:6H or flatter; 1V:4H for maintenance; 1V:3H when constrained; 1V:2H only on header banks and ditch sides; barrier considered when steeper than 1V:3H; back slope 1V:4H or flatter; about 75% of encroachments stay within 9.1 m (30 ft) on 1V:6H | US (TX) | TXDOT-4 4.10.13, 4.10.13.3–4 | not checked | 2026-12-08 | A |
| Ditches | at least 152 mm (6 in) below the subgrade crown; 1V:10H or flatter between road and a guardrail on a slope; preferable maximum back slope for a V / trapezoid ditch, by front slope (Table 4-29): 1V:8H → 1V:3.5H / 1V:2.5H; 1V:6H → 1V:4H / 1V:3H; 1V:4H → 1V:6H / 1V:4H; 1V:3H → level / 1V:8H; trapezoid bottoms 1.2 m (4 ft) or wider | US (TX) | TXDOT-4 4.10.13, 4.12.7 | not checked | 2026-12-08 | A |
| Shoulder rumble strips | most common milled size: 406 mm across × 178 mm along the road × 13–16 mm deep, at 305 mm centres (16 × 7 × 0.5–0.625 in at 12 in); centreline strips 305 or 406 × 178 × 13 mm (12 or 16 × 7 × 0.5 in), lately 10 mm (0.375 in) deep; commonest offset from the edge line 152 mm (6 in) | US | FHWA-RS, Table 1 and survey text | not checked | 2026-12-08 | B |
| Delineators | reflector bottom about 1.22 m (4 ft) above the near road edge; 0.6–2.4 m (2–8 ft) outside the shoulder edge; 61–162 m (200–530 ft) apart on straights, 30 m (100 ft) on ramps | US | MUTCD 3G.04 | not checked | 2026-12-08 | A |
| Leitpfosten (Zeichen 620) | normally every 50 m, closer on curves | DE | STVO Anlage 4 Nr. 11 | none stated | 2026-12-08 | A |
| Leitpfosten in towns | "Leitpfosten sollen nur außerhalb geschlossener Ortschaften angeordnet werden" (only outside towns) | DE | VWV-STVO zu § 43 Abs. 3, Rn. 8 | none stated | 2026-12-08 | A |
| Hard shoulder status | the Seitenstreifen is not part of the carriageway (Fahrbahn) | DE | STVO § 2 Abs. 1 | none stated | 2026-12-08 | A |
| Edge lines and shoulders | edge lines P-7a and P-7b; motor vehicles may not cross P-7b onto the shoulder | PL | PL-SIGNS § 86 ust. 8 | none stated | 2026-12-08 | A |

### A3. Barriers and solid edges

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Barrier test vehicles | TB11 900 kg car, 100 km/h, 20°; TB21/22 1300 kg, 80 km/h, 8°/15°; TB31 1500 kg, 80 km/h, 20°; TB32 1500 kg, 110 km/h, 20°; TB41/42 10 t lorry, 70 km/h, 8°/15°; TB51 13 t bus, 70 km/h; TB61 16 t, 80 km/h; TB71 30 t and TB81 38 t, 65 km/h, 20° | EU | EN1317-2 Table 1 | © CEN, preview | 2026-12-08 | A |
| Containment levels | T1 = TB21; T2 = TB22; T3 = TB41 + TB21; N1 = TB31; N2 = TB32 + TB11; H1 = TB42 + TB11; H2 = TB51 + TB11; H3 = TB61 + TB11; H4a = TB71 + TB11; H4b = TB81 + TB11; L1–L4b add TB32 | EU | EN1317-2 Table 2 | © CEN, preview | 2026-12-08 | A |
| Impact severity | ASI class A ≤ 1.0, B ≤ 1.4, C ≤ 1.9; THIV ≤ 33 km/h | EU | EN1317-2 Table 3 | © CEN, preview | 2026-12-08 | A |
| Working width classes | W1 ≤ 0.6, W2 ≤ 0.8, W3 ≤ 1.0, W4 ≤ 1.3, W5 ≤ 1.7, W6 ≤ 2.1, W7 ≤ 2.5, W8 ≤ 3.5 m (the standard's table is not in the preview) | EU | UDV83, quoting EN 1317-2 | not checked | 2026-12-08 | C |
| Minimum containment | 80 km/h (50 mph) or more: normal N2, higher H1, very high H4a; below 80 km/h: N1, H1, H4a; severity level A or B | UK | CD 377 3.4, 3.5, 3.8 | OGL v3.0 | 2026-12-08 | A |
| Steel W-beam (Schutzplanke) | standard height 0.75 m; posts at 2 m in about half the impacts studied, 4 m in a third; about half the systems 70–79 cm high, a third 80 cm or more | DE | UDV83 | not checked | 2026-12-08 | C |
| Steel W-beam (guard fence) | rail top 787 mm (31 in), reset if off by more than 76 mm (3 in); posts every 1.905 m (6 ft 3 in); MGS 787 ± 25 mm (31 ± 1 in), deflection 0.6–1.5 m (24–60 in) | US (TX) | TXDOT-17 17.5.2.1–2, 17.3.1.2 | not checked | 2026-12-08 | A |
| Concrete barrier | TL-4 at least 914 mm (36 in) high; deflection 0 to under 0.3 m (1 ft); TL-4 considered where trucks are 10% or more | US (TX) | TXDOT-17 17.3.1.1 | not checked | 2026-12-08 | A |
| Concrete barrier heights | 815 mm (32 in) to redirect, 1070 mm (42 in) for tractor-trailers; New Jersey slope break about 330 mm (13 in), F-shape 254 mm (10 in) (S, not read) | US | FHWA memo snippets | – | 2026-12-08 | S |
| Concrete wall | a New Jersey wall cast in place, 81 cm high, in a test | DE | UDV83 | not checked | 2026-12-08 | C |
| Cable (wire rope) barrier | high-tension steel cables on weak posts with anchor terminals; used in medians against crossovers; no sizes given | US (TX) | TXDOT-17 17.3.1.3 | not checked | 2026-12-08 | A |
| Guardrail over a curb | curbs at a guardrail's foot lift the tyres on impact and can make vehicles vault it; a pickup vaulted with a 203 mm type A curb; lowering curbs from 152 to 102 mm helped; tested type G curb 102 mm high × 203 mm wide | US | MWRSF abstract and ch. 2 | not checked | 2026-12-08 | B |
| Barrier performance | ASI at most A (B in difficult conditions or for higher containment); working width within the space; on bridges at 90 km/h or less, deformation may reach the footway if 1.00 m stays free | PL | PL-2022 § 90 | none stated | 2026-12-08 | A |
| Clear zone or barrier | above 50 km/h a clear zone, or a barrier where none can be had | PL | PL-2022 § 26 | none stated | 2026-12-08 | A |
| Vehicle parapets | at least 1000 mm; 1500 mm beside cycleways and for very high containment; 1800 mm for horses and over railways | UK | CD 377 4.20–4.24 | OGL v3.0 | 2026-12-08 | A |
| Bridge verges | a raised verge with a kerb keeps wheels off the parapet; without a continuous kerb, kerb and verge slope down gradually on the approaches | UK | CD 377 4.32, 4.37 | OGL v3.0 | 2026-12-08 | A |
| Pedestrian parapets | pedestrian 1150 mm; cyclist 1500 mm (1800 mm over railways); equestrian 1800 mm; on a continuous 50 mm plinth or upstand | UK | CD 377 Table 8.6, 8.11 | OGL v3.0 | 2026-12-08 | A |
| Pedestrian guardrail | at least 1100 mm, preferably 1200 mm, with an upstand of at least 150 mm at the footway edge as a tapping rail; not for deterring kerbside parking | UK | IM 4.4; CD 377 8.24.1 | OGL v3.0 | 2026-12-08 | B |
| Crash cushions | before fixed objects that cannot be removed or made passively safe; level 110 above 80 km/h (50 mph), at least 100 at 80 km/h or less; bidirectional where struck from both sides; terminals facing traffic at 80 km/h or more: P4, energy absorbing | UK | CD 377 7.3–7.9, 5.4–5.6 | OGL v3.0 | 2026-12-08 | A |
| Crash cushion levels | 50, 80/1, 80, 100, 110: tests from 900 kg at 50 km/h head-on to 1500 kg at 110 km/h, with offset, 15° and side (15°, 165°) impacts; severity A: ASI ≤ 1.0, THIV ≤ 44 km/h head-on, ≤ 33 km/h side | EU | EN1317-3 Tables 1–3 | © CEN, preview | 2026-12-08 | A |
| Bollards | at least 1000 mm high, not linked by chains; as vehicle security barriers, gaps at most 1200 mm (TAL 2/13) | UK | IM 4.7 | OGL v3.0 | 2026-12-08 | B |
| Traffic wands (cycle lanes) | 80 mm diameter; TRL tested 1 m wands 2 m apart; spacing at least 2 m, 4 m where encroachment is unlikely, 8 m on hospital routes; lane 2 m (1.7 m absolute minimum), wands just inside the line | UK (London) | TFL-WAND 2.2.2, 3.2.2, 3.4.1–3.4.5 | not checked | 2026-12-08 | B |
| Armadillos, orcas, wands | armadillos (recycled PVC) 50, 90 or 130 mm high; orcas similar with a straight outer face; wands 800 mm high, 80 or 130 mm diameter | UK (London) | WF-GUIDE p. 36 | not checked | 2026-12-08 | B |
| Car-park wheel stops | rubber, 110 mm high × 560 mm long × 160 mm deep, used in pairs; heavy duty 150 mm high × 1000 mm long × 300 mm deep | UK | WS-1; WS-2 | not checked | 2026-12-08 | B |
| Other wheel stops | 75, 110 and 150 mm high in 1000 mm lengths; 102 × 1829 mm (4 × 72 in) (S, not read) | EU, US | manufacturer snippets | – | 2026-12-08 | S |
| Tunnel walkways | new tunnels without an emergency lane get emergency walkways, "elevated or not"; UK keeps a low-level verge for emergencies, and walkways for walkers and cyclists are raised and guarded or partitioned; no kerb height given | EU, UK | Dir. 2004/54/EC Annex I 2.3.1 (geometry.md); CD 352 2.27.1, 2.28 | see geometry.md | 2026-12-08 | A |

### A4. Where each kind is used (summary of the rows above)

| Place | Borders and sizes | From |
|---|---|---|
| Urban main street | full kerbs: UK at least 100 mm (laid 100–125), DE Hochbord 12–14 cm, NL about 12 cm, US 152 mm (6 in) or more, JP kerb 15 cm with a 5 cm semi-flat sidewalk; flush crossings (UK 6 mm, US same level, JP 2 cm, DE 3 cm S); bus kerbs 125–140 mm; guardrail 1.1–1.2 m; bollards 1.0 m with gaps up to 1.2 m; wands or armadillos on cycle lanes | A1, A3; geometry.md 9, 12 |
| Residential street | lower kerbs and many driveways: DE Tiefbord 2–3 cm, driveways 2–3 cm (S); UK crossovers 25 mm (S); JP entrances 5 cm; NL driveway transition kerbs; rules on pavement parking differ (A5) | A1, A5 |
| Rural road | no kerbs (TX rural: mountable only; PL: shoulders unless a raised kerb); edge lines 15–22.5 cm (FR) or 100–150 mm (US); drop-offs kept under 38–51 mm; slopes 1V:6H preferred; delineators every 50 m (DE) or 61–162 m at 1.2 m high (US); W-beam 0.75 m (DE) or 787 mm (US) where needed | A2, A3 |
| Motorway | hard shoulders (geometry.md 2); continuous edge line 3u without one (FR); shoulder rumble strips; barriers N2/H1/H4a at 80 km/h (50 mph) or more (UK), concrete 914 mm or more (US TL-4); cable barriers in medians; crash cushions level 110 | A2, A3 |
| Roundabout | islands with low mountable kerbs (FR); mini islands traversable (PL), 3–4 cm (DE) or dome up to 125 mm (UK); the centre island only for vehicles that cannot pass otherwise (DE) | A1, A5; geometry.md 5 |
| Car park | wheel stops 75–150 mm; DE Hochbord at 8–10 cm by verges, Tiefbord in parking areas; exam-yard kerb 15 cm (PL) | A1, A3; geometry.md 12 |
| Bridge | raised verge with kerb (UK); JP kerbs up to 25 cm; vehicle parapets at least 1000 mm (up to 1800 mm); pedestrian parapets 1150 mm on a 50 mm plinth | A1, A3 |
| Tunnel | walkways elevated or not (EU), low-level verge (UK), 1.00 m walkways (DE RAA, geometry.md 10); JP kerbs up to 25 cm; no walkway kerb height found | A1, A3; geometry.md 10 |

### A5. What driving tests and highway codes say

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Test: kerb faults | steering faults include "hitting the kerb"; turning left too close to or far from the kerb; parking outside the bay is unacceptable | UK | UK-DT1 | see situations.md | 2026-12-08 | B |
| Test: marking sheet | faults include "mounting the pavement" after over-steering, wheels on the pavement, parking too far from the kerb; reverse park: touching or driving over the pavement; pull up on the right "without touching it" | UK | UK-SHEET | see situations.md | 2026-12-08 | B |
| Hatched areas | broken border: should not enter unless necessary; solid border: MUST NOT enter except in an emergency | UK | UK-HC rule 130 | OGL v3.0 | 2026-12-08 | B |
| Pavements | MUST NOT drive on one except for lawful access or in an emergency; MUST NOT park on one in London (and Scotland), should not elsewhere unless signs allow | UK | UK-HC rules 145, 244 | OGL v3.0 | 2026-12-08 | B |
| Hard shoulder | MUST NOT use it except in an emergency or when directed; a running lane only when a speed limit shows above it; no stopping on it or the verge except in an emergency | UK | UK-HC rules 269, 271 | OGL v3.0 | 2026-12-08 | B |
| Dropped kerbs | no parking in front of a Bordsteinabsenkung | DE | STVO § 12 Abs. 3 Nr. 5 | none stated | 2026-12-08 | A |
| Parking at the edge | on the right Seitenstreifen or the right edge; on a Gehweg only where Zeichen 315 or a marking allows | DE | STVO § 12 Abs. 4, 4a | none stated | 2026-12-08 | A |
| Islands and hatched areas | a Sperrfläche (Zeichen 298) must not be used; a roundabout's centre island may be crossed only by vehicles that could not pass otherwise | DE | STVO Anlage 2 Nr. 72; Zeichen 215 with Zeichen 295 (Nr. 68) | none stated | 2026-12-08 | A |
| Hard shoulder | no stopping on the Autobahn, Seitenstreifen included; hard-shoulder running only under Zeichen 223.1–223.3 | DE | STVO § 18 Abs. 8; Anlage 2 | none stated | 2026-12-08 | A |
| Test: kerb | yard task fails on "najechać na krawężnik" (driving onto the kerb); on the road, parallel parking must not mount it | PL | PL-EXAM Annex 1 Table 3; Table 6 task 11 | see situations.md | 2026-12-08 | A |
| Footway parking | vehicles up to 2.5 t may stop or park with one side's wheels or the front axle on the footway, unless banned, if 1.5 m stays free and pedestrians are not hindered; wholly on the footway only where signed | PL | PL-PORD art. 47 ust. 1–2 | none stated | 2026-12-08 | A |
| Excluded area | P-21 "powierzchnia wyłączona": no entering, no stopping | PL | PL-SIGNS § 90 ust. 5 | none stated | 2026-12-08 | A |
| Test | the examiner judges "la démarche technique" (the method), not success; no explicit kerb criterion; manoeuvres along a kerb, line or shoulder | FR | FR-GUIDE | see situations.md | 2026-12-08 | B |
| Footway parking and hard shoulder | footway parking is "very obstructive" (R417-11, €135); driving on the hard shoulder €135 and 3 points; stopping there only in emergencies (R421-7) (S, not read: Légifrance refused automated requests) | FR | legal-advice snippets | – | 2026-12-08 | S |
| Pavement parking | drivers use the carriageway; to park they may use other parts, except the footway ("trottoir"), footpath, cycle, moped and bridle paths | NL | NL-RVV art. 10 lid 1 | none stated | 2026-12-08 | A |
| Test | backing "without striking the curb"; driving over the curb or onto the sidewalk is a critical error ("Strikes object") | US (CA) | CA-DPE | see situations.md | 2026-12-08 | B |
| Test | only "too far from curb"; no curb-strike item found | US (NY) | NY-SCORE | see situations.md | 2026-12-08 | B |
| Test: wheel off (脱輪) | a tyre touching the kerb: 10 points on the road, 5 on the course (not the left front wheel after parallel parking or a roadside stop); mounting or dropping off and stopping within about 1.5 m: 20 on the course; 1.5 m or more, or wheels onto a sidewalk, island, median or ditch: dangerous act (危) | JP | JP-NPA-2026 | see situations.md | 2026-12-08 | A |
| Test: contact | light contact with course obstacles 20 points; strong contact a dangerous act; entering the roadside strip (路側帯進入) 20 | JP | JP-NPA-2026 | see situations.md | 2026-12-08 | A |
| Sidewalks | where sidewalk or roadside strip is separated, vehicles use the roadway; they may cross a sidewalk only to reach premises, stopping first and not hindering walkers | JP | JP-RTA art. 17 para. 1–2 | not checked | 2026-12-08 | A |
| Parking at the edge | park along the left edge; where a roadside strip (路側帯) adjoins the roadway, stop and park inside it unless marked otherwise | JP | JP-RTA art. 47 para. 2–3 | not checked | 2026-12-08 | A |

### A6. The heights in bands, against the game's sedan (summary; game columns calc. from B1)

The sedan has 0.08 m of bump travel, 0.15 m of clearance and a 0.32 m wheel radius.

| Band | Real borders in it | The game's ray wheel (calc.) | A real car (rows above) |
|---|---|---|---|
| 0–6 mm | UK lowered kerbs and crossings; ADA vertical limit 6.4 mm; UK overrun areas (geometry.md 11) | spring force changes by at most 0.2 kN per corner; not felt | not felt |
| 6–30 mm | ADA bevel to 13 mm; JP crossings 2 cm; DE Tiefbord 2–3 cm; UK crossovers 25 mm (S); PL cycle step 0.01 m | step of 0.2–0.9 kN per corner for a tick; no retarding force | a small bump at any angle |
| 30–80 mm | JP entrances 5 cm; PL 0.05 m thresholds; DE Rundbord 6–8 cm; armadillos 50–90 mm; wheel stops 75 mm; drop-offs of 64 mm | full spring compression, up to 2.4 kN; no force against the motion | mountable slowly; a drop-off of 64 mm is a hazard at 89–97 km/h |
| 80–150 mm | UK upstands 100–125 mm; DE Hochbord 12–14 cm (8–10 by parking); NL 12 cm; bus kerbs 125–140 mm; wheel stops 110–150 mm; JP 15 cm; PL exam yard 15 cm | the step saturates at 2.4 kN and the wheel is drawn sunk by h − 0.08 m; the body box clears at rest but its nose sits about 0.07 m up under hard braking | stops a slow car (wheel stops); tyres punctured at 20–30 km/h hitting 90–110 mm kerbs at 30° |
| 150–320 mm | US vertical curbs from 152 mm (6 in), CA up to 203 mm (8 in); NYC 178 mm (S); JP kerbs up to 25 cm; special bus kerbs 220 mm | still climbs at once (wrong); the flat body box would strike if the kerb were solid | Hochbord "should hinder or prevent" driving over; curbs this high lift tyres into vaulting |
| above 0.32 m | W-beam 0.75–0.8 m; concrete 0.81–1.07 m; parapets 1.0–1.8 m; bollards from 1.0 m; wands 0.8–1.0 m; guardrail 1.1–1.2 m | no climb is possible; it needs a solid collider, which only the body box meets | stopped or redirected (EN 1317 tests) |

## Part B. How vehicle physics makes a border felt

### B1. The game's car (from reading the code, not from running it)

Paths are relative to `driving-simulator/`; "crate" is
`rapier3d-0.36.1/src/control/ray_cast_vehicle_controller.rs`, the version `Cargo.lock` pins (source
page: https://docs.rs/rapier3d/0.36.1/src/rapier3d/control/ray_cast_vehicle_controller.rs.html).

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| What carries the car | one rigid body with one box collider (the body); four wheels belong to Rapier's `DynamicRayCastVehicleController`, a port of Bullet's raycast vehicle, and have no colliders | game | crates/sim-core/src/vehicle/mod.rs:97-120; crate:1 | project code; crate Apache-2.0 | 2026-12-08 | B |
| Body box | 4.70 × 1.80 m in plan; bottom 0.15 m above the road at rest, top 1.45 m; centred between the axles, so 1.00 m overhang at each end (calc.); sides 0.12 m outboard of the wheel centres (calc., track 1.56 m) | game | vehicle/mod.rs:390-404; data/vehicles/sedan.toml:29-32, 37-38 | project code | 2026-12-08 | B |
| What counts as ground | every collider except the car's own body (the query filter excludes only the chassis). Today one box, 2 km square, whose top is the plane y = 0 | game | vehicle/mod.rs:328-335; crates/sim-core/src/world.rs:8-33 | project code | 2026-12-08 | B |
| Pavement and kerb | drawn 0.12 m high; drawing only, the physics ground stays the plane | game | game/streets.gd:1-5, 20 | project code | 2026-12-08 | B |
| How a wheel finds the ground | one ray per wheel, zero width, cast once per tick (60 Hz), from the wheel's hard point along the chassis's own down axis (−y), against every collider | game, Rapier | vehicle/mod.rs:108-119, 335; crate:334-341; crates/sim-core/src/lib.rs:59-61 | project code; Apache-2.0 | 2026-12-08 | B |
| Ray origin and length | hard point over the wheel centre, 0.45 m above the road at rest (calc.). Length = spring free length + radius: front 0.592 m, rear 0.545 m (calc.), so the ray ends 0.14 m (front) and 0.09 m (rear) below the road | game, Rapier | vehicle/mod.rs:28, 422-457; sedan.toml:28, 33-34, 39, 44, 47; crate:336 | project code; Apache-2.0 | 2026-12-08 | B |
| Suspension length from a hit | hit distance − wheel radius, clamped to rest ± maximum travel. For the sedan the floor is 0.05 m (the bump stop), 0.08 m below the static 0.13 m; the ceiling is never reached because the ray ends at rest + radius | Rapier, game | crate:367-376; vehicle/mod.rs:441-455 | Apache-2.0; project code | 2026-12-08 | B |
| Force direction | the spring force is pushed along the hit face's normal at the contact point, capped at m·g = 14.2 kN per wheel; friction acts in the plane normal to it, inside a friction circle sized by the spring force | Rapier, game | crate:363-364, 377, 446-454, 569-575, 643, 676-700; vehicle/mod.rs:450 | Apache-2.0; project code | 2026-12-08 | B |
| Damper | driven by the chassis's velocity at the contact point along the normal, not by the wheel's own motion: there is no wheel mass and no impact term | Rapier | crate:379-397, 519-531 | Apache-2.0 | 2026-12-08 | B |
| Droop | a wheel can hang only to the spring's free length: 0.142 m (front) and 0.095 m (rear) below its static position (calc.) | game | vehicle/mod.rs:422-457; crate:336, 398-404 | project code | 2026-12-08 | B |
| The road model | a lane's side is `Kerb`, `Lane` or `Median`; a kerb has no kind, height or width | game | crates/road-network/src/lib.rs:57-64 | project code | 2026-12-08 | B |

What that means for a 12 cm kerb and a 0.32 m wheel (all calc., from the lines above):

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Head-on approach | the ray sees the kerb only when the wheel centre is over the face. A real 0.32 m tyre meets a 0.12 m step's top edge 0.25 m earlier (√(r² − (r − h)²)), so the drawn tyre overlaps the kerb by up to 0.25 m with no force | game | calc. from crate:336-341 | – | 2026-12-08 | B |
| The climb | on the first tick past the edge the hit is 0.33 m down; the length would be 0.01 m and clamps at 0.05 m. The corner's spring force rises by 30 kN/m × 0.08 m = 2.4 kN (front 4.3 → 6.7 kN, rear 2.8 → 5.2 kN) at any speed. The wheel is drawn 0.04 m inside the kerb until the body rises, about a quarter of a ride period (about 0.2 s at 1.3–1.6 Hz) | game | calc. from crate:367-376, 500-531; sedan.toml:44, 47 | – | 2026-12-08 | B |
| Climbs at once? | yes: no force acts against the motion. Both the road and the kerb top have vertical normals, and the damper sees no jump because the chassis has not moved yet. A kerb at 50 km/h feels the same as at 5 km/h | game | calc. from crate:379-397, 446-454, 569-575 | – | 2026-12-08 | B |
| Lower kerbs | a step up to 0.08 m compresses the spring by its full height (force step 30 kN/m × h). Above 0.08 m the step saturates at 2.4 kN and the wheel is drawn sunk by h − 0.08 m: 0.07 m for a 15 cm kerb, 0.14 m for a 22 cm bus kerb | game | calc. | – | 2026-12-08 | B |
| Tyre side against the face | nothing stops it: no wheel collider, and the ray is at the wheel centre. A 0.21 m tyre runs 0.105 m into the face before its ray crosses the edge, then jumps to the top; along the edge it flickers between the two heights | game | calc. from vehicle/mod.rs:97-120; crate:334-341 | – | 2026-12-08 | B |
| Tilted ray on a face (quirk) | with the body rolled or pitched, a ray can hit a vertical face. The normal is then horizontal, 1/(n·d) is clipped to 10, and the spring pushes along the face normal with up to 14.2 kN: a shove, not a designed collision. At 3° of roll the ray leans 0.017 m at kerb-top height, so the face must lie within about 2 cm of the ray | game | calc. from crate:379-397, 446-454; vehicle/mod.rs:450 | – | 2026-12-08 | B |
| Dropping off a 12 cm kerb | the rear ray (0.095 m of droop) loses contact for a moment; the front (0.142 m) keeps it | game | calc. | – | 2026-12-08 | B |
| Body box and a kerb | at rest the box clears a 0.12 m kerb by 0.03 m. Under 1 g braking the nose drops about 0.08 m (2.9 kN load transfer, 0.048 m front compression, 2° pitch), so the box's front edge sits about 0.07 m up. A 15 cm kerb (Polish exam yard, geometry.md group 12) equals the clearance. The box is flat at 0.15 m from end to end, so its 1.0 m overhangs would strike kerbs that a real bumper swings over. Today nothing is solid, so it touches nothing | game | calc. from vehicle/mod.rs:390-404; sedan.toml | – | 2026-12-08 | B |
| Sampling at 60 Hz | a wheel's ray moves v/60 per tick: 0.23 m at 50 km/h, 0.15 m at 32 km/h. A raised strip narrower than that, crossed square, can fall between two samples and is never felt; ribbed rumble strips alias | game | calc. from lib.rs:59-61 | – | 2026-12-08 | B |

### B2. How other engines handle steps and kerbs

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Bullet `btRaycastVehicle` | one ray per wheel from the hard point along the suspension, length rest length + radius (lines 166–179); suspension length = hit − radius, clamped to rest ± maximum travel (193–205); a hit normal nearly across the suspension (denominator ≥ −0.1) has its inverse clipped to 10 (219–222). A step is felt only when the ray crosses its edge; cost one ray per wheel per step | Bullet | BULLET | not checked | 2026-12-08 | B |
| Rapier 0.36.1 | `DynamicRayCastVehicleController` is a port of Bullet's: the same ray, clamp and clipped inverse (B1); it offers no shape cast for wheels | Rapier | RAPIER, crate:334-406 | Apache-2.0 | 2026-12-08 | B |
| NVIDIA PhysX vehicles (5.4.1) | the road query "performs raycasts and sweeps" against the scene; by default a ray from the wheel top at full compression to the bottom at full droop; a sweep moves the wheel's cylinder instead and gives "better results but at increased computational cost" | PhysX | PHYSX: PxVehiclePhysXRoadGeometrySceneQueryComponent; tuning guide | not checked | 2026-12-08 | B |
| Unity WheelCollider | detection "by casting a ray from Center downwards through the local Y-axis"; the wheel has a radius and extends by the suspension distance; friction is computed apart from the physics engine (2019.4 manual; the 6.6 manual names no method) | Unity | UNITY | not checked | 2026-12-08 | B |
| Unreal Chaos vehicles | wheel sweep shape Raycast (fastest), Spherecast, or Shapecast (the wheel's collision shape, slowest), against simple or complex geometry (S, not read: the API page served no text) | Unreal | UE-CHAOS snippet | – | 2026-12-08 | S |
| CARLA (Unreal) | `use_sweep_wheel_collision`, off by default: "a simple raycast from the axis to the floor for each wheel"; on: "the full volume of the wheel is checked" | CARLA | CARLA, VehiclePhysicsControl | not checked | 2026-12-08 | B |
| BeamNG (soft body) | vehicles are nodes (mass points) joined by beams (springs); collision is "handled by nodes alone", and beams never collide; nodes meet the ground heightmap, static map meshes and other vehicles' triangles; wheel-centre nodes do not touch the world; node–triangle collision is the main cost, heightmap collision cheaper | BeamNG | BEAMNG, nodes page and physics page | not checked | 2026-12-08 | B |
| What it means (calc.) | ray wheels (Bullet, Rapier, Unity, Chaos and CARLA by default) feel a kerb only under the wheel centre, about 0.25 m late for a 0.12 m kerb (B1). A sweep of the wheel shape (PhysX, Chaos Shapecast, CARLA's option) meets the edge in time. A sweep still sets only the suspension, so the tyre side needs its own collider. A soft-body tyre meets the face with its nodes, at a far higher cost per step | – | calc. from the rows above and B1 | – | 2026-12-08 | B |

### B3. Kerb strikes in the real world

Evidence is thin: the tyre makers' pages give no speeds, and the standard tests are paywalled.

| Item | Value | Country | Source | Licence | Date read | Grade |
|---|---|---|---|---|---|---|
| Tyre maker advice | sidewall bulges come from driving over objects "like kerbs or speed bumps" too fast or at the wrong angle; damage depends on speed, angle and size; mounting a kerb can upset axle geometry | – | CONTI | not checked | 2026-12-08 | B |
| Tyre maker advice | a bulge may appear "when your vehicle drives onto a kerb, either from the front or at an angle"; avoid bumping kerbs; check the tyres after a hit | – | MICHELIN | not checked | 2026-12-08 | B |
| Kerb-strike test in a tyre patent | wheel driven onto a kerb at 30°, kerbs 90 and 110 mm; from 20 km/h, plus 5 km/h a pass, until puncture; the ordinary tyre punctured at 30 km/h on the 90 mm kerb and 20 km/h on the 110 mm kerb | – | PAT, examples | none stated | 2026-12-08 | B |
| Full-scale curb tests | ¾-ton pickups, live drivers, over a 102 mm high × 203 mm wide mountable curb at 64 and 100 km/h and 25°, to set the curb–tyre–suspension interaction for simulation | US | MWRSF abstract | not checked | 2026-12-08 | B |
| Wheel damage in a barrier crash | pickup at 103.2 km/h and 24.5° into guardrail over a curb: right-front tyre holed and rim damaged (from the barrier crash, not the curb alone) | US | MWRSF abstract, 6.4 | not checked | 2026-12-08 | B |
| Remounting an edge | smaller, lighter vehicles climb a steep pavement edge harder; the tyre scrubs; at high speed the climb is dangerous (A2: 64 mm at 89–97 km/h) | US | FHWA-SE, EDC-1 page | not checked | 2026-12-08 | B |
| Motoring club | any kerb knock can damage the sidewall and lead to a blowout; inspect after any hit | AU | RAA | not checked | 2026-12-08 | C |
| Alignment at low speed | hitting the kerb "even at 5 km/h" can affect wheel alignment (S, not read: not found on the page fetched) | AU | RAA snippet | – | 2026-12-08 | S |

## Not found

| What | Why | Where it may be |
|---|---|---|
| EN 1340 kerb classes; EN 1317-2 working-width table and exit box | paywalled; the previews stop before them | CEN copies (BSI, DIN, AFNOR) |
| DIN 483, RASt 06, RPS 2009, RABT, NF P 98-340/CN, CROW, AASHTO Green Book and Roadside Design Guide | paywalled or not fetched | publishers' shops |
| French legal texts (code de la route) | Légifrance refused automated requests (403) | legifrance.gouv.fr |
| FHWA memos on barrier heights; rumble-strip advisory T 5040.39 | highways.dot.gov and safety.fhwa.dot.gov returned 403; state copies 404 | FHWA by hand |
| California Vehicle Code (sidewalk parking and driving); Iowa DOT curb chapter | 403 to automated requests | leginfo.legislature.ca.gov; iowadot.gov |
| UK kerb data from Charcon; a council kerbing page; German BASt report V157 | 403, page gone, download failed | the makers and councils |
| Newer versions | CD 377 v5.0.1, CD 352 (2024), PoRD 2024 poz. 1251, the 2025 amendment of PL-2022 were not read | standardsforhighways.co.uk; isap.sejm.gov.pl |
| Roundabout truck aprons; kerb build-outs (curb extensions) | not found; only TfL bus boarders (geometry.md group 9) | NCHRP 672 and 1043; LTN 1/20 |
| Tunnel walkway kerb height | not in CD 352 or the EU directive | RABT (DE), PIARC |
| Car-park column (pillar) guards | not looked up beyond one search | IStructE car-park guide; maker data |
| Height of German Leitpfosten | not in StVO or VwV-StVO | RPS, TL-Leitpfosten |
| "Flachbord" as a kerb-unit type | not in the two German data sheets read | DIN 483; makers' data sheets |
| German test criterion on touching the kerb | FeV Annex 7 (situations.md, DE-FEV7) names the manoeuvres but no kerb criterion; the examiners' test directive was not read | Prüfungsrichtlinie (practical test directive) |
| Polish lowered kerb (krawężnik obniżony) | PL-2022 gives ramps and thresholds, no lowered-kerb height | municipal standards; PN-EN 1340 national practice |
| Planters and kerb separators (stepped or kerb-segregated cycle tracks) | not looked up; only wands, armadillos and orcas were read | LTN 1/20 ch. 6 (too large to fetch, see geometry.md); CROW |
| Step-barrier and New Jersey profile sizes | only the 81 cm wall (UDV83) and FHWA snippets (S) | FHWA barrier pages; RPS; makers' approvals |
| PROWAG (US public right-of-way accessibility rule, 2023) | not opened; the 2010 ADA standards were used | access-board.gov/prowag |
| UK and German edge-line widths | not looked up | TSRGD 2016 schedules (UK); RMS (DE) |
| US federal design figures (AASHTO, FHWA) | paywalled or refused; US rows rest on Texas and California manuals, MUTCD and ADA | AASHTO Green Book; FHWA |
| Dutch kerb rules and test criteria on kerbs | CROW is paywalled; only maker data read | CROW; CBR |
| Japanese 導流帯 (zebra zone) rules | in the signs order, not read | 道路標識、区画線及び道路標示に関する命令 |
| New York sidewalk rules (VTL) | not read | NY VTL § 1202 |
| BeamNG physics rate | not in the pages read | BeamNG technical documentation |
| Real kerb-strike speeds beyond the patent and the crash report | SAE J1981 road-hazard test and SAE papers 2005-01-1401 and 2008-01-0158 are paywalled | SAE Mobilus |
