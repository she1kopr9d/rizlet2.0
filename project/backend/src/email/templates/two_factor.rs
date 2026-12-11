use super::super::EmailTemplate;
use lettre::{
    message::{header::ContentType, Mailbox, MultiPart, SinglePart},
    Message,
};
use std::error::Error;

pub struct TwoFactorEmail<'a> {
    pub to: &'a str,
    pub username: &'a str,
    pub code: &'a str,
    pub expires_in_minutes: u32,
}

impl<'a> EmailTemplate for TwoFactorEmail<'a> {
    fn render(
        &self,
        from: &Mailbox,
    ) -> Result<Message, Box<dyn Error + Send + Sync>> {
        let subject = "Ваш код подтверждения";

        let plain = format!(
            "Здравствуйте, {}!\n\nВаш код для входа: {}\n\
             Код действует {} минут.\n\n\
             Если вы не пытались войти — немедленно смените пароль.\n",
            self.username, self.code, self.expires_in_minutes
        );

        let html = format!(
            r#"<!doctype html>
<html><body style="font-family:sans-serif;max-width:560px;margin:0 auto;padding:24px;">
  <h2 style="color:#222;">Здравствуйте, {username}!</h2>
  <p>Ваш одноразовый код для входа:</p>
  <p style="font-size:32px;font-weight:700;letter-spacing:8px;text-align:center;
            background:#f3f4f6;padding:16px;border-radius:8px;margin:24px 0;">
    {code}
  </p>
  <p style="color:#666;font-size:14px;">Код действует {minutes} минут.</p>
  <p style="color:#999;font-size:12px;">
    Если вы не пытались войти — немедленно смените пароль.
  </p>
</body></html>"#,
            username = self.username,
            code = self.code,
            minutes = self.expires_in_minutes,
        );

        Ok(Message::builder()
            .from(from.clone())
            .to(self.to.parse()?)
            .subject(subject)
            .multipart(
                MultiPart::alternative()
                    .singlepart(
                        SinglePart::builder()
                            .header(ContentType::TEXT_PLAIN)
                            .body(plain),
                    )
                    .singlepart(
                        SinglePart::builder()
                            .header(ContentType::TEXT_HTML)
                            .body(html),
                    ),
            )?)
    }
}