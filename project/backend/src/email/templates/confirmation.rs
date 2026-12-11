use super::super::EmailTemplate;
use lettre::{
    message::{header::ContentType, Mailbox, MultiPart, SinglePart},
    Message,
};
use std::error::Error;

pub struct ConfirmationEmail<'a> {
    pub to: &'a str,
    pub username: &'a str,
    pub confirmation_url: &'a str,
}

impl<'a> EmailTemplate for ConfirmationEmail<'a> {
    fn render(
        &self,
        from: &Mailbox,
    ) -> Result<Message, Box<dyn Error + Send + Sync>> {
        let subject = "Подтвердите вашу почту";

        let plain = format!(
            "Привет, {}!\n\nПодтвердите почту, перейдя по ссылке:\n{}\n\n\
             Если это были не вы — просто проигнорируйте письмо.\n",
            self.username, self.confirmation_url
        );

        let html = format!(
            r#"<!doctype html>
<html><body style="font-family:sans-serif;max-width:560px;margin:0 auto;padding:24px;">
  <h2 style="color:#222;">Привет, {username}!</h2>
  <p>Подтвердите вашу почту</p>
  <p style="text-align:center;margin:32px 0;">
    <a href="{url}"
       style="display:inline-block;background:#2563eb;color:#fff;padding:14px 28px;
              border-radius:8px;text-decoration:none;font-weight:600;">
      Подтвердить почту
    </a>
  </p>
  <p style="color:#666;font-size:14px;">
    Если кнопка не работает, откройте ссылку вручную:<br>
    <a href="{url}">{url}</a>
  </p>
  <p style="color:#999;font-size:12px;">
    Если это были не вы — просто проигнорируйте письмо.
  </p>
</body></html>"#,
            username = self.username,
            url = self.confirmation_url,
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