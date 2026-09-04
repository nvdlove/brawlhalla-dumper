#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const APP_TITLE: &str = "Brawlhalla Dumper - Phase 6F";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Semantics,
    Powers,
    About,
}

struct App {
    root: PathBuf,
    status: Option<Value>,
    semantic_db: Option<Value>,
    power_kb: Option<Value>,
    tab: Tab,
    semantic_search: String,
    power_search: String,
    message: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);
        let root = detect_root();
        let mut app = Self {
            root,
            status: None,
            semantic_db: None,
            power_kb: None,
            tab: Tab::Dashboard,
            semantic_search: String::new(),
            power_search: String::new(),
            message: String::new(),
        };
        app.reload_files();
        app
    }

    fn reload_files(&mut self) {
        self.status = read_json_candidates(
            &self.root,
            &[
                "output/phase6/current/operator_status.json",
                "output/phase6a/operator_status.json",
                "output/phase5/release_acceptance/phase5_run.json",
                "operator_status.json",
            ],
        );
        self.semantic_db = read_json_candidates(
            &self.root,
            &["output/phase6d/semantic_db.json", "semantic_db.json"],
        );
        self.power_kb = read_json_candidates(
            &self.root,
            &["output/phase6e/power_kb.json", "power_kb.json"],
        );
        self.message = "Local evidence reloaded".into();
    }

    fn refresh_operator(&mut self) {
        let release = self.root.join("target/release/brawlhalla-dumper.exe");
        let debug = self.root.join("target/debug/brawlhalla-dumper.exe");
        let cli = if release.is_file() { release } else { debug };
        if !cli.is_file() {
            self.message = "CLI executable not found; showing sealed evidence only".into();
            return;
        }

        let out_dir = self.root.join("output/phase6/current");
        let _ = fs::create_dir_all(&out_dir);
        let args = [
            "operator".to_string(),
            "status".to_string(),
            "--out-dir".to_string(),
            out_dir.to_string_lossy().into_owned(),
            "--pretty".to_string(),
        ];
        match Command::new(cli).args(args).status() {
            Ok(status) if status.success() => {
                self.reload_files();
                self.message = "Live read-only status refreshed".into();
            }
            Ok(status) => self.message = format!("Operator status exited with {status}"),
            Err(error) => self.message = format!("Unable to run operator status: {error}"),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("n")
                    .size(24.0)
                    .strong()
                    .color(Color32::from_rgb(244, 114, 182)),
            );
            ui.label(RichText::new("Brawlhalla Dumper").size(20.0).strong());
            ui.label(RichText::new("6F").color(Color32::from_gray(150)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Refresh").clicked() {
                    self.refresh_operator();
                }
                ui.label(
                    RichText::new("READ ONLY")
                        .strong()
                        .color(Color32::from_rgb(134, 239, 172)),
                );
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            tab_button(ui, &mut self.tab, Tab::Dashboard, "Dashboard");
            tab_button(ui, &mut self.tab, Tab::Semantics, "Semantic Explorer");
            tab_button(ui, &mut self.tab, Tab::Powers, "PowerType Explorer");
            tab_button(ui, &mut self.tab, Tab::About, "About");
        });
    }

    fn dashboard(&mut self, ui: &mut egui::Ui) {
        ui.heading("Runtime readiness");
        ui.add_space(8.0);

        let state = self
            .status
            .as_ref()
            .and_then(|value| value.get("state").and_then(Value::as_str))
            .or_else(|| {
                self.status
                    .as_ref()
                    .and_then(|value| value.get("verdict").and_then(Value::as_str))
            })
            .unwrap_or("UNKNOWN");
        let build = self
            .status
            .as_ref()
            .and_then(|value| {
                value
                    .pointer("/build/anchor_profile_status")
                    .and_then(Value::as_str)
                    .or_else(|| value.pointer("/build/status").and_then(Value::as_str))
                    .or_else(|| {
                        value
                            .pointer("/current_build/profile")
                            .and_then(Value::as_str)
                    })
            })
            .or_else(|| {
                self.status
                    .as_ref()
                    .and_then(|value| value.get("anchor_profile_status").and_then(Value::as_str))
            })
            .unwrap_or("unknown");
        let classes = self
            .semantic_db
            .as_ref()
            .and_then(|value| value.pointer("/summary/classes").and_then(Value::as_u64))
            .unwrap_or(0);
        let symbols = self
            .semantic_db
            .as_ref()
            .and_then(|value| value.pointer("/summary/symbols").and_then(Value::as_u64))
            .unwrap_or(0);

        ui.horizontal_wrapped(|ui| {
            metric_card(ui, "STATE", state, state_color(state));
            metric_card(ui, "BUILD", build, Color32::from_rgb(147, 197, 253));
            metric_card(ui, "CLASSES", &classes.to_string(), Color32::WHITE);
            metric_card(ui, "SEMANTICS", &symbols.to_string(), Color32::WHITE);
        });

        ui.add_space(18.0);
        ui.heading("PowerType coverage");
        let authenticated = self
            .power_kb
            .as_ref()
            .and_then(|value| {
                value
                    .pointer("/coverage/authenticated_population_count")
                    .and_then(Value::as_u64)
            })
            .unwrap_or(0);
        let identified = self
            .power_kb
            .as_ref()
            .and_then(|value| {
                value
                    .pointer("/coverage/identified_catalog_count")
                    .and_then(Value::as_u64)
            })
            .unwrap_or(0);
        let fraction = if authenticated == 0 {
            0.0
        } else {
            identified as f32 / authenticated as f32
        };
        ui.label(
            RichText::new(format!(
                "{identified} / {authenticated} PowerTypes identified in the property catalog"
            ))
            .strong(),
        );
        ui.add(egui::ProgressBar::new(fraction).show_percentage());
        ui.label(
            RichText::new(
                "Authenticated population and identified property coverage are intentionally distinct. Missing identity rows are not presented as nonexistent powers.",
            )
            .color(Color32::from_gray(165)),
        );

        ui.add_space(18.0);
        ui.heading("Semantic confidence");
        if let Some(db) = &self.semantic_db {
            for semantic in db
                .get("semantic_types")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let name = semantic
                    .get("semantic_name")
                    .and_then(Value::as_str)
                    .unwrap_or("?");
                let qname = semantic
                    .get("runtime_qname")
                    .and_then(Value::as_str)
                    .unwrap_or("?");
                let confidence = semantic
                    .get("confidence")
                    .and_then(Value::as_str)
                    .unwrap_or("UNRESOLVED");
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).strong());
                    ui.label(
                        RichText::new(qname)
                            .monospace()
                            .color(Color32::from_gray(170)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(confidence).color(confidence_color(confidence)));
                    });
                });
                ui.separator();
            }
        }
    }

    fn semantics(&mut self, ui: &mut egui::Ui) {
        ui.heading("Semantic Explorer");
        ui.add(
            egui::TextEdit::singleline(&mut self.semantic_search)
                .hint_text("Search semantic id, group, or root..."),
        );
        ui.add_space(8.0);
        let needle = self.semantic_search.trim().to_lowercase();
        let Some(db) = &self.semantic_db else {
            ui.label("Canonical semantic database not found.");
            return;
        };

        let mut shown = 0usize;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for symbol in db
                .get("symbols")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = symbol.get("id").and_then(Value::as_str).unwrap_or("");
                let group = symbol.get("group").and_then(Value::as_str).unwrap_or("");
                let root = symbol.get("root").and_then(Value::as_str).unwrap_or("");
                if !needle.is_empty()
                    && !format!("{id} {group} {root}")
                        .to_lowercase()
                        .contains(&needle)
                {
                    continue;
                }
                shown += 1;
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(id).strong().monospace());
                        ui.label(RichText::new(group).color(Color32::from_rgb(244, 114, 182)));
                    });
                    ui.label(format!("Root: {root}   Access: read_only"));
                });
                if shown >= 250 {
                    break;
                }
            }
        });
        ui.label(
            RichText::new(format!("Showing {shown} matching semantic symbols"))
                .color(Color32::from_gray(150)),
        );
    }

    fn powers(&mut self, ui: &mut egui::Ui) {
        ui.heading("PowerType Explorer");
        ui.add(egui::TextEdit::singleline(&mut self.power_search).hint_text("PowerID or name..."));
        let Some(kb) = &self.power_kb else {
            ui.label("PowerType knowledge base not found.");
            return;
        };

        let needle = self.power_search.trim().to_lowercase();
        let numeric = self.power_search.trim().parse::<u64>().ok();
        let mut shown = 0usize;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for power in kb
                .get("powers")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = power.get("power_id").and_then(Value::as_u64).unwrap_or(0);
                let name = power.get("name").and_then(Value::as_str).unwrap_or("");
                if !needle.is_empty()
                    && numeric != Some(id)
                    && !name.to_lowercase().contains(&needle)
                {
                    continue;
                }
                shown += 1;
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("#{id}")).monospace().strong());
                        ui.label(RichText::new(name).strong());
                    });
                    if let Some(propagation) = power.get("propagation") {
                        ui.label(format!(
                            "Collision target: {}   Mirror impulse: {}   Same source: {}   Same target mode: {}",
                            propagation["use_collision_as_target_pos"],
                            propagation["mirror_impulse_offset"],
                            propagation["combo_use_same_source_pos"],
                            propagation["combo_use_same_target_pos_mode"]
                        ));
                    }
                });
                if shown >= 250 {
                    break;
                }
            }
        });
        if shown == 0 && !needle.is_empty() {
            ui.label(
                RichText::new(
                    "No identified property-catalog match. This does not imply the PowerID is absent from the authenticated 3,709-object population.",
                )
                .color(Color32::from_rgb(253, 186, 116)),
            );
        }
    }

    fn about(&mut self, ui: &mut egui::Ui) {
        ui.heading("Phase 6F operator UI");
        ui.label(
            "A read-only presentation layer over frozen Phase 5 and Phase 6A-6E machine-readable contracts.",
        );
        ui.add_space(8.0);
        ui.label(format!("Evidence root: {}", self.root.display()));
        ui.label(
            "No memory writes, code injection, hooks, gameplay automation, anti-cheat evasion, or enforcement bypass are exposed by this UI.",
        );
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(8.0);
            self.top_bar(ui);
            ui.add_space(8.0);
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.message).color(Color32::from_gray(150)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label("Phase 6F | read-only");
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            match self.tab {
                Tab::Dashboard => self.dashboard(ui),
                Tab::Semantics => self.semantics(ui),
                Tab::Powers => self.powers(ui),
                Tab::About => self.about(ui),
            }
        });
    }
}

fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(16, 18, 23);
    visuals.window_fill = Color32::from_rgb(20, 22, 28);
    visuals.extreme_bg_color = Color32::from_rgb(10, 12, 16);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(48, 52, 62));
    visuals.selection.bg_fill = Color32::from_rgb(190, 70, 125);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    ctx.set_style(style);
}

fn tab_button(ui: &mut egui::Ui, current: &mut Tab, tab: Tab, label: &str) {
    if ui.selectable_label(*current == tab, label).clicked() {
        *current = tab;
    }
}

fn metric_card(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    egui::Frame::group(ui.style())
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_min_width(145.0);
            ui.label(
                RichText::new(label)
                    .size(11.0)
                    .color(Color32::from_gray(145)),
            );
            ui.label(RichText::new(value).size(19.0).strong().color(color));
        });
}

fn state_color(state: &str) -> Color32 {
    match state {
        "READY" | "PASS" => Color32::from_rgb(134, 239, 172),
        "WAITING" | "waiting_for_active_gameplay" => Color32::from_rgb(253, 224, 71),
        "DRIFTED" | "FAIL" => Color32::from_rgb(248, 113, 113),
        _ => Color32::from_gray(190),
    }
}

fn confidence_color(confidence: &str) -> Color32 {
    match confidence {
        "CONFIRMED" | "CONFIRMED_CURRENT_BUILD" => Color32::from_rgb(134, 239, 172),
        "STRUCTURALLY_MATCHED" => Color32::from_rgb(147, 197, 253),
        "PROVISIONAL" => Color32::from_rgb(253, 224, 71),
        "STALE" => Color32::from_rgb(248, 113, 113),
        _ => Color32::from_gray(170),
    }
}

fn read_json_candidates(root: &Path, relative_paths: &[&str]) -> Option<Value> {
    for relative in relative_paths {
        let path = root.join(relative);
        if let Ok(bytes) = fs::read(&path) {
            let slice = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
            if let Ok(value) = serde_json::from_slice(slice) {
                return Some(value);
            }
        }
    }
    None
}

fn detect_root() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("Cargo.toml").is_file() {
            return cwd;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor.join("Cargo.toml").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
