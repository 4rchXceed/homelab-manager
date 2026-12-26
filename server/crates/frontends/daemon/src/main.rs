use crate::daemon::Daemon;

pub mod cli_args;
pub mod contexts;
pub mod daemon;
pub mod errors;
pub mod init;
pub mod utils;

fn report_error(error: String, step: &str) {
    eprintln!("Oh no no no...");
    log::error!("Daemon crashed during {step}!!!");
    eprintln!("It seems that the Daemon has crashed during {step} :(");
    eprintln!("Error details: {error}");
    eprintln!("Please check the logs for more information.");
    eprintln!(
        "Note: please make sure that the daemon is restarted after a crash, as it may not be running anymore."
    );
    eprintln!(
        "You can also open an issue on Github: https://github.com/4rchXceed/homelab-manager/issues"
    );
    std::process::exit(1);
}

#[tokio::main]
async fn main() {
    let result = Daemon::new().await;

    match result {
        Ok(mut daemon) => match daemon.run().await {
            Ok(_) => {}
            Err(e) => {
                report_error(e.to_string(), "runtime");
            }
        },
        Err(e) => {
            report_error(e.to_string(), "startup");
        }
    }
}
