pub mod client;
pub mod templates;

pub use client::Mailer;
pub use templates::{ConfirmationEmail, TwoFactorEmail};

use lettre::message::{Mailbox, Message};
use lettre::error::Error as LettreError;

pub trait EmailTemplate {
    fn render(
        &self,
        from: &Mailbox,
    ) -> Result<Message, Box<dyn std::error::Error + Send + Sync>>;
}