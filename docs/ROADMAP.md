# Hainbuch CAM — Entwicklungs-Roadmap

Dieses Repository ist für den schrittweisen Ausbau von **Hainbuch CAM** als eigenständige CNC-Fertigungssoftware vorgesehen (nach Abschluss der nächsten Ausbaustufen von [Hainbuch CAD](https://github.com/server-elo/hainbuch-cad)).

## Phase 1 — Fundament (abgeschlossen)
- [x] Eigenständiges Rust-Workspace-Repository (`hainbuch-cam`)
- [x] Direkter B-Rep-Import (`.hcad`, `.step`, `.iges`, `.brep`, `.stl`) über `hainbuch-core` / OpenCASCADE
- [x] CLI (`hainbuch-cam`) mit Postprozessoren für **Fanuc 31i / ISO**, **Siemens 840D** und **Heidenhain TNC**
- [x] Automatische Bohrungs-, Taschen- und ISO-Gewinde-Erkennung inkl. 3+2-Schwenkbearbeitung

## Phase 2 — Eigenständige Desktop-App (`hainbuch-cam-app`)
- [ ] Dedizierte Werkstatt-GUI (`Hainbuch CAM.app` / `HainbuchCAM.exe`) ohne CAD-Modellierungsballast
- [ ] Setup-Manager: Rohteil (Quader, Zylinder, Gussteil-STEP), Werkstücknullpunkt (G54–G59) & Spannmittel/Spannfutter
- [ ] Editierbare Werkzeug- & Schnittdatenbibliothek (JSON/CSV, VHM/HSS, Schnittgeschwindigkeit `vc`, Zahnvorschub `fz`)

## Phase 3 — Echte 3D-Abtragsimulation & Maschinen-Sicherheit
- [ ] Hochauflösende 3D-Dexel-/Voxel-Restmaterial-Simulation (Ablösung des groben 48×48-Höhenfelds)
- [ ] Vollständige 3D-Kollisionsprüfung für Schneide, Schaft, Werkzeughalter, Spindel, Spannmittel und Maschinentisch
- [ ] Verfahrweg-, Achslimit- und Singularitätsprüfung für 3-, 3+2- und 5-Achs-Maschinen

## Phase 4 — Drehen, Mill-Turn & 5-Achs-Simultan
- [ ] 2-Achs-Drehen (Planen, Schruppen, Schlichten, Einstechen, Gewindedrehen G76/CYCLE97)
- [ ] Angetriebene Werkzeuge / Mill-Turn (C-/Y-Achse)
- [ ] 5-Achs-Simultan-Fräsen (Swarf, Flowline, Kollisions-Ausweichwinkel)
- [ ] Verifizierte, maschinenspezifische Postprozessor-Profile mit Referenz-Testsuite
