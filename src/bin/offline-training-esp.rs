#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use clap::Parser;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2, WindowLevel};
use serde_json::Value;
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ};

const EXPECTED_AIR_SHA256: &str = "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4";
const LEGACY_ABC_SHA256: &str = "ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e";
const SCRAMBLED_ABC_SHA256: &str = "ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6";

const GAME_SETTINGS_OFFSET: u64 = 0x540;
const GAME_ROSTER_OFFSET: u64 = 0x580;
const GAME_CONTROLLED_ENTITY_OFFSET: u64 = 0x600;
const GAME_SETTINGS_SCORING_TYPE_OFFSET: u64 = 0x58;
const SCORING_TYPE_ID_OFFSET: u64 = 0x8C;
const TRAINING_SCORING_ID: u32 = 8;

const VECTOR_DATA_OFFSET: u64 = 0x38;
const VECTOR_LEN_OFFSET: u64 = 0x40;
const TRACED_LIST_ENTRIES_OFFSET: u64 = 0x10;
const MAX_ROSTER: u32 = 64;

const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
const ENTITY_GAME_BACKREF_OFFSET: u64 = 0x518;
const CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA: u64 = 0xD43BE0;
const CURRENT_VECTOR_SMASH_SECRET_RVA: u64 = 0x120B710;

const POSITION_STORE_NUMBER_VECTOR_OFFSET: u64 = 0x20;
const NUMBER_VECTOR_BACKING_OFFSET: u64 = 0x38;
const NUMBER_VECTOR_LENGTH_OFFSET: u64 = 0x48;
const NUMBER_VECTOR_BACKING_COOKIE_OFFSET: u64 = 0x00;
const NUMBER_VECTOR_BACKING_VALUES_OFFSET: u64 = 0x08;
const EXPECTED_POSITION_REGISTER_COUNT: u32 = 32;

const CAMERA_SHAKE_OFFSET: u64 = 0x48;
const CAMERA_CURRENT_BOUNDS_OFFSET: u64 = 0x68;
const CAMERA_SCREEN_WIDTH_OFFSET: u64 = 0x98;
const CAMERA_SCREEN_HEIGHT_OFFSET: u64 = 0xA8;

const POWER_HANDLER_ACTIVE_POWER_OFFSET: u64 = 0xE8;
const ACTIVE_POWER_TYPE_OFFSET: u64 = 0xE8;
const POWER_TYPE_ID_OFFSET: u64 = 0x2C;

#[derive(Parser, Debug, Clone)]
#[command(name = "offline-training-esp", about = "Read-only Training Mode gameplay visualizer")]
struct Args {
    #[arg(long, default_value = "output/offline_esp/rebind_current/fingerprint.json")]
    fingerprint: PathBuf,
    #[arg(long, default_value = "output/offline_esp/rebind_current/snapshot.json")]
    snapshot: PathBuf,
    #[arg(long, default_value_t = 682.0)]
    x: f32,
    #[arg(long, default_value_t = 386.0)]
    y: f32,
    #[arg(long, default_value_t = 1234.0)]
    width: f32,
    #[arg(long, default_value_t = 685.0)]
    height: f32,
    #[arg(long, default_value_t = 16)]
    poll_ms: u64,
}

#[derive(Clone, Copy)]
struct EntityLayout {
    entity_id: u64,
    team_id: u64,
    damage: u64,
    position_x_register: u64,
    position_y_register: u64,
    position_store: u64,
    power_handler: u64,
}

const LEGACY_LAYOUT: EntityLayout = EntityLayout {
    entity_id: 0x264,
    team_id: 0x1C4,
    damage: 0x5D8,
    position_x_register: 0x208,
    position_y_register: 0x080,
    position_store: 0x3E0,
    power_handler: 0x4C8,
};

const SCRAMBLED_LAYOUT: EntityLayout = EntityLayout {
    entity_id: 0x268,
    team_id: 0x1B4,
    damage: 0x5D8,
    position_x_register: 0x20C,
    position_y_register: 0x068,
    position_store: 0x2E0,
    power_handler: 0x4C8,
};

