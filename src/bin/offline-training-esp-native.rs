use clap::Parser;
use serde_json::Value;
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateSolidBrush, DeleteObject, EndPaint, FillRect, InvalidateRect,
    SetBkMode, SetTextColor, TextOutW, UpdateWindow, HDC, PAINTSTRUCT, TRANSPARENT,
};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetClientRect, GetMessageW,
    PostQuitMessage, RegisterClassW, SetLayeredWindowAttributes, SetProcessDPIAware, SetTimer,
    SetWindowPos, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
    HWND_TOPMOST, LWA_COLORKEY, MSG, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    WM_DESTROY, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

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
#[command(name = "offline-training-esp-native", about = "Native read-only Training Mode overlay")]
struct Args {
    #[arg(long, default_value = "output/offline_esp/rebind_current/fingerprint.json")]
    fingerprint: PathBuf,
    #[arg(long, default_value = "output/offline_esp/rebind_current/snapshot.json")]
    snapshot: PathBuf,
    #[arg(long, default_value_t = 16)]
    poll_ms: u32,
    #[arg(long)]
    headless_once: bool,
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
        let handle = unsafe {
            OpenProcess(
                PROCESS_VM_READ | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            )
        };
        if handle.is_null() {
            Err(format!("OpenProcess failed for PID {pid}"))
        } else {
            Ok(Self(handle))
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
        let value = f64::from_le_bytes(self.read_exact::<8>(address)?);
        value.is_finite().then_some(value)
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

#[derive(Clone, Debug)]
struct EspEntity {
    entity_id: u32,
    team_id: u32,
    damage: f64,
    x: i32,
    y: i32,
    local: bool,
    power_id: Option<u32>,
}

#[derive(Default)]
struct FrameData {
    training: bool,
    entities: Vec<EspEntity>,
    error: Option<String>,
}

struct NativeApp {
    proc: ProcessHandle,
    roots: RootConfig,
    target: HWND,
    overlay: HWND,
    width: i32,
    height: i32,
    frame: FrameData,
}

impl NativeApp {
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
        object != 0
            && object <= 0x7FFF_FFFF_FFFF
            && object % 8 == 0
            && self.proc.u64(object) == Some(self.roots.air_base + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA)
            && self.proc.u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET) == Some(self.roots.entity_vtable)
            && self.proc.u64(object + ENTITY_GAME_BACKREF_OFFSET) == Some(self.roots.game)
    }

