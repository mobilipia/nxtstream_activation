use log::{info, error};
use simplelog::*;
use std::{thread, time::Duration};
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher, Result,
};

// Define the service name
const SERVICE_NAME: &str = "Nxtstream Activation Server";
const SERVICE_DISPLAY_NAME: &str = "Nxtstream Activation Service";
const SERVICE_DESCRIPTION: &str = "Nxtstream Activation Service module";
// Main service entry point
define_windows_service!(ffi_service_main, service_main);
fn service_main(_arguments: Vec<std::ffi::OsString>) {
    if let Err(e) = run_service() {
        error!("Service failed: {:?}", e);
    }
}
fn run_service() -> Result<()> {
    // Set up logging
    SimpleLogger::init(LevelFilter::Info, Config::default())
        .expect("Failed to initialize logger");
    info!("Starting Nxtstream Activation Server");
    // Define service status
    let (shutdown_tx, shutdown_rx) = std::sync::mpsc::channel();
    let status_handle = service_control_handler::register(
        SERVICE_NAME,
        move |control_event| match control_event {
            ServiceControl::Stop => {
                shutdown_tx.send(()).unwrap();
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        },
    )?;
    status_handle.set_service_status(ServiceStatus {
        process_id:Some(100293),
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::from_secs(10),
    })?;
    // Main service loop
    info!("Service is running...");
    loop {
        if shutdown_rx.try_recv().is_ok() {
            info!("Shutdown signal received");
            break;
        }
        thread::sleep(Duration::from_secs(1));
    }
    info!("Service is stopping...");
    status_handle.set_service_status(ServiceStatus {
        process_id:Some(100293),
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::from_secs(0),
    })?;
    Ok(())
}

#[actix_web::main]
async fn main()  {
 let _ = run_service();
}