struct ProcessHandle(HANDLE);

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseHandle(self.0) };
        }
    }
}

impl ProcessHandle {
    fn open(pid: u32) -> Result<Self, String> {
        let h = unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if h.is_null() {
            Err(format!("OpenProcess failed for PID {pid}"))
        } else {
            Ok(Self(h))
        }
    }

    fn read_exact<const N: usize>(&self, address: u64) -> Option<[u8; N]> {
        if address == 0 || address > 0x7FFF_FFFF_FFFF {
            return None;
        }
        let mut out = [0u8; N];
        let mut read = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                self.0,
                address as *const c_void,
                out.as_mut_ptr() as *mut c_void,
                N,
                &mut read,
            )
        };
        (ok != 0 && read == N).then_some(out)
    }

    fn u32(&self, address: u64) -> Option<u32> {
        Some(u32::from_le_bytes(self.read_exact::<4>(address)?))
    }

    fn u64(&self, address: u64) -> Option<u64> {
        Some(u64::from_le_bytes(self.read_exact::<8>(address)?))
    }

    fn f64(&self, address: u64) -> Option<f64> {
        let v = f64::from_le_bytes(self.read_exact::<8>(address)?);
        v.is_finite().then_some(v)
    }
}

#[derive(Clone, Copy)]
struct RootConfig {
    pid: u32,
    air_base: u64,
    game: u64,
    camera: u64,
    entity_vtable: u64,
    layout: EntityLayout,
}

#[derive(Clone)]
struct EspEntity {
    entity_id: u32,
    team_id: u32,
    damage: f64,
    screen_x: f64,
    screen_y: f64,
    local: bool,
    active_power_id: Option<u32>,
}

#[derive(Default)]
struct FrameData {
    training: bool,
    entities: Vec<EspEntity>,
    error: Option<String>,
}

struct App {
    proc: ProcessHandle,
    roots: RootConfig,
    poll_ms: u64,
    overlay_w: f32,
    overlay_h: f32,
    frame: FrameData,
}

impl App {
    fn new(proc: ProcessHandle, roots: RootConfig, poll_ms: u64, overlay_w: f32, overlay_h: f32) -> Self {
        Self {
            proc,
            roots,
            poll_ms,
            overlay_w,
            overlay_h,
            frame: FrameData::default(),
        }
    }

    fn training_gate(&self) -> bool {
        let settings = match self.proc.u64(self.roots.game + GAME_SETTINGS_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return false,
        };
        let scoring = match self.proc.u64(settings + GAME_SETTINGS_SCORING_TYPE_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return false,
        };
        self.proc.u32(scoring + SCORING_TYPE_ID_OFFSET) == Some(TRAINING_SCORING_ID)
    }

