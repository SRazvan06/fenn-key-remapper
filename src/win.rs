//! Win32 pieces: the low-level keyboard hook thread and keyboard/layout detection.

use std::ffi::c_void;
use std::io;
use std::mem::size_of;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::InMsg;

type Hhook = *mut c_void;
type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;
type Dword = u32;
type Uint = u32;
type Bool = i32;
type UlongPtr = usize;

const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: Wparam = 0x0100;
const WM_KEYUP: Wparam = 0x0101;
const WM_SYSKEYDOWN: Wparam = 0x0104;
const WM_SYSKEYUP: Wparam = 0x0105;
const WM_QUIT: Uint = 0x0012;
const PM_NOREMOVE: Uint = 0x0000;
const LLKHF_INJECTED: Dword = 0x0010;
const INPUT_KEYBOARD: Dword = 1;
const KEYEVENTF_EXTENDEDKEY: Dword = 0x0001;
const KEYEVENTF_KEYUP: Dword = 0x0002;
const MAPVK_VK_TO_VSC: Uint = 0;
const RIDI_DEVICENAME: Uint = 0x2000_0007;
const RIM_TYPEKEYBOARD: Dword = 1;
const VK_LCONTROL: u32 = 0xA2;
const VK_RMENU: u32 = 0xA5;
/// Scan code Windows gives the fake left Ctrl it inserts when AltGr (the right
/// Alt key on layouts such as UK) is pressed. A physical left Ctrl is 0x1D.
const SCAN_ALTGR_CTRL: u32 = 0x21D;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: Uint,
    wparam: Wparam,
    lparam: Lparam,
    time: Dword,
    pt: Point,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KeyboardInput {
    vk: u16,
    scan: u16,
    flags: Dword,
    time: Dword,
    extra: UlongPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: Dword,
    flags: Dword,
    time: Dword,
    extra: UlongPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct HardwareInput {
    msg: Dword,
    param_l: u16,
    param_h: u16,
}

#[repr(C)]
union InputUnion {
    ki: KeyboardInput,
    mi: MouseInput,
    hi: HardwareInput,
}

#[repr(C)]
struct Input {
    kind: Dword,
    u: InputUnion,
}

#[repr(C)]
struct KbdLlHookStruct {
    vk_code: Dword,
    scan_code: Dword,
    flags: Dword,
    time: Dword,
    extra_info: UlongPtr,
}

#[repr(C)]
struct RawInputDeviceList {
    device: *mut c_void,
    kind: Dword,
}

type HookProc = unsafe extern "system" fn(i32, Wparam, Lparam) -> Lresult;

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(id_hook: i32, lpfn: HookProc, hmod: Hinstance, thread_id: Dword) -> Hhook;
    fn CallNextHookEx(hhk: Hhook, code: i32, wparam: Wparam, lparam: Lparam) -> Lresult;
    fn UnhookWindowsHookEx(hhk: Hhook) -> Bool;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: Uint, max: Uint) -> Bool;
    fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: Uint, max: Uint, remove: Uint) -> Bool;
    fn TranslateMessage(msg: *const Msg) -> Bool;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostThreadMessageW(thread_id: Dword, msg: Uint, wparam: Wparam, lparam: Lparam) -> Bool;
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn SendInput(count: Uint, inputs: *const Input, size: i32) -> Uint;
    fn MapVirtualKeyW(code: Uint, map_type: Uint) -> Uint;
    fn GetCurrentThreadId() -> Dword;
    fn GetRawInputDeviceList(list: *mut RawInputDeviceList, count: *mut Uint, size: Uint) -> Uint;
    fn GetRawInputDeviceInfoW(
        device: *mut c_void,
        command: Uint,
        data: *mut c_void,
        size: *mut Uint,
    ) -> Uint;
    fn GetKeyboardLayout(thread_id: Dword) -> isize;
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut Dword) -> Dword;
}

/// Shared between the UI (writer) and the hook callback (reader). The callback
/// only ever holds this lock for a few array ops, never across Win32 calls.
pub struct HookState {
    pub enabled: bool,
    /// rules[source vk] = target vk, 0 means no rule. 256 entries for direct indexing.
    pub rules: [u32; 256],
    /// True while the UI is waiting for a physical key (armed or picking a target).
    pub capture: bool,
    swallowed: [bool; 256],
    mapped: [u32; 256],
    held: [bool; 256],
    /// True while we are hiding the fake left Ctrl that comes with AltGr,
    /// so its key-up is hidden as well.
    altgr_ctrl_swallowed: bool,
}

impl Default for HookState {
    fn default() -> Self {
        Self {
            enabled: false,
            rules: [0; 256],
            capture: false,
            swallowed: [false; 256],
            mapped: [0; 256],
            held: [false; 256],
            altgr_ctrl_swallowed: false,
        }
    }
}

pub type SharedHook = Arc<Mutex<HookState>>;

struct HookCtx {
    state: SharedHook,
    tx: Sender<InMsg>,
}

static CTX: OnceLock<HookCtx> = OnceLock::new();

