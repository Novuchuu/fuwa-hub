//! The hub's keyboard shortcuts.
//!
//! When one of the apps has the keyboard, key presses go to that app, not to the hub's page. So on Windows the hub
//! watches the keyboard itself (dock.rs) while its window is the one in front, and asks `shortcut` whether a press
//! is one of its own. If it is, the press is kept from the app and the page is told by name.

// Windows key codes (the same on every keyboard layout for these keys, except \ and / which are the US spots).
pub const VK_TAB: u32 = 0x09;
pub const VK_PRIOR: u32 = 0x21; // Page Up
pub const VK_NEXT: u32 = 0x22; // Page Down
pub const VK_OEM_2: u32 = 0xBF; // / ?
pub const VK_OEM_5: u32 = 0xDC; // \ |

/// What a key press means to the hub, if anything. Only Ctrl combinations count, and never with Alt (Ctrl+Alt is
/// AltGr on many keyboards, used for typing letters).
pub fn shortcut(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<&'static str> {
    if !ctrl || alt {
        return None;
    }
    Some(match vk {
        VK_TAB => "last",
        VK_NEXT => "next",
        VK_PRIOR => "prev",
        0x31 if !shift => "1",
        0x32 if !shift => "2",
        0x33 if !shift => "3",
        VK_OEM_5 if shift => "swap",
        VK_OEM_5 => "split",
        VK_OEM_2 => "help",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortcuts() {
        assert_eq!(shortcut(VK_TAB, true, false, false), Some("last"));
        assert_eq!(shortcut(VK_TAB, true, true, false), Some("last"));
        assert_eq!(shortcut(VK_NEXT, true, false, false), Some("next"));
        assert_eq!(shortcut(VK_PRIOR, true, false, false), Some("prev"));
        assert_eq!(shortcut(0x32, true, false, false), Some("2"));
        assert_eq!(shortcut(VK_OEM_5, true, false, false), Some("split"));
        assert_eq!(shortcut(VK_OEM_5, true, true, false), Some("swap"));
        assert_eq!(shortcut(VK_OEM_2, true, false, false), Some("help"));
    }

    #[test]
    fn leaves_the_apps_own_keys_alone() {
        // Plain typing, Alt+Tab, AltGr, and the apps' Ctrl+A / Ctrl+B / Ctrl+P.
        assert_eq!(shortcut(VK_TAB, false, false, false), None);
        assert_eq!(shortcut(VK_TAB, false, false, true), None);
        assert_eq!(shortcut(0x32, true, false, true), None);
        for letter in [b'A', b'B', b'I', b'P'] {
            assert_eq!(shortcut(letter as u32, true, false, false), None);
        }
        assert_eq!(shortcut(0x34, true, false, false), None);
    }
}
