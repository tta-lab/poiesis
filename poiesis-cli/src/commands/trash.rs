use poiesis_core::{Config, PostStatus, WpClient};

use crate::util::{fatal, fatal_err};

/// Move an entire post or page to the trash. Reversible — no --force needed.
pub async fn run(id: &str) {
    let config = Config::load().unwrap_or_else(|e| fatal_err(&e));
    let client = WpClient::new(&config).unwrap_or_else(|e| fatal_err(&e));

    let post_id = WpClient::validate_post_id(id).unwrap_or_else(|e| fatal_err(&e));

    // Determine if post or page
    let is_page = match client.get_post(post_id).await {
        Ok(p) => p.post_type == "page",
        Err(_) => true,
    };

    let trashed = if is_page {
        client
            .trash_page(post_id)
            .await
            .unwrap_or_else(|e| fatal_err(&e))
    } else {
        client
            .trash_post(post_id)
            .await
            .unwrap_or_else(|e| fatal_err(&e))
    };

    if trashed.status != PostStatus::Trash {
        fatal(&format!(
            "Expected status trash after trashing {} {}, got {}",
            trashed.post_type, trashed.id, trashed.status
        ));
    }

    println!(
        "Trashed {} {} (status: {})",
        trashed.post_type, trashed.id, trashed.status
    );
}
