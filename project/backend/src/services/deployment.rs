use crate::services::error::ServiceError;
use tokio::{io::AsyncWriteExt, net::UnixStream};

pub async fn trigger_update() -> Result<(), ServiceError> {
    let mut socket = UnixStream::connect("/run/rizlet-deploy-trigger.sock")
        .await
        .map_err(|_| ServiceError::Conflict("Автоматическое обновление не настроено на сервере"))?;
    socket
        .write_all(b"DEPLOY\n")
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    Ok(())
}
