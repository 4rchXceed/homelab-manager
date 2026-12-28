use tokio::time::Instant;

use crate::{
    context::AgentContext,
    file_client::rclone::sync_rclone,
    net::{
        message::{FromServerMessage, FromServerMessageContent, ToServerMessageContent},
        send_queue::SendQueue,
    },
    services::{
        copy_sample::copy_sample_file, generate::generate_config_file, run_cmd::run_commands,
    },
};

pub async fn handle_command(
    command: FromServerMessage,
    context: AgentContext,
    response: SendQueue,
) {
    match command.content {
        FromServerMessageContent::Void => response.send(ToServerMessageContent::Void).await,
        FromServerMessageContent::Ping => {
            {
                let mut last_ping_lock = context.last_keepalive.write().await;
                *last_ping_lock = Some(Instant::now());
            };

            response.send(ToServerMessageContent::Pong).await;
        }
        FromServerMessageContent::RunCommands(commands, service) => {
            let result = run_commands(commands, service, false, context, None).await;

            match result {
                Ok(_) => {
                    response
                        .send(ToServerMessageContent::RunCommandsResponse(true, None))
                        .await
                }
                Err(e) => {
                    response
                        .send(ToServerMessageContent::RunCommandsResponse(
                            false,
                            Some(e.to_string()),
                        ))
                        .await
                }
            }
        }
        FromServerMessageContent::CopySample(service, file_name) => {
            let result = copy_sample_file(service, file_name, context).await;

            match result {
                Ok(_) => {
                    response
                        .send(ToServerMessageContent::CopySampleResponse(true, None))
                        .await
                }
                Err(e) => {
                    response
                        .send(ToServerMessageContent::CopySampleResponse(
                            false,
                            Some(e.to_string()),
                        ))
                        .await
                }
            }
        }
        FromServerMessageContent::SyncServicesFolder => {
            let (fileserver_addr, fileserver_auth, service_folder, certificate_path) = {
                let config = context.config.read().await;

                (
                    format!("{}:{}", config.server_host, config.file_server_port),
                    format!(
                        "{}:{}",
                        config.file_server_username, config.file_server_password
                    ),
                    config.service_folder.clone(),
                    config.certificate_path.clone(),
                )
            };

            let result = sync_rclone(
                fileserver_addr,
                service_folder,
                fileserver_auth,
                certificate_path,
            )
            .await;

            match result {
                Ok(_) => {
                    response
                        .send(ToServerMessageContent::SyncServicesFolderResponse(
                            true, None,
                        ))
                        .await
                }
                Err(e) => {
                    response
                        .send(ToServerMessageContent::SyncServicesFolderResponse(
                            false,
                            Some(e.to_string()),
                        ))
                        .await
                }
            }
        }
        FromServerMessageContent::GenerateConfig(commands, sandboxed, service, image) => {
            let result = generate_config_file(commands, sandboxed, service, image, context).await;

            match result {
                Ok(_) => {
                    response
                        .send(ToServerMessageContent::GenerateConfigResponse(true, None))
                        .await
                }
                Err(e) => {
                    response
                        .send(ToServerMessageContent::GenerateConfigResponse(
                            false,
                            Some(e.to_string()),
                        ))
                        .await
                }
            }
        }
    };
}
