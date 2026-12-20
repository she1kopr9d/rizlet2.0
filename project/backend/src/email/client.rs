use super::EmailTemplate;
use crate::configs::email::EmailConfig;
#[cfg(not(test))]
use lettre::AsyncTransport;
use lettre::{
    AsyncSmtpTransport, Tokio1Executor, message::Mailbox,
    transport::smtp::authentication::Credentials,
};
use std::error::Error;
use std::time::Duration;

#[derive(Clone)]
pub struct Mailer {
    #[cfg(not(test))]
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl Mailer {
    pub fn new(config: &EmailConfig) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let creds = Credentials::new(config.username.clone(), config.password.clone());
        let transport: AsyncSmtpTransport<Tokio1Executor> =
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.server)?
                .port(config.port)
                .credentials(creds)
                .timeout(Some(Duration::from_secs(10)))
                .build();
        let from = config.from.parse::<Mailbox>()?;
        #[cfg(test)]
        let _ = transport;
        Ok(Self {
            #[cfg(not(test))]
            transport,
            from,
        })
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
        #[cfg(not(test))]
        self.transport.send(msg).await?;
        tracing::info!(to = %to, subject = %subject, "Письмо отправлено");
        Ok(())
    }
}
