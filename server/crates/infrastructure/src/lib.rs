use crate::{
    common::net::init::init_rustls, file_server::rclone::check_requirements::check_requirements,
};

pub mod agent;
pub mod commands;
pub mod common;
pub mod database;
pub mod file_server;
pub mod generators;
pub mod interactions;
pub mod logger;
pub mod net;
pub mod services;
pub mod var_provider;

/// Initiate the dependencies for the infrastructure layer.
pub fn init_app() -> Result<(), String> {
    init_rustls();
    check_requirements()?;

    return Ok(());
}