/// Test-only: KEYREMAPPER_ALLOW_INJECTED=1 also remaps synthetic input, so an
/// automated test can drive the hook with SendInput. Never set in normal use.
static ALLOW_INJECTED: AtomicBool = AtomicBool::new(false);

/// Windows reports right Alt (AltGr on UK and many other layouts) as a fake
/// left Ctrl followed by the right Alt key. The fake Ctrl is the one with scan
/// code 0x21D; it is part of AltGr, not the physical left Ctrl key.
fn is_altgr_ctrl(vk: u32, scan_code: u32) -> bool {
    vk == VK_LCONTROL && scan_code == SCAN_ALTGR_CTRL
}

fn is_extended(vk: u32) -> bool {
    // Keys that live on the E0 scan-code page: arrows and the nav cluster,
    // Print Screen, right Ctrl/Alt, NumLock, Numpad /, Windows, Context Menu,
    // and the media, browser and launch keys (the catalog's media tab).
    matches!(
        vk,
        0x21..=0x28
            | 0x2C
            | 0x2D
            | 0x2E
            | 0x5B
            | 0x5C
            | 0x5D
            | 0x6F
            | 0x90
            | 0xA3
            | 0xA5
            | 0xA6..=0xB7
    )
}

/// Presses or releases `vk` with SendInput. Must be called without the state lock held.
fn send_key(vk: u32, up: bool) {
    let scan = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = 0;
    if is_extended(vk) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    let input = Input {
        kind: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KeyboardInput {
                vk: vk as u16,
                scan,
                flags,
                time: 0,
                extra: 0,
            },
        },
    };
    unsafe {
        SendInput(1, &input, size_of::<Input>() as i32);
    }
}

fn call_next(code: i32, wparam: Wparam, lparam: Lparam) -> Lresult {
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: Wparam, lparam: Lparam) -> Lresult {
    if code < 0 || lparam == 0 {
        return call_next(code, wparam, lparam);
    }
    let kb = &*(lparam as *const KbdLlHookStruct);
    // Synthetic events (including the ones send_key makes) pass straight through,
    // so a remap can never chain into another remap.
    if kb.flags & LLKHF_INJECTED != 0 && !ALLOW_INJECTED.load(Ordering::Relaxed) {
        return call_next(code, wparam, lparam);
    }
    let vk = kb.vk_code;
    if vk == 0 || vk > 255 {
        return call_next(code, wparam, lparam);
    }
    let down = wparam == WM_KEYDOWN || wparam == WM_SYSKEYDOWN;
    let up = wparam == WM_KEYUP || wparam == WM_SYSKEYUP;
    if !down && !up {
        return call_next(code, wparam, lparam);
    }
    let Some(ctx) = CTX.get() else {
        return call_next(code, wparam, lparam);
    };
    let mut st = match ctx.state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    // Decide under the lock, then drop it before SendInput or sending to the UI:
    // SendInput can re-enter this hook on the same thread.
    let mut remap_down: Option<u32> = None;
    let mut remap_up: Option<u32> = None;
    let mut captured = false;
    let mut swallow_ctrl = false;

    if is_altgr_ctrl(vk, kb.scan_code) {
        // Never treat the fake Ctrl as the left Ctrl key: not for remapping and
        // not for Listen. If right Alt is being remapped, hide the fake Ctrl so
        // the injected target is not sent as Ctrl+<target>.
        if down {
            if !st.capture && st.enabled && st.rules[idx_of(VK_RMENU)] != 0 {
                st.altgr_ctrl_swallowed = true;
                swallow_ctrl = true;
            }
        } else if st.altgr_ctrl_swallowed {
            st.altgr_ctrl_swallowed = false;
            swallow_ctrl = true;
        }
    } else if down {
        let repeat = st.held[idx_of(vk)];
        st.held[idx_of(vk)] = true;
        if st.capture {
            captured = !repeat;
        } else if st.enabled {
            let target = st.rules[idx_of(vk)];
            if target != 0 {
                st.swallowed[idx_of(vk)] = true;
                st.mapped[idx_of(vk)] = target;
                remap_down = Some(target);
            }
        }
    } else {
        st.held[idx_of(vk)] = false;
        if st.swallowed[idx_of(vk)] {
            st.swallowed[idx_of(vk)] = false;
            remap_up = Some(st.mapped[idx_of(vk)]);
        }
    }
    drop(st);

    if swallow_ctrl {
        return 1;
    }
    if captured {
        let _ = ctx.tx.send(InMsg::Key(vk));
        return call_next(code, wparam, lparam);
    }
    if let Some(target) = remap_down {
        send_key(target, false);
        return 1;
    }
    if let Some(target) = remap_up {
        send_key(target, true);
        return 1;
    }
    call_next(code, wparam, lparam)
}

#[inline]
fn idx_of(vk: u32) -> usize {
    (vk & 0xFF) as usize
}

