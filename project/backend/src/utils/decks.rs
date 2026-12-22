use crate::{common::error::ServiceError, models::inputs::UserDeckInput};
use std::collections::BTreeMap;

pub fn validate_text(value: String, max: usize) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        Err(ServiceError::Validation(format!(
            "Поле должно содержать от 1 до {max} символов"
        )))
    } else {
        Ok(value.into())
    }
}

pub fn language(value: String) -> Result<String, ServiceError> {
    let value = value.trim().to_ascii_lowercase();
    if value.len() != 2 || !value.bytes().all(|b| b.is_ascii_lowercase()) {
        Err(ServiceError::Validation("Укажите язык из списка".into()))
    } else {
        Ok(value)
    }
}

pub fn canonical_tag(raw: &str) -> Result<(String, String), ServiceError> {
    let display = raw.trim().trim_start_matches('#').trim();
    if display.is_empty() || display.chars().count() > 80 {
        return Err(ServiceError::Validation(
            "Хэштег должен содержать от 1 до 80 символов".into(),
        ));
    }
    let mut slug = String::new();
    let mut separator = false;
    for ch in display.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            slug.push(ch);
            separator = false;
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !slug.is_empty() && !separator {
                slug.push('-');
                separator = true;
            }
        } else if !slug.is_empty() && !separator {
            slug.push('-');
            separator = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() || slug.len() > 80 {
        return Err(ServiceError::Validation(
            "Некорректная длина хэштега".into(),
        ));
    }
    Ok((slug, display.to_string()))
}

pub fn validate_deck(
    mut input: UserDeckInput,
) -> Result<(UserDeckInput, Vec<(String, String)>), ServiceError> {
    input.title = validate_text(input.title, 255)?;
    input.source_code = language(input.source_code)?;
    input.target_code = language(input.target_code)?;
    if input.source_code == input.target_code {
        return Err(ServiceError::Validation("Выберите разные языки".into()));
    }
    let mut tags = BTreeMap::new();
    for value in &input.tags {
        let (slug, name) = canonical_tag(value)?;
        tags.entry(slug).or_insert(name);
    }
    for card in &mut input.cards {
        card.term = validate_text(std::mem::take(&mut card.term), 2000)?;
        card.translation = validate_text(std::mem::take(&mut card.translation), 2000)?;
    }
    if input.cards.len() > 500 {
        return Err(ServiceError::Validation(
            "В одном запросе можно сохранить не более 500 карточек".into(),
        ));
    }
    input.tags.clear();
    Ok((input, tags.into_iter().collect()))
}