    fn valid_entity(&self, object: u64) -> bool {
        if object == 0 || object > 0x7FFF_FFFF_FFFF || object % 8 != 0 {
            return false;
        }
        self.proc.u64(object) == Some(self.roots.air_base + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA)
            && self.proc.u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET) == Some(self.roots.entity_vtable)
            && self.proc.u64(object + ENTITY_GAME_BACKREF_OFFSET) == Some(self.roots.game)
    }

    fn read_position(&self, object: u64) -> Option<(f64, f64)> {
        let l = self.roots.layout;
        let xi = self.proc.u32(object + l.position_x_register)?;
        let yi = self.proc.u32(object + l.position_y_register)?;
        if xi >= EXPECTED_POSITION_REGISTER_COUNT || yi >= EXPECTED_POSITION_REGISTER_COUNT || xi == yi {
            return None;
        }
        let store = self.proc.u64(object + l.position_store)?;
        let vector = self.proc.u64(store + POSITION_STORE_NUMBER_VECTOR_OFFSET)?;
        if self.proc.u32(vector + NUMBER_VECTOR_LENGTH_OFFSET)? != EXPECTED_POSITION_REGISTER_COUNT {
            return None;
        }
        let backing = self.proc.u64(vector + NUMBER_VECTOR_BACKING_OFFSET)?;
        let secret = self.proc.u32(self.roots.air_base + CURRENT_VECTOR_SMASH_SECRET_RVA)?;
        let cookie = self.proc.u32(backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET)?;
        if cookie != (secret ^ EXPECTED_POSITION_REGISTER_COUNT) {
            return None;
        }
        let x = self.proc.f64(backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(xi) * 8)?;
        let y = self.proc.f64(backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(yi) * 8)?;
        Some((x, y))
    }

    fn active_power_id(&self, object: u64) -> Option<u32> {
        let handler = self.proc.u64(object + self.roots.layout.power_handler)?;
        let active = self.proc.u64(handler + POWER_HANDLER_ACTIVE_POWER_OFFSET)?;
        if active == 0 {
            return None;
        }
        let power_type = self.proc.u64(active + ACTIVE_POWER_TYPE_OFFSET)?;
        let id = self.proc.u32(power_type + POWER_TYPE_ID_OFFSET)?;
        (id > 0 && id < 100_000).then_some(id)
    }

    fn camera_projection(&self) -> Option<(f64, f64, f64, f64, f64, f64)> {
        let screen_w = self.proc.f64(self.roots.camera + CAMERA_SCREEN_WIDTH_OFFSET)?;
        let screen_h = self.proc.f64(self.roots.camera + CAMERA_SCREEN_HEIGHT_OFFSET)?;
        if screen_w <= 0.0 || screen_h <= 0.0 {
            return None;
        }
        let current = self.proc.u64(self.roots.camera + CAMERA_CURRENT_BOUNDS_OFFSET)?;
        let shake = self.proc.u64(self.roots.camera + CAMERA_SHAKE_OFFSET)?;
        let current_x = self.proc.f64(current + 0x20)?;
        let current_y = self.proc.f64(current + 0x28)?;
        let current_w = self.proc.f64(current + 0x30)?;
        if current_w <= 0.0 {
            return None;
        }
        let shake_x = self.proc.f64(shake + 0x20)?;
        let shake_y = self.proc.f64(shake + 0x28)?;
        let scale = screen_w / current_w;
        (scale.is_finite() && scale > 0.0).then_some((screen_w, screen_h, current_x, current_y, shake_x, shake_y))
    }

    fn capture(&self) -> FrameData {
        if !self.training_gate() {
            return FrameData {
                training: false,
                entities: Vec::new(),
                error: Some("Training gate closed (ScoringID != TRAINING/8)".into()),
            };
        }

        let Some((internal_w, internal_h, current_x, current_y, shake_x, shake_y)) = self.camera_projection() else {
            return FrameData { training: true, entities: Vec::new(), error: Some("Camera projection unavailable".into()) };
        };
        let current = match self.proc.u64(self.roots.camera + CAMERA_CURRENT_BOUNDS_OFFSET) {
            Some(v) => v,
            None => return FrameData { training: true, entities: Vec::new(), error: Some("Camera bounds unavailable".into()) },
        };
        let current_w = match self.proc.f64(current + 0x30) {
            Some(v) if v > 0.0 => v,
            _ => return FrameData { training: true, entities: Vec::new(), error: Some("Camera width invalid".into()) },
        };
        let world_scale = internal_w / current_w;
        let sx_scale = f64::from(self.overlay_w) / internal_w;
        let sy_scale = f64::from(self.overlay_h) / internal_h;

        let roster = match self.proc.u64(self.roots.game + GAME_ROSTER_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: Vec::new(), error: Some("Roster unavailable".into()) },
        };
        let len = match self.proc.u32(roster + VECTOR_LEN_OFFSET) {
            Some(v) if v <= MAX_ROSTER => v,
            _ => return FrameData { training: true, entities: Vec::new(), error: Some("Roster length invalid".into()) },
        };
        let data = match self.proc.u64(roster + VECTOR_DATA_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: Vec::new(), error: Some("Roster backing unavailable".into()) },
        };
        let local = self.proc.u64(self.roots.game + GAME_CONTROLLED_ENTITY_OFFSET).unwrap_or(0);

        let mut entities = Vec::new();
        for index in 0..len {
            let atom = match self.proc.u64(data + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8) {
                Some(v) => v,
                None => continue,
            };
            if atom <= 1 || (atom & 0x7) != 1 {
                continue;
            }
            let object = atom - 1;
            if !self.valid_entity(object) {
                continue;
            }
            let Some((world_x, world_y)) = self.read_position(object) else { continue; };
            let entity_id = match self.proc.u32(object + self.roots.layout.entity_id) { Some(v) if v != 0 => v, _ => continue };
            let team_id = self.proc.u32(object + self.roots.layout.team_id).unwrap_or(0);
            let damage = self.proc.f64(object + self.roots.layout.damage).unwrap_or(0.0);
            if !(0.0..=10_000.0).contains(&damage) {
                continue;
            }
            let internal_x = (world_x - current_x) * world_scale + shake_x;
            let internal_y = (world_y - current_y) * world_scale + shake_y;
            let screen_x = internal_x * sx_scale;
            let screen_y = internal_y * sy_scale;
            if !screen_x.is_finite() || !screen_y.is_finite() {
                continue;
            }
            entities.push(EspEntity {
                entity_id,
                team_id,
                damage,
                screen_x,
                screen_y,
                local: object == local,
                active_power_id: self.active_power_id(object),
            });
        }

        FrameData { training: true, entities, error: None }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame = self.capture();
        ctx.request_repaint_after(Duration::from_millis(self.poll_ms.max(8)));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let painter = ui.painter_at(ui.max_rect());

                if !self.frame.training {
                    painter.text(
                        Pos2::new(18.0, 18.0),
                        Align2::LEFT_TOP,
                        "OFFLINE ESP DISABLED — TRAINING MODE REQUIRED",
                        FontId::proportional(15.0),
                        Color32::from_rgb(248, 113, 113),
                    );
                    return;
                }

                painter.text(
                    Pos2::new(14.0, 12.0),
                    Align2::LEFT_TOP,
                    format!("TRAINING • READ ONLY • {} entities", self.frame.entities.len()),
                    FontId::proportional(13.0),
                    Color32::from_rgb(134, 239, 172),
                );

                if let Some(error) = &self.frame.error {
                    painter.text(
                        Pos2::new(14.0, 32.0),
                        Align2::LEFT_TOP,
                        error,
                        FontId::proportional(12.0),
                        Color32::from_rgb(253, 224, 71),
                    );
                }

                for entity in &self.frame.entities {
                    let p = Pos2::new(entity.screen_x as f32, entity.screen_y as f32);
                    if p.x < -100.0 || p.y < -100.0 || p.x > self.overlay_w + 100.0 || p.y > self.overlay_h + 100.0 {
                        continue;
                    }
                    let color = if entity.local {
                        Color32::from_rgb(134, 239, 172)
                    } else {
                        Color32::from_rgb(244, 114, 182)
                    };
                    painter.circle_filled(p, 5.0, color);
                    painter.circle_stroke(p, 10.0, Stroke::new(1.5, color));
                    let box_rect = Rect::from_center_size(p + Vec2::new(0.0, -28.0), Vec2::new(54.0, 62.0));
                    painter.rect_stroke(box_rect, 4.0, Stroke::new(1.0, color), egui::StrokeKind::Outside);
                    let power = entity.active_power_id.map(|id| format!(" P{id}")).unwrap_or_default();
                    painter.text(
                        p + Vec2::new(12.0, -42.0),
                        Align2::LEFT_TOP,
                        format!("E{} T{}\n{:.1} dmg{}", entity.entity_id, entity.team_id, entity.damage, power),
                        FontId::monospace(12.0),
                        Color32::WHITE,
                    );
                }
            });
    }
}