/// Starts the hook thread. Returns its handle, or None if called twice.
pub fn spawn_hook(
    state: SharedHook,
    tx: Sender<InMsg>,
    tid: Arc<AtomicU32>,
) -> Option<JoinHandle<()>> {
    if std::env::var_os("KEYREMAPPER_ALLOW_INJECTED").is_some() {
        ALLOW_INJECTED.store(true, Ordering::Relaxed);
    }
    if CTX.set(HookCtx { state, tx }).is_err() {
        return None;
    }
    Some(thread::spawn(move || hook_thread_main(tid)))
}

fn hook_thread_main(tid_slot: Arc<AtomicU32>) {
    // Make sure this thread has a message queue before another thread posts to it.
    let mut msg: Msg = unsafe { std::mem::zeroed() };
    unsafe {
        PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }
    let tid = unsafe { GetCurrentThreadId() };
    tid_slot.store(tid, Ordering::SeqCst);

    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            keyboard_proc,
            GetModuleHandleW(ptr::null()),
            0,
        )
    };
    if hook.is_null() {
        let err = io::Error::last_os_error();
        if let Some(ctx) = CTX.get() {
            let _ = ctx.tx.send(InMsg::HookError(format!(
                "Keyboard hook could not start: {err}"
            )));
        }
        return;
    }

    loop {
        let rc = unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) };
        if rc <= 0 {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    unsafe {
        UnhookWindowsHookEx(hook);
    }
}

/// Asks the hook thread to leave its message loop and waits for it.
pub fn stop_hook(handle: JoinHandle<()>, tid: &AtomicU32) {
    for _ in 0..300 {
        let id = tid.load(Ordering::SeqCst);
        if id != 0 {
            unsafe {
                PostThreadMessageW(id, WM_QUIT, 0, 0);
            }
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let _ = handle.join();
}

/// Names of the keyboards Windows currently reports through raw input.
pub fn detect_keyboards() -> Vec<String> {
    let entry_size = size_of::<RawInputDeviceList>() as Uint;
    let mut count: Uint = 0;
    let probe = unsafe { GetRawInputDeviceList(ptr::null_mut(), &mut count, entry_size) };
    if probe == Uint::MAX || count == 0 {
        return Vec::new();
    }
    let mut list: Vec<RawInputDeviceList> = Vec::with_capacity(count as usize);
    let mut got = count;
    let n = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut got, entry_size) };
    if n == Uint::MAX {
        return Vec::new();
    }
    unsafe {
        list.set_len(got as usize);
    }

    let mut names: Vec<String> = Vec::new();
    for dev in &list {
        // The device list itself is authoritative for the kind; RIDI_DEVICEINFO is
        // not needed (and its cbSize has to match RID_DEVICE_INFO exactly).
        if dev.kind != RIM_TYPEKEYBOARD {
            continue;
        }
        let mut buf = [0u16; 512];
        let mut name_size = (buf.len() * size_of::<u16>()) as Uint;
        let r = unsafe {
            GetRawInputDeviceInfoW(
                dev.device,
                RIDI_DEVICENAME,
                buf.as_mut_ptr() as *mut c_void,
                &mut name_size,
            )
        };
        if r == Uint::MAX || r == 0 {
            continue;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let path = String::from_utf16_lossy(&buf[..len]);
        let name = friendly_keyboard_name(&path);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn friendly_keyboard_name(path: &str) -> String {
    let upper = path.to_ascii_uppercase();
    if upper.contains("ACPI") {
        return "PS/2 keyboard".to_string();
    }
    if upper.contains("ROOT") {
        return "Virtual keyboard".to_string();
    }
    if let Some(pos) = upper.find("VID_") {
        let vid = upper.get(pos + 4..pos + 8).unwrap_or("");
        let brand = match vid {
            "046D" => "Logitech",
            "1532" => "Razer",
            "1B1C" => "Corsair",
            "1038" => "SteelSeries",
            "0951" => "HyperX",
            "0B05" => "ASUS",
            "17EF" => "Lenovo",
            "413C" => "Dell",
            "045E" => "Microsoft",
            "046A" => "Cherry",
            "0D62" => "Ducky",
            "3434" => "Keychron",
            "320F" => "Keychron",
            "04F2" => "Chicony",
            "05AC" => "Apple",
            "048D" => "ITE",
            "258A" => "SinoWealth",
            "0C45" => "Sonix",
            "1EA8" => "Glorious",
            _ => return "USB keyboard".to_string(),
        };
        return format!("{brand} keyboard");
    }
    "HID keyboard".to_string()
}

/// Display name of the keyboard layout of the window in front (Fenn, while its page is open).
pub fn active_layout_name() -> String {
    let hkl = unsafe {
        let fg = GetForegroundWindow();
        let tid = if fg.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, ptr::null_mut())
        };
        GetKeyboardLayout(tid)
    };
    let lang = (hkl as usize & 0xFFFF) as u16;
    crate::keys::language_name(lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altgr_ctrl_is_told_apart_from_real_left_ctrl() {
        assert!(is_altgr_ctrl(VK_LCONTROL, 0x21D));
        assert!(!is_altgr_ctrl(VK_LCONTROL, 0x1D));
        assert!(!is_altgr_ctrl(VK_RMENU, 0x21D));
        assert!(!is_altgr_ctrl(0x41, 0x21D));
    }
}
