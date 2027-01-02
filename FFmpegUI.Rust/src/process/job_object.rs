//! Kills every adopted process when this app exits, however it exits.

use std::os::windows::io::AsRawHandle;
use std::process::Child;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

pub struct KillOnExit {
    /// The job handle as a number, so that any thread may use it. Never closed: closing it
    /// is what kills, and the process ending does that.
    job: Option<isize>,
}

impl KillOnExit {
    pub fn new() -> Self {
        Self { job: create_job().ok().map(|job| job.0 as isize) }
    }

    pub fn adopt(&self, child: &Child) {
        if let Some(job) = self.job {
            let process = HANDLE(child.as_raw_handle());
            // Failing only means the child may outlive the app.
            let _ = unsafe { AssignProcessToJobObject(HANDLE(job as *mut _), process) };
        }
    }
}

fn create_job() -> windows::core::Result<HANDLE> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    unsafe {
        let job = CreateJobObjectW(None, None)?;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )?;
        Ok(job)
    }
}
