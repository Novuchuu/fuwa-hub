//! Docking: putting the apps' real windows inside the hub's window.
//!
//! Windows lets a program adopt another program's window as a "child" with SetParent. A child window has no title
//! bar of its own, moves with its parent and is drawn inside it. The app itself doesn't know or care: it keeps
//! running as its own program, with its own data, sync and updates. The hub only decides where each app's window
//! sits and which ones are visible.
//!
//! This only exists on Windows. On other systems every call answers "Windows only" so the page can say so.

/// A spot inside the hub's window, in physical pixels from the top left of the hub's page.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub use imp::*;

#[cfg(windows)]
mod imp {
    use super::Rect;
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::{Mutex, OnceLock};
    use windows_sys::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::{
        AttachThreadInput, GetCurrentThreadId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, SetFocus, VK_CONTROL, VK_MENU, VK_SHIFT};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// The hub's own window, set once it exists.
    static HUB: AtomicIsize = AtomicIsize::new(0);

    /// A docked app window and how it looked before, to put it back when the hub closes.
    struct Docked {
        hwnd: isize,
        style: isize,
        rect: RECT,
    }

    fn docked() -> &'static Mutex<HashMap<String, Docked>> {
        static D: OnceLock<Mutex<HashMap<String, Docked>>> = OnceLock::new();
        D.get_or_init(|| Mutex::new(HashMap::new()))
    }

    fn h(v: isize) -> HWND {
        v as HWND
    }

    pub fn set_hub(hwnd: isize) {
        HUB.store(hwnd, Ordering::SeqCst);
    }

    fn hub() -> Result<HWND, String> {
        match HUB.load(Ordering::SeqCst) {
            0 => Err("The hub's window isn't ready yet.".into()),
            v => Ok(h(v)),
        }
    }

    /// The full path of the program that owns a window, lower-cased for comparing.
    fn program_of(hwnd: HWND) -> Option<String> {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if pid == 0 {
            return None;
        }
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
            CloseHandle(process);
            (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]).to_lowercase())
        }
    }

    struct Search {
        exe: String,
        found: isize,
    }

    unsafe extern "system" fn each_window(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        // Only the app's main window: visible, and not a dialog that belongs to another window.
        let owned = unsafe { !GetWindow(hwnd, GW_OWNER).is_null() };
        if owned || unsafe { IsWindowVisible(hwnd) } == 0 {
            return 1;
        }
        if program_of(hwnd).is_some_and(|p| p == search.exe) {
            search.found = hwnd as isize;
            return 0; // stop looking
        }
        1
    }

    /// The main window of a running copy of `exe`, if there is one.
    pub fn find_window(exe: &Path) -> Option<isize> {
        let mut search = Search {
            exe: exe.to_string_lossy().to_lowercase(),
            found: 0,
        };
        unsafe { EnumWindows(Some(each_window), &mut search as *mut Search as LPARAM) };
        (search.found != 0).then_some(search.found)
    }

    /// Whether `slug`'s window is docked and still open. A window that closed (the app quit) is forgotten.
    pub fn is_docked(slug: &str) -> bool {
        let mut d = docked().lock().unwrap();
        match d.get(slug) {
            Some(w) if unsafe { IsWindow(h(w.hwnd)) } != 0 => true,
            Some(_) => {
                d.remove(slug);
                false
            }
            None => false,
        }
    }

    /// Adopt `win` as `slug`'s pane. It stays hidden until `place` shows it.
    pub fn dock(slug: &str, win: isize) -> Result<(), String> {
        let hub = hub()?;
        let hwnd = h(win);
        unsafe {
            if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetWindowRect(hwnd, &mut rect);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            // A child has no title bar or border of its own. Microsoft's advice: change the style first, then
            // the parent.
            let frame = (WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as isize;
            let child = (style & !frame) | (WS_CHILD | WS_CLIPSIBLINGS) as isize;
            ShowWindow(hwnd, SW_HIDE);
            SetWindowLongPtrW(hwnd, GWL_STYLE, child);
            if SetParent(hwnd, hub).is_null() {
                SetWindowLongPtrW(hwnd, GWL_STYLE, style);
                ShowWindow(hwnd, SW_SHOW);
                return Err("Windows wouldn't let the hub hold this app's window.".into());
            }
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                1,
                1,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            docked().lock().unwrap().insert(slug.to_string(), Docked { hwnd: win, style, rect });
        }
        Ok(())
    }

    /// Show the given apps at their spots and hide every other docked app. `focus` gets the keyboard.
    pub fn place(panes: &[(String, Rect)], focus: Option<&str>) {
        let d = docked().lock().unwrap();
        for (slug, w) in d.iter() {
            let hwnd = h(w.hwnd);
            match panes.iter().find(|(s, _)| s == slug) {
                Some((_, r)) => unsafe {
                    // On top of the hub's page, which is itself a child window filling the hub.
                    SetWindowPos(hwnd, HWND_TOP, r.x, r.y, r.w.max(1), r.h.max(1), SWP_SHOWWINDOW | SWP_NOACTIVATE);
                },
                None => unsafe {
                    ShowWindow(hwnd, SW_HIDE);
                },
            }
        }
        if let Some(w) = focus.and_then(|s| d.get(s)) {
            give_keyboard(h(w.hwnd));
        }
    }

    /// Give the keyboard to a docked window. SetFocus only works for windows of the calling thread's input, so this
    /// thread joins the app's input for a moment.
    fn give_keyboard(hwnd: HWND) {
        unsafe {
            let theirs = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
            let ours = GetCurrentThreadId();
            if theirs == 0 {
                return;
            }
            let joined = theirs != ours && AttachThreadInput(ours, theirs, 1) != 0;
            SetFocus(hwnd);
            if joined {
                AttachThreadInput(ours, theirs, 0);
            }
        }
    }

    /// Hide every docked app (while a sheet is open over them).
    pub fn hide_all() {
        place(&[], None);
    }

    /// Give every app its own window back, minimized, so closing the hub never closes an app.
    pub fn undock_all() {
        let mut d = docked().lock().unwrap();
        for (_, w) in d.drain() {
            let hwnd = h(w.hwnd);
            unsafe {
                if IsWindow(hwnd) == 0 {
                    continue;
                }
                ShowWindow(hwnd, SW_HIDE);
                SetParent(hwnd, std::ptr::null_mut());
                SetWindowLongPtrW(hwnd, GWL_STYLE, w.style);
                let r = w.rect;
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
                ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
            }
        }
    }

    type KeyFn = Box<dyn Fn(&'static str) + Send + Sync>;
    type ClickFn = Box<dyn Fn(String) + Send + Sync>;
    static ON_KEY: OnceLock<KeyFn> = OnceLock::new();
    static ON_CLICK: OnceLock<ClickFn> = OnceLock::new();

    fn down(vk: u16) -> bool {
        unsafe { GetAsyncKeyState(vk as i32) < 0 }
    }

    unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let ours = HUB.load(Ordering::SeqCst);
        if code == HC_ACTION as i32 && ours != 0 && (wparam == WM_KEYDOWN as usize || wparam == WM_SYSKEYDOWN as usize) {
            let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            // Only while the hub is the window in front: everywhere else Ctrl+Tab belongs to other programs.
            if unsafe { GetForegroundWindow() } as isize == ours
                && let Some(name) = crate::keys::shortcut(key.vkCode, down(VK_CONTROL), down(VK_SHIFT), down(VK_MENU))
            {
                if let Some(f) = ON_KEY.get() {
                    f(name);
                }
                return 1; // keep the press from the app
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    unsafe extern "system" fn mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let ours = HUB.load(Ordering::SeqCst);
        if code == HC_ACTION as i32 && ours != 0 && wparam == WM_LBUTTONDOWN as usize {
            let click = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
            if let Some(slug) = pane_at(click.pt, ours)
                && let Some(f) = ON_CLICK.get()
            {
                f(slug);
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    /// Which docked app was clicked: climb from the window under the pointer up to the one whose parent is the hub.
    fn pane_at(pt: POINT, ours: isize) -> Option<String> {
        let mut w = unsafe { WindowFromPoint(pt) };
        for _ in 0..64 {
            if w.is_null() {
                return None;
            }
            let parent = unsafe { GetParent(w) };
            if parent as isize == ours {
                // try_lock: a hook must never wait, or every click on the PC would wait with it.
                let d = docked().try_lock().ok()?;
                return d.iter().find(|(_, x)| x.hwnd == w as isize).map(|(s, _)| s.clone());
            }
            w = parent;
        }
        None
    }

    /// Watch the keyboard and mouse on a thread of their own. Windows calls the two functions above for every key
    /// press and click on the PC, so they only look, and act only when the hub is in front.
    pub fn start_hooks(on_key: impl Fn(&'static str) + Send + Sync + 'static, on_click: impl Fn(String) + Send + Sync + 'static) {
        if ON_KEY.set(Box::new(on_key)).is_err() || ON_CLICK.set(Box::new(on_click)).is_err() {
            return; // already started
        }
        std::thread::spawn(|| unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
            let m = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0);
            // A hook only runs while its thread waits for messages, so this thread just waits, forever.
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !k.is_null() {
                UnhookWindowsHookEx(k);
            }
            if !m.is_null() {
                UnhookWindowsHookEx(m);
            }
        });
    }
}

#[cfg(not(windows))]
mod imp {
    //! Docking needs Windows. These stand-ins let the hub build and run elsewhere (it shows "Windows only").
    use super::Rect;
    use std::path::Path;

    pub const NOT_HERE: &str = "Holding the apps' windows only works on Windows.";

    pub fn set_hub(_hwnd: isize) {}
    pub fn find_window(_exe: &Path) -> Option<isize> {
        None
    }
    pub fn is_docked(_slug: &str) -> bool {
        false
    }
    pub fn dock(_slug: &str, _win: isize) -> Result<(), String> {
        Err(NOT_HERE.into())
    }
    pub fn place(_panes: &[(String, Rect)], _focus: Option<&str>) {}
    pub fn hide_all() {}
    pub fn undock_all() {}
    pub fn start_hooks(_on_key: impl Fn(&'static str) + Send + Sync + 'static, _on_click: impl Fn(String) + Send + Sync + 'static) {}
}
