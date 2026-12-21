use super::super::EmailTemplate;
use lettre::{
    Message,
    message::{Mailbox, MultiPart, SinglePart, header::ContentType},
};
use std::error::Error;

pub struct PasswordResetEmail<'a> {
    pub to: &'a str,
    pub reset_url: &'a str,
}

impl EmailTemplate for PasswordResetEmail<'_> {
    fn render(&self, from: &Mailbox) -> Result<Message, Box<dyn Error + Send + Sync>> {
        let subject = "Сброс пароля Rizlet";
        let plain = format!(
            "Чтобы задать новый пароль, откройте ссылку:\n{}\n\nСсылка действует 30 минут и может быть использована один раз. Если вы не запрашивали сброс пароля, проигнорируйте это письмо.\n",
            self.reset_url
        );
        let html = format!(
            r#"<!doctype html><html><body style="font-family:sans-serif;max-width:560px;margin:0 auto;padding:24px;">
  <h2>Сброс пароля Rizlet</h2>
  <p>Откройте ссылку, чтобы задать новый пароль. Она действует 30 минут и используется один раз.</p>
  <p style="text-align:center;margin:32px 0;"><a href="{url}" style="display:inline-block;background:#2563eb;color:#fff;padding:14px 28px;border-radius:8px;text-decoration:none;font-weight:600;">Задать новый пароль</a></p>
  <p style="color:#666;font-size:14px;">Если кнопка не работает, откройте ссылку вручную:<br><a href="{url}">{url}</a></p>
  <p style="color:#999;font-size:12px;">Если вы не запрашивали сброс пароля, проигнорируйте это письмо.</p>
</body></html>"#,
            url = self.reset_url,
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
