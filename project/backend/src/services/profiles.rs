use crate::{
    models::user::PublicProfile, repositories::user_repo, services::error::ServiceError,
    state::AppState,
};
use image::{ImageDecoder, ImageFormat, ImageReader, Limits};
use std::io::Cursor;

pub async fn public_profile(
    state: &AppState,
    username: &str,
) -> Result<PublicProfile, ServiceError> {
    user_repo::find_public_profile(&state.db, username)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn public_decks(
    state: &AppState,
    username: &str,
    page: crate::common::pagination::Pagination,
) -> Result<crate::common::pagination::Page<crate::models::user::PublicDeck>, ServiceError> {
    if user_repo::find_public_profile(&state.db, username)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    Ok(user_repo::find_public_decks(&state.db, username, page).await?)
}

fn normalize(bytes: &[u8]) -> Result<Vec<u8>, ServiceError> {
    let invalid =
        || ServiceError::Validation("Нужен корректный PNG или JPEG до 4096 × 4096 пикселей".into());
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| invalid())?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return Err(invalid());
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| invalid())?;
    let orientation = decoder.orientation().map_err(|_| invalid())?;
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|_| invalid())?;
    img.apply_orientation(orientation);
    let mut out = Cursor::new(Vec::new());
    img.thumbnail(512, 512)
        .to_rgba8()
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|_| invalid())?;
    Ok(out.into_inner())
}

pub async fn set_avatar(
    state: &AppState,
    id: u64,
    body: Option<axum::body::Bytes>,
) -> Result<Option<u64>, ServiceError> {
    let png = match body {
        Some(bytes) => Some(
            tokio::task::spawn_blocking(move || normalize(&bytes))
                .await
                .map_err(|e| ServiceError::Internal(e.to_string()))??,
        ),
        None => None,
    };
    let mut tx = state.db.begin().await?;
    let asset = user_repo::replace_avatar(&mut tx, id, png).await?;
    tx.commit().await?;
    Ok(asset)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_fake_images() {
        assert!(normalize(b"not an image").is_err());
        assert!(normalize(b"\x89PNG\r\n\x1a\n").is_err());
    }
    #[test]
    fn converts_and_bounds_both_formats() {
        for format in [ImageFormat::Jpeg, ImageFormat::Png] {
            let mut input = Cursor::new(Vec::new());
            image::RgbImage::new(1024, 512)
                .write_to(&mut input, format)
                .unwrap();
            let png = normalize(input.get_ref()).unwrap();
            assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Png);
            assert_eq!(image::load_from_memory(&png).unwrap().width(), 512);
        }
    }
}

pub use crate::models::user::ActivityDay;

pub async fn public_activity(
    state: &AppState,
    username: &str,
) -> Result<Vec<ActivityDay>, ServiceError> {
    Ok(user_repo::public_activity_days(&state.db, username).await?)
}

pub async fn my_activity(
    state: &AppState,
    id: u64,
) -> Result<crate::utils::streaks::Activity, ServiceError> {
    let mut connection = state.db.acquire().await?;
    Ok(crate::repositories::streaks::activity(&mut connection, id).await?)
}

pub async fn avatar(state: &AppState, asset: u64) -> Result<(String, Vec<u8>), ServiceError> {
    user_repo::avatar(&state.db, asset)
        .await?
        .ok_or(ServiceError::NotFound)
}
