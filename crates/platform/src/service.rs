use crate::memory::{optimize_memory, query_memory_info};
use crate::system::{set_process_priority, trim_own_working_set};
use std::ffi::OsString;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};
use wmc_core::{APP_NAME, OptimizationReason, Settings};

define_windows_service!(ffi_service_main, service_main);

/// Entry point when launched with `--service` by the Windows Service Control Manager.
pub fn run_windows_service() -> windows_service::Result<()> {
    service_dispatcher::start(APP_NAME, ffi_service_main)
}

fn service_main(_arguments: Vec<OsString>) {
    if let Err(e) = run_service_loop() {
        log::error!("Windows service exited with error: {e}");
    }
}

fn run_service_loop() -> windows_service::Result<()> {
    let (shutdown_tx, shutdown_rx) = mpsc::channel();

    let status_handle =
        service_control_handler::register(APP_NAME, move |control_event| match control_event {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                let _ = shutdown_tx.send(());
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        })?;

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    let mut last_interval_opt = Instant::now();
    let mut last_low_mem_opt = Instant::now();

    loop {
        if shutdown_rx.recv_timeout(Duration::from_secs(30)).is_ok() {
            break;
        }

        let settings = Settings::load();
        set_process_priority(settings.priority);

        if settings.auto_optimization_interval_mins > 0
            && last_interval_opt.elapsed()
                >= Duration::from_secs(u64::from(settings.auto_optimization_interval_mins) * 60)
        {
            let _ = optimize_memory(
                settings.memory_areas,
                OptimizationReason::Schedule,
                &settings,
                |_, _| {},
            );
            last_interval_opt = Instant::now();
            trim_own_working_set();
        } else if settings.auto_optimization_memory_usage_pct > 0
            && last_low_mem_opt.elapsed() >= Duration::from_secs(300)
        {
            if let Ok(info) = query_memory_info()
                && info.physical.free_percent()
                    < f32::from(settings.auto_optimization_memory_usage_pct)
            {
                let _ = optimize_memory(
                    settings.memory_areas,
                    OptimizationReason::LowMemory,
                    &settings,
                    |_, _| {},
                );
                last_low_mem_opt = Instant::now();
                trim_own_working_set();
            }
        }
    }

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    Ok(())
}
