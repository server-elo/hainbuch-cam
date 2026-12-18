//! Hainbuch CAM — Standalone CNC Toolpath & Postprocessor CLI.
//!
//! Opens native `.hcad`, `.hcproj`, `.step`, `.iges`, `.brep`, and `.stl` models
//! directly via the shared OpenCASCADE B-Rep kernel from `hainbuch-cad` and generates
//! CNC programs for Fanuc 31i / ISO, Siemens Sinumerik 840D, and Heidenhain TNC.

use hainbuch_core::cam::{generate_cam_program, CamConfig, PostProcessor};
use hainbuch_core::{FeatureKind, PartDocument};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Sample {
        post: PostProcessor,
        out: Option<PathBuf>,
    },
    Generate {
        input: PathBuf,
        post: PostProcessor,
        out: Option<PathBuf>,
    },
    Inspect {
        input: PathBuf,
    },
}

fn parse_post(s: &str) -> Result<PostProcessor, String> {
    match s.to_ascii_lowercase().as_str() {
        "fanuc" | "iso" => Ok(PostProcessor::IsoFanuc),
        "siemens" | "840d" | "sinumerik" => Ok(PostProcessor::Siemens840D),
        "heidenhain" | "tnc" => Ok(PostProcessor::HeidenhainTnc),
        other => Err(format!(
            "Unbekannter Postprozessor '{other}'. Erlaubt: fanuc, siemens, heidenhain"
        )),
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        return Ok(Command::Help);
    }
    match args[0].as_str() {
        "sample" => {
            let mut post = PostProcessor::IsoFanuc;
            let mut out = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--post" => {
                        i += 1;
                        let val = args.get(i).ok_or("--post erwartet einen Wert")?;
                        post = parse_post(val)?;
                    }
                    "--out" | "-o" => {
                        i += 1;
                        let val = args.get(i).ok_or("--out erwartet einen Dateipfad")?;
                        out = Some(PathBuf::from(val));
                    }
                    other => return Err(format!("Unbekanntes Argument: {other}")),
                }
                i += 1;
            }
            Ok(Command::Sample { post, out })
        }
        "generate" => {
            let input = args
                .get(1)
                .map(PathBuf::from)
                .ok_or("generate erwartet eine Eingabedatei (.hcad/.step/.iges/.brep/.stl)")?;
            let mut post = PostProcessor::IsoFanuc;
            let mut out = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--post" => {
                        i += 1;
                        let val = args.get(i).ok_or("--post erwartet einen Wert")?;
                        post = parse_post(val)?;
                    }
                    "--out" | "-o" => {
                        i += 1;
                        let val = args.get(i).ok_or("--out erwartet einen Dateipfad")?;
                        out = Some(PathBuf::from(val));
                    }
                    other => return Err(format!("Unbekanntes Argument: {other}")),
                }
                i += 1;
            }
            Ok(Command::Generate { input, post, out })
        }
        "inspect" => {
            let input = args
                .get(1)
                .map(PathBuf::from)
                .ok_or("inspect erwartet eine Eingabedatei")?;
            Ok(Command::Inspect { input })
        }
        other => Err(format!(
            "Unbekannter Befehl '{other}'. Nutze: sample | generate | inspect | help"
        )),
    }
}

fn load_document(path: &Path) -> Result<PartDocument, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "hcad" | "hcpart" | "json" => {
            let text =
                std::fs::read_to_string(path).map_err(|e| format!("Lesefehler {path:?}: {e}"))?;
            serde_json::from_str::<PartDocument>(&text)
                .map_err(|e| format!("Ungueltiges .hcad JSON: {e}"))
        }
        "step" | "stp" | "iges" | "igs" | "brep" | "brp" | "stl" => {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Import_Teil");
            let mut doc = PartDocument::empty(stem);
            doc.push_feature(
                format!("Import_{stem}"),
                FeatureKind::ImportedStep {
                    path: path.to_path_buf(),
                },
            );
            Ok(doc)
        }
        _ => Err(format!(
            "Nicht unterstuetzte Dateiendung '.{ext}'. Erlaubt: .hcad, .step, .iges, .brep, .stl"
        )),
    }
}

