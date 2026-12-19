pub mod client;
pub mod templates;

pub use client::Mailer;
pub use templates::{ConfirmationEmail, TwoFactorEmail};

use lettre::message::{Mailbox, Message};

pub trait EmailTemplate {
    fn render(
        &self,
        from: &Mailbox,
    ) -> Result<Message, Box<dyn std::error::Error + Send + Sync>>;
}