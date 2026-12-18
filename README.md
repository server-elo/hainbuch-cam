# Hainbuch CAM

**Eigenständiges CNC-CAM-System** aus der **Hainbuch CAD / CAM**-Plattform (Rust + OpenCASCADE B-Rep-Kern).

Dieses Repository ist bewusst von [**Hainbuch CAD**](https://github.com/server-elo/hainbuch-cad) getrennt, damit Konstruktion (CAD) und CNC-Fertigung (CAM) unabhängig voneinander entwickelt, getestet und in der Werkstatt ausgerollt werden können.

## Architektur

* Nutzt die exakte OpenCASCADE-B-Rep-Geometrie, Gewinde-Erkennung und Postprozessoren aus `hainbuch-cad` (über gemeinsame Rust-Crates).
* Öffnet direkt **`.hcad`**, **`.STEP`**, **`.IGES`**, **`.BREP`** und **`.STL`** ohne verlustbehaftete Konvertierung.
* Unterstützt derzeit 3 CNC-Steuerungen (inkl. 3+2-Schwenkbearbeitung & Gewindebohren):
  * **Fanuc 31i / ISO** (`G68.2` + `G53.1`, `G84`, `G83`)
  * **Siemens Sinumerik 840D** (`CYCLE800`, `CYCLE83`, `CYCLE84`)
  * **Heidenhain TNC** (`CYCL DEF 7.0`, `PLANE SPATIAL`, `CYCL DEF 200` / `207`)

> **Sicherheitshinweis:** Alle aktuell erzeugten NC-Programme sind als **Entwurf (Draft)** gekennzeichnet und müssen vor realer Maschinenausführung in einer zertifizierten Maschinen-/Kollisionssimulation geprüft werden.

## Schnellstart

```bash
# Beispiel-NC-Programm (Siemens 840D) erzeugen
cargo run --release -- sample --post siemens --out flansch_840d.mpf

# Eigenes CAD-Modell (.hcad oder .step) analysieren & NC-Code erzeugen
cargo run --release -- inspect teil.step
cargo run --release -- generate teil.step --post heidenhain --out teil.h

# Tests ausführen
cargo test --workspace
```

## Roadmap

Siehe [docs/ROADMAP.md](docs/ROADMAP.md) für die geplanten Ausbaustufen (Drehen / Mill-Turn, echte 3D-Dexel-/Voxel-Abtragsimulation, Werkzeug- & Halter-Kollisionsprüfung, Maschinenkinematik und eigenständige Desktop-GUI `Hainbuch CAM`).

## Lizenz

Dual-lizenziert unter **MIT** ([LICENSE-MIT](LICENSE-MIT)) oder **Apache-2.0** ([LICENSE-APACHE](LICENSE-APACHE)). Siehe [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) für Drittanbieter-Lizenzen (u. a. OpenCASCADE LGPL-2.1).
