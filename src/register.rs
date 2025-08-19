use windows_service::{
    service::{
        ServiceAccess, ServiceErrorControl, ServiceInfo, ServiceStartType, ServiceType,
    },
    service_manager::{ServiceManager, ServiceManagerAccess},
};

const SERVICE_NAME: &str = "Nxtstream Activation Server";
pub fn install_service() {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CREATE_SERVICE)
        .unwrap();
    let service_info = ServiceInfo {
        name: SERVICE_NAME.into(),
        display_name: "Nxtstream Activation Service".into(),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: std::env::current_exe().unwrap(),
        launch_arguments: vec![],
        dependencies: vec![],
        account_name: None, // Local system account
        account_password: None,
    };
    manager.create_service(service_info, ServiceAccess::START_STOP).unwrap();
    println!("Service installed successfully");
}
pub fn uninstall_service() {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::DELETE)
        .unwrap();
    let service = manager.open_service(SERVICE_NAME, ServiceAccess::DELETE).unwrap();
    service.delete().unwrap();
    println!("Service uninstalled successfully");
}