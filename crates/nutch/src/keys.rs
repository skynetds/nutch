//! Noticing key releases, with raw input. It is read-only: keys are never
//! hooked, consumed or injected, and nothing about them is kept or logged.
//!
//! Windows reports a layout switch made with Win+Space, Alt+Shift or
//! Ctrl+Shift to nobody but the window that changes, so the release of such a
//! combination (`nutch_core::layout_keys`) is when the layout is read again.

use nutch_core::layout_keys;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU,
    VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SPACE,
};
use windows::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEKEYBOARD, RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::RI_KEY_BREAK;
use windows::core::Result;

/// Sends `WM_INPUT` for every key to `window`, also while it is not in front.
pub fn watch(window: HWND) -> Result<()> {
    let keyboard = RAWINPUTDEVICE {
        // Generic desktop controls, keyboard.
        usUsagePage: 0x01,
        usUsage: 0x06,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: window,
    };
    // SAFETY: one fully set structure, with its size.
    unsafe { RegisterRawInputDevices(&[keyboard], size_of::<RAWINPUTDEVICE>() as u32) }
}

/// The key a `WM_INPUT` message reports, and whether it went up.
pub fn event(lparam: LPARAM) -> Option<(VIRTUAL_KEY, bool)> {
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: the buffer is one `RAWINPUT`, which holds any keyboard report.
    let read = unsafe {
        GetRawInputData(
            HRAWINPUT(lparam.0 as *mut _),
            RID_INPUT,
            Some((&raw mut input).cast()),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if read == u32::MAX || input.header.dwType != RIM_TYPEKEYBOARD.0 {
        return None;
    }
    // SAFETY: the type says the union holds a keyboard report.
    let keyboard = unsafe { input.data.keyboard };
    let up = u32::from(keyboard.Flags) & RI_KEY_BREAK != 0;
    Some((VIRTUAL_KEY(keyboard.VKey), up))
}

/// What `key` is to a layout switch combination.
pub fn layout_key(key: VIRTUAL_KEY) -> layout_keys::Key {
    use layout_keys::Key;
    match key {
        VK_LWIN | VK_RWIN => Key::Win,
        VK_MENU | VK_LMENU | VK_RMENU => Key::Alt,
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => Key::Shift,
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => Key::Ctrl,
        VK_SPACE => Key::Space,
        // No key has these: 0xFF is "no mapping", 0xE8 is unassigned, and both
        // are sent to mask a Win or Alt release.
        VIRTUAL_KEY(0x00 | 0xE8 | 0xFF) => Key::Mask,
        _ => Key::Other,
    }
}

/// Whether Win, Alt, Shift or Ctrl is physically held now. Asked of the
/// keyboard state, because Windows does not always report the release of Win
/// after its own Win+Space.
pub fn modifier_held() -> bool {
    [VK_LWIN, VK_RWIN, VK_MENU, VK_SHIFT, VK_CONTROL]
        .into_iter()
        // SAFETY: no preconditions.
        .any(|key| unsafe { GetAsyncKeyState(i32::from(key.0)) } < 0)
}
