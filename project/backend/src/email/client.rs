use crate::configs::email::EmailConfig;
use super::EmailTemplate;
use lettre::{
    message::Mailbox,
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Tokio1Executor,
};
use std::error::Error;
use std::time::Duration;

#[derive(Clone)]
pub struct Mailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl Mailer {
    pub fn new(config: &EmailConfig) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let creds = Credentials::new(
            config.username.clone(),
            config.password.clone(),
        );
        let transport = AsyncSmtpTransport::<Tokio1Executor>::relay(&config.server)?
            .port(config.port)
            .credentials(creds)
            .timeout(Some(Duration::from_secs(10)))
            .build();
        let from = config.from.parse::<Mailbox>()?;
        Ok(Self { transport, from })
    }

    pub async fn send<T: EmailTemplate>(
        &self,
        template: &T,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let msg = template.render(&self.from)?;
        let subject = msg
            .headers()
            .get_raw("Subject")
            .map(|v| v.to_string())
            .unwrap_or_else(|| "<no subject>".into());
        let to = msg
            .envelope()
            .to()
            .iter()
            .map(|m| m.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        tracing::info!(to = %to, subject = %subject, "Отправка письма...");
        self.transport.send(msg).await?;
        tracing::info!(to = %to, subject = %subject, "Письмо отправлено");
        Ok(())
    }

    pub fn from_address(&self) -> String {
        self.from.to_string()
    }
}