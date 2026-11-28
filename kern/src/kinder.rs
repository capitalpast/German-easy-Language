//! Kind-Prozesse (llama-server, Piper, Vorlesen) enden immer mit der App.
//! Windows: Alle Kinder kommen in ein Job-Objekt mit „beim Schließen beenden“. Endet die App, auch durch Absturz
//! oder Task-Manager, schließt Windows das Job-Objekt und beendet die Kinder. So sperrt kein altes Programm
//! eine Datei, wenn der Installer eine neue Version kopiert.
use std::process::Child;

#[cfg(windows)]
pub fn binden(kind: &Child) {
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() { return 0 }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
        job as usize // der Griff bleibt offen, bis die App endet
    });
    if job != 0 { unsafe { AssignProcessToJobObject(job as _, kind.as_raw_handle() as _); } }
}

#[cfg(not(windows))]
pub fn binden(_kind: &Child) {}