    fn read_position(&self, object: u64) -> Option<(f64, f64)> {
        let layout = self.roots.layout;
        let xi = self.proc.u32(object + layout.position_x_register)?;
        let yi = self.proc.u32(object + layout.position_y_register)?;
        if xi >= EXPECTED_POSITION_REGISTER_COUNT || yi >= EXPECTED_POSITION_REGISTER_COUNT || xi == yi {
            return None;
        }
        let store = self.proc.u64(object + layout.position_store)?;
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

    fn capture(&self) -> FrameData {
        if !self.training_gate() {
            return FrameData {
                training: false,
                entities: Vec::new(),
                error: Some("TRAINING gate closed".into()),
            };
        }

        let internal_w = match self.proc.f64(self.roots.camera + CAMERA_SCREEN_WIDTH_OFFSET) {
            Some(v) if v > 0.0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("camera width unavailable".into()) },
        };
        let internal_h = match self.proc.f64(self.roots.camera + CAMERA_SCREEN_HEIGHT_OFFSET) {
            Some(v) if v > 0.0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("camera height unavailable".into()) },
        };
        let current = match self.proc.u64(self.roots.camera + CAMERA_CURRENT_BOUNDS_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("camera bounds unavailable".into()) },
        };
        let shake = match self.proc.u64(self.roots.camera + CAMERA_SHAKE_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("camera shake unavailable".into()) },
        };
        let current_x = match self.proc.f64(current + 0x20) { Some(v) => v, None => return FrameData { training: true, entities: vec![], error: Some("camera x unavailable".into()) } };
        let current_y = match self.proc.f64(current + 0x28) { Some(v) => v, None => return FrameData { training: true, entities: vec![], error: Some("camera y unavailable".into()) } };
        let current_w = match self.proc.f64(current + 0x30) { Some(v) if v > 0.0 => v, _ => return FrameData { training: true, entities: vec![], error: Some("camera world width unavailable".into()) } };
        let shake_x = self.proc.f64(shake + 0x20).unwrap_or(0.0);
        let shake_y = self.proc.f64(shake + 0x28).unwrap_or(0.0);
        let world_scale = internal_w / current_w;
        let sx_scale = f64::from(self.width.max(1)) / internal_w;
        let sy_scale = f64::from(self.height.max(1)) / internal_h;

        let roster = match self.proc.u64(self.roots.game + GAME_ROSTER_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("roster unavailable".into()) },
        };
        let len = match self.proc.u32(roster + VECTOR_LEN_OFFSET) {
            Some(v) if v <= MAX_ROSTER => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("roster length invalid".into()) },
        };
        let data = match self.proc.u64(roster + VECTOR_DATA_OFFSET) {
            Some(v) if v != 0 => v,
            _ => return FrameData { training: true, entities: vec![], error: Some("roster data unavailable".into()) },
        };
        let local = self.proc.u64(self.roots.game + GAME_CONTROLLED_ENTITY_OFFSET).unwrap_or(0);

        let mut entities = Vec::new();
        for index in 0..len {
            let atom = match self.proc.u64(data + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8) {
                Some(v) => v,
                None => continue,
            };
            if atom <= 1 || atom & 7 != 1 {
                continue;
            }
            let object = atom - 1;
            if !self.valid_entity(object) {
                continue;
            }
            let (world_x, world_y) = match self.read_position(object) {
                Some(v) => v,
                None => continue,
            };
            let entity_id = match self.proc.u32(object + self.roots.layout.entity_id) {
                Some(v) if v != 0 => v,
                _ => continue,
            };
            let team_id = self.proc.u32(object + self.roots.layout.team_id).unwrap_or(0);
            let damage = self.proc.f64(object + self.roots.layout.damage).unwrap_or(0.0);
            if !(0.0..=10_000.0).contains(&damage) {
                continue;
            }
            let internal_x = (world_x - current_x) * world_scale + shake_x;
            let internal_y = (world_y - current_y) * world_scale + shake_y;
            let px = internal_x * sx_scale;
            let py = internal_y * sy_scale;
            if !px.is_finite() || !py.is_finite() {
                continue;
            }
            entities.push(EspEntity {
                entity_id,
                team_id,
                damage,
                x: px.round() as i32,
                y: py.round() as i32,
                local: object == local,
                power_id: self.active_power_id(object),
            });
        }
        FrameData { training: true, entities, error: None }
    }

    fn sync_to_target(&mut self) -> bool {
        let mut rect: RECT = unsafe { std::mem::zeroed() };
        if unsafe { GetClientRect(self.target, &mut rect) } == 0 {
            return false;
        }
        let mut origin = POINT { x: 0, y: 0 };
        if unsafe { ClientToScreen(self.target, &mut origin) } == 0 {
            return false;
        }
        self.width = (rect.right - rect.left).max(1);
        self.height = (rect.bottom - rect.top).max(1);
        unsafe {
            SetWindowPos(
                self.overlay,
                HWND_TOPMOST,
                origin.x,
                origin.y,
                self.width,
                self.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        true
    }
}

static mut APP_PTR: *mut NativeApp = null_mut();

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn draw_text(hdc: HDC, x: i32, y: i32, text: &str, color: u32) {
    let w = wide(text);
    SetTextColor(hdc, color);
    SetBkMode(hdc, TRANSPARENT as i32);
    TextOutW(hdc, x, y, w.as_ptr(), (w.len() - 1) as i32);
}

unsafe fn fill(hdc: HDC, rect: RECT, color: u32) {
    let brush = CreateSolidBrush(color);
    if !brush.is_null() {
        FillRect(hdc, &rect, brush);
        DeleteObject(brush);
    }
}

unsafe fn draw_box(hdc: HDC, x: i32, y: i32, w: i32, h: i32, thickness: i32, color: u32) {
    fill(hdc, RECT { left: x, top: y, right: x + w, bottom: y + thickness }, color);
    fill(hdc, RECT { left: x, top: y + h - thickness, right: x + w, bottom: y + h }, color);
    fill(hdc, RECT { left: x, top: y, right: x + thickness, bottom: y + h }, color);
    fill(hdc, RECT { left: x + w - thickness, top: y, right: x + w, bottom: y + h }, color);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            if !APP_PTR.is_null() {
                let app = &mut *APP_PTR;
                app.sync_to_target();
                app.frame = app.capture();
                InvalidateRect(hwnd, null(), 1);
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !APP_PTR.is_null() {
                let app = &mut *APP_PTR;
                fill(hdc, RECT { left: 0, top: 0, right: app.width, bottom: app.height }, rgb(0, 0, 0));
                if app.frame.training {
                    draw_text(hdc, 10, 8, &format!("TRAINING | READ ONLY | {} entities", app.frame.entities.len()), rgb(134, 239, 172));
                    if let Some(error) = &app.frame.error {
                        draw_text(hdc, 10, 28, error, rgb(253, 224, 71));
                    }
                    for e in &app.frame.entities {
                        let color = if e.local { rgb(134, 239, 172) } else { rgb(244, 114, 182) };
                        fill(hdc, RECT { left: e.x - 4, top: e.y - 4, right: e.x + 5, bottom: e.y + 5 }, color);
                        draw_box(hdc, e.x - 28, e.y - 62, 56, 66, 2, color);
                        let power = e.power_id.map(|id| format!(" P{id}")).unwrap_or_default();
                        draw_text(hdc, e.x + 34, e.y - 56, &format!("E{} T{}", e.entity_id, e.team_id), rgb(255, 255, 255));
                        draw_text(hdc, e.x + 34, e.y - 38, &format!("{:.1} dmg{}", e.damage, power), rgb(255, 255, 255));
                    }
                } else {
                    draw_text(hdc, 10, 8, "OFFLINE ESP DISABLED - TRAINING MODE REQUIRED", rgb(248, 113, 113));
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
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
    let pid = fp.pointer("/process/pid").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()).ok_or_else(|| "missing PID".to_string())?;
    let air_base_s = fp.pointer("/air/module_base").and_then(Value::as_str).ok_or_else(|| "missing AIR base".to_string())?;
    let air_base = u64::from_str_radix(air_base_s.trim_start_matches("0x"), 16).map_err(|e| format!("invalid AIR base: {e}"))?;
    let roots = snap.get("root_addresses").ok_or_else(|| "missing root_addresses".to_string())?;
    let game = parse_hex(roots, "game")?;
    let camera = parse_hex(roots, "camera")?;
    let entity_vtable = parse_hex(roots, "entity_vtable")?;
    let abc = snap.get("gameplay_abc_sha256").and_then(Value::as_str).unwrap_or_default();
    let layout = match abc {
        LEGACY_ABC_SHA256 => LEGACY_LAYOUT,
        SCRAMBLED_ABC_SHA256 => SCRAMBLED_LAYOUT,
        other => return Err(format!("unsupported gameplay ABC SHA-256: {other}")),
    };
    let initial = snap.pointer("/final_sample/snapshot").ok_or_else(|| "missing final snapshot".to_string())?;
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

fn main() -> Result<(), String> {
    let args = Args::parse();
    unsafe { SetProcessDPIAware(); }
    let roots = load_roots(&args)?;
    let proc = ProcessHandle::open(roots.pid)?;
    let title = wide("Brawlhalla");
    let target = unsafe { FindWindowW(null(), title.as_ptr()) };
    if target.is_null() {
        return Err("Brawlhalla window not found".into());
    }

    let mut app = Box::new(NativeApp {
        proc,
        roots,
        target,
        overlay: null_mut(),
        width: 1,
        height: 1,
        frame: FrameData::default(),
    });
    app.sync_to_target();
    app.frame = app.capture();
    if args.headless_once {
        println!("training={} width={} height={} entities={}", app.frame.training, app.width, app.height, app.frame.entities.len());
        if let Some(error) = &app.frame.error { println!("error={error}"); }
        for e in &app.frame.entities {
            println!("entity_id={} team={} damage={:.3} x={} y={} local={} power_id={:?}", e.entity_id, e.team_id, e.damage, e.x, e.y, e.local, e.power_id);
        }
        return Ok(());
    }

    let class_name = wide("NiaOfflineTrainingEspNative");
    let window_name = wide("Nia Offline Training ESP Native");
    let instance = unsafe { GetModuleHandleW(null()) };
    let mut wc: WNDCLASSW = unsafe { std::mem::zeroed() };
    wc.style = CS_HREDRAW | CS_VREDRAW;
    wc.lpfnWndProc = Some(wndproc);
    wc.hInstance = instance;
    wc.lpszClassName = class_name.as_ptr();
    if unsafe { RegisterClassW(&wc) } == 0 {
        return Err("RegisterClassW failed".into());
    }
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            app.width,
            app.height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if hwnd.is_null() {
        return Err("CreateWindowExW failed".into());
    }
    app.overlay = hwnd;
    app.sync_to_target();
    unsafe {
        SetLayeredWindowAttributes(hwnd, rgb(0, 0, 0), 255, LWA_COLORKEY);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        UpdateWindow(hwnd);
        SetTimer(hwnd, 1, args.poll_ms.max(8), None);
        APP_PTR = Box::into_raw(app);
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    unsafe {
        if !APP_PTR.is_null() {
            drop(Box::from_raw(APP_PTR));
            APP_PTR = null_mut();
        }
    }
    Ok(())
}