fn parse_hex(value: &Value, key: &str) -> Result<u64, String> {
    let s = value.get(key).and_then(Value::as_str).ok_or_else(|| format!("missing {key}"))?;
    u64::from_str_radix(s.trim_start_matches("0x"), 16).map_err(|e| format!("invalid {key}: {e}"))
}

fn load_roots(args: &Args) -> Result<RootConfig, String> {
    let fp: Value = serde_json::from_slice(&fs::read(&args.fingerprint).map_err(|e| format!("{}: {e}", args.fingerprint.display()))?)
        .map_err(|e| format!("fingerprint JSON: {e}"))?;
    let snap: Value = serde_json::from_slice(&fs::read(&args.snapshot).map_err(|e| format!("{}: {e}", args.snapshot.display()))?)
        .map_err(|e| format!("snapshot JSON: {e}"))?;

    let air_sha = fp.pointer("/air/sha256").and_then(Value::as_str).unwrap_or_default();
    if air_sha != EXPECTED_AIR_SHA256 {
        return Err(format!("unsupported AIR SHA-256: {air_sha}"));
    }
    let pid = fp.pointer("/process/pid").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()).ok_or("missing PID")?;
    let air_base_s = fp.pointer("/air/module_base").and_then(Value::as_str).ok_or_else(|| "missing AIR base".to_string())?;
    let air_base = u64::from_str_radix(air_base_s.trim_start_matches("0x"), 16).map_err(|e| format!("invalid AIR base: {e}"))?;

    let roots = snap.get("root_addresses").ok_or("missing root_addresses")?;
    let game = parse_hex(roots, "game")?;
    let camera = parse_hex(roots, "camera")?;
    let entity_vtable = parse_hex(roots, "entity_vtable")?;

    let abc = snap.get("gameplay_abc_sha256").and_then(Value::as_str).unwrap_or_default();
    let layout = match abc {
        LEGACY_ABC_SHA256 => LEGACY_LAYOUT,
        SCRAMBLED_ABC_SHA256 => SCRAMBLED_LAYOUT,
        other => return Err(format!("unsupported gameplay ABC SHA-256: {other}")),
    };

    let initial = snap.pointer("/final_sample/snapshot").ok_or("missing final snapshot")?;
    if initial.pointer("/match_life_settings/scoring_name").and_then(Value::as_str) != Some("TRAINING")
        || initial.pointer("/match_life_settings/scoring_id").and_then(Value::as_u64) != Some(u64::from(TRAINING_SCORING_ID))
    {
        return Err("snapshot is not validated TRAINING mode".into());
    }
    if initial.get("phase3f_status").and_then(Value::as_str) != Some("validated_current_build_screen_projection") {
        return Err("snapshot projection is not validated".into());
    }

    Ok(RootConfig { pid, air_base, game, camera, entity_vtable, layout })
}

fn main() -> eframe::Result<()> {
    let args = Args::parse();
    let roots = match load_roots(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("offline-training-esp: {e}");
            return Ok(());
        }
    };
    let proc = match ProcessHandle::open(roots.pid) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("offline-training-esp: {e}");
            return Ok(());
        }
    };

    let x = args.x;
    let y = args.y;
    let width = args.width;
    let height = args.height;
    let poll_ms = args.poll_ms;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Brawlhalla Offline Training ESP")
            .with_position([x, y])
            .with_inner_size([width, height])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_mouse_passthrough(true)
            .with_window_level(WindowLevel::AlwaysOnTop),
        ..Default::default()
    };

    eframe::run_native(
        "Brawlhalla Offline Training ESP",
        options,
        Box::new(move |_cc| Ok(Box::new(App::new(proc, roots, poll_ms, width, height)))),
    )
}
