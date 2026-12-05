use windows_sys::Win32::{
    System::Recovery::{
        RegisterApplicationRestart, RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT,
    },
    UI::WindowsAndMessaging::{ENDSESSION_CLOSEAPP, ENDSESSION_LOGOFF},
};

pub const ARGUMENT: &str = "--store-restart";
const FLAGS: u32 = RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT;

pub fn register() -> i32 {
    let arguments = crate::ui::wide(ARGUMENT);
    unsafe { RegisterApplicationRestart(arguments.as_ptr(), FLAGS) }
}

pub fn is_update_close(flags: u32) -> bool {
    flags & ENDSESSION_CLOSEAPP != 0 && flags & ENDSESSION_LOGOFF == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::{
        Recovery::{GetApplicationRestartSettings, UnregisterApplicationRestart},
        Threading::GetCurrentProcess,
    };

    #[test]
    fn registers_only_update_restarts_with_windows() {
        unsafe {
            let mut argument = [0u16; 128];
            let mut len = argument.len() as u32;
            let mut flags = 0;
            let registered = register();
            let queried = GetApplicationRestartSettings(
                GetCurrentProcess(),
                argument.as_mut_ptr(),
                &mut len,
                &mut flags,
            );
            let unregistered = UnregisterApplicationRestart();
            assert_eq!((registered, queried, unregistered), (0, 0, 0));
            assert_eq!(
                &argument[..crate::ui::wide(ARGUMENT).len()],
                crate::ui::wide(ARGUMENT)
            );
            assert_eq!(flags, FLAGS);
        }
    }

    #[test]
    fn session_shutdown_requires_a_close_app_request() {
        assert!(is_update_close(ENDSESSION_CLOSEAPP));
        assert!(!is_update_close(0));
        assert!(!is_update_close(ENDSESSION_LOGOFF));
        assert!(!is_update_close(ENDSESSION_CLOSEAPP | ENDSESSION_LOGOFF));
    }
}