fn run_cam(doc: &PartDocument, post: PostProcessor) -> Result<String, String> {
    let eval = doc.rebuild(0.05);
    let mesh = &eval.mesh;
    if eval.solid.is_none() || mesh.positions.is_empty() {
        return Err("Kein gueltiger 3D-Volumenkoerper fuer CAM gefunden".into());
    }
    let cfg = CamConfig {
        post_processor: post,
        ..Default::default()
    };
    let plan = generate_cam_program(doc, mesh, &eval.mass_props, &cfg);
    Ok(plan.gcode)
}

fn print_help() {
    println!(
        "Hainbuch CAM v{} — Standalone CNC CAM & Postprocessor\n\
         \n\
         Befehle:\n\
           hainbuch-cam sample [--post fanuc|siemens|heidenhain] [--out <datei.nc>]\n\
           hainbuch-cam generate <datei.hcad|.step|.iges|.brep|.stl> [--post fanuc|siemens|heidenhain] [--out <datei.nc>]\n\
           hainbuch-cam inspect <datei.hcad|.step|.iges|.brep|.stl>\n\
         \n\
         Hinweis: Erzeugter NC-Code ist als unverified Draft gekennzeichnet und muss vor realer\n\
         Maschinenausfuehrung in einer zertifizierten CNC-Simulation geprueft werden.",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = match parse_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Fehler: {e}");
            std::process::exit(2);
        }
    };

    match cmd {
        Command::Help => print_help(),
        Command::Sample { post, out } => {
            let doc = PartDocument::sample_hainbuch_flange();
            match run_cam(&doc, post) {
                Ok(nc) => write_or_print(&nc, out.as_deref()),
                Err(e) => {
                    eprintln!("CAM-Fehler: {e}");
                    std::process::exit(1);
                }
            }
        }
        Command::Generate { input, post, out } => {
            let doc = match load_document(&input) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("Ladefehler: {e}");
                    std::process::exit(1);
                }
            };
            match run_cam(&doc, post) {
                Ok(nc) => write_or_print(&nc, out.as_deref()),
                Err(e) => {
                    eprintln!("CAM-Fehler: {e}");
                    std::process::exit(1);
                }
            }
        }
        Command::Inspect { input } => {
            let doc = match load_document(&input) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("Ladefehler: {e}");
                    std::process::exit(1);
                }
            };
            let eval = doc.rebuild(0.05);
            let out = serde_json::json!({
                "name": doc.name,
                "volume_mm3": eval.mass_props.volume_mm3,
                "faces": eval.mesh.faces.len(),
                "detected_threads": eval.detected_threads.len(),
                "diagnostics": eval.diagnostics.len(),
            });
            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
        }
    }
}

fn write_or_print(nc: &str, out: Option<&Path>) {
    if let Some(p) = out {
        if let Err(e) = std::fs::write(p, nc) {
            eprintln!("Schreibfehler {p:?}: {e}");
            std::process::exit(1);
        }
        println!(
            "NC-Programm geschrieben: {} ({} Bytes)",
            p.display(),
            nc.len()
        );
    } else {
        print!("{nc}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_sample_and_postprocessors() {
        let args: Vec<String> = ["sample", "--post", "siemens", "--out", "test.nc"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            parse_args(&args).unwrap(),
            Command::Sample {
                post: PostProcessor::Siemens840D,
                out: Some(PathBuf::from("test.nc")),
            }
        );
        assert!(parse_post("unknown").is_err());
    }

    #[test]
    fn sample_cam_generates_valid_nc_for_all_three_controllers() {
        let doc = PartDocument::sample_hainbuch_flange();
        let fanuc = run_cam(&doc, PostProcessor::IsoFanuc).expect("fanuc");
        let siemens = run_cam(&doc, PostProcessor::Siemens840D).expect("siemens");
        let hh = run_cam(&doc, PostProcessor::HeidenhainTnc).expect("heidenhain");

        assert!(fanuc.contains("G90"));
        assert!(siemens.contains("CYCLE"));
        assert!(hh.contains("BEGIN PGM"));
    }
}